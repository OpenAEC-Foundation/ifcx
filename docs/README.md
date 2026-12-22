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
