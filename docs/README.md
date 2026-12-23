# Rust API guide

[ifcx-core](../crates/ifcx-core/src/lib.rs) reads an IFCX document into memory.
To inspect one object across two layers, start with the [example inputs](../examples/README.md).

1. Read each file with [`parser::from_file`](../crates/ifcx-core/src/parser.rs).
   Each [`IfcxDocument`](../crates/ifcx-core/src/document.rs) retains its own header and entries.
2. Pass the base document followed by the annotation to
   [`compose::compose`](../crates/ifcx-core/src/compose.rs). It returns entries
   grouped by path. In this example the two attributes appear on one entry.
3. Compare the entries with the [expected result](../conformance/shared-path.json).
   Run `cargo test -p ifcx-core --test shared_path` to check the example.

For a single document, [`Query`](../crates/ifcx-core/src/query.rs) filters entries
by class, attribute or parent path. Use `parser::to_file` to write a new document. To save a file you opened, use
[`save`](../crates/ifcx-save/src/lib.rs): it keeps [everything the application does not know](../architecture/saving-and-merging.md).
The [round-trip tests](../crates/ifcx-core/tests/roundtrip.rs) show how the
reader handles unfamiliar fields and explicit nulls.

## Edit one source in a project

Use [ifcx-api](../crates/ifcx-api/src/lib.rs) for a
[project session](../architecture/project-api.md). Supply documents in
increasing priority with `Project::from_layers` or load a tree with
`Project::open` and an import resolver. An edit does not write files.

```rust
use ifcx_api::{Layer, Project};

let mut project = Project::from_layers([
    Layer::read_only("design", base),
    Layer::writable("drawing", annotation),
])?;
let path = "fcd72c36-f1ea-4b9d-9843-20bb9c78eb07";
let name = project.view().attribute(path, "example::name").unwrap();
assert_eq!(name.source, "design");

let mut edit = project.begin_edit("drawing")?;
edit.set_attribute(path, "example::drawingLabel", "W-02");
let changes = edit.finish();
project.apply(&changes)?;
```

Here `base` and `annotation` are parsed documents. Use `Layer::writable_json`
or `Layer::writable_file` at open time to retain the original text for a lossless
save. A layer created with `Layer::writable` supports in-memory editing only.

## Save a local project

On native targets, open an existing file or a directory of IFCX sources
through its entry file. Use a disposable copy for experiments.

```rust
use ifcx_api::Project;

let mut project = Project::open_file("project.ifcx")?;
let mut edit = project.begin_edit("planning")?;
edit.set_attribute("taak-heien-1", "example::note", "Kraan A");
project.apply(&edit.finish())?;
project.save("planning")?;
```

The adapter resolves relative `.ifcx` paths from the importing file within
the entry directory. Each file is an editable source. Its ID is the relative
path without the extension, e.g. `phases/planning`. Use `Project::open` with
your own resolver for remote sources or read-only layers. To try the
[complete example](../crates/ifcx-api/examples/pile_driving.rs) safely,
run `cargo run -p ifcx-api --example pile_driving`.

Use `project.save_with("planning", |proposed| { ... })` for domain checks.
Return `Error::Validation` before writing if a task no longer refers to valid
work. The [local tests](../crates/ifcx-api/tests/local.rs) demonstrate how to
consult a newer work source without replacing unrelated session layers.

Writers share a sibling lock such as `planning.ifcx.lock`. Leave this file
in place between saves and exclude it from version control. A busy lock
returns an I/O error. The adapter stages
and syncs a temporary file beside the target and compares the original
bytes again before replacement. An external program that ignores the lock
can still race the final replacement. There is no multi-file transaction.

## Supply your own storage

The [JSON adapter](../crates/ifcx-api/src/storage.rs) takes an opaque version
such as an ETag. In this example a string and a counter stand in for a store
that atomically checks the version and publishes the text.

```rust
use ifcx_api::{Error, Layer, Project};

let mut text = r#"{"data":[]}"#.to_owned();
let mut version = 1;
let mut project = Project::from_layers([Layer::writable_json("planning", &text)?])?;
let mut edit = project.begin_edit("planning")?;
edit.set_attribute("taak-heien-1", "example::note", "Kraan A");
project.apply(&edit.finish())?;

// Read the latest text and version together, just before saving.
let candidate = project.prepare_save("planning", &text, version)?;
project.publish_save(candidate, |save, _proposed_view| {
    if *save.version() != version {
        return Err(Error::StorageChanged(save.target().into()));
    }
    text = save.text().to_owned();
    version += 1;
    Ok(())
})?;
```

The writer runs synchronously after a local revision check. On success
the project adopts the merged source, including other writers' changes.
On failure, local changes stay available. Read the source again after
`StorageChanged`. For `Error::Merge(SaveError::Clash(paths))` or
`SaveError::Unclear`, present the conflicting locations for a decision.
Re-resolve the project when the imports change.
