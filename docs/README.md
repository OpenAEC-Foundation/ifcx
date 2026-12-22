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
let drawing = project.apply(&changes)?;
let json = ifcx_core::parser::to_string(drawing.document())?;
```

Here `base` and `annotation` are the parsed example documents above.
The resulting JSON contains only the drawing source. To see the same
pattern with an application wrapper, run
`cargo run -p ifcx-api --example pile_driving` from the workspace root.
