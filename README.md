# OpenAEC IFCX

OpenAEC develops shared IFCX schemas, examples and a Rust toolkit here. The
technical starting point is [buildingSMART's IFC5 development](https://github.com/buildingSMART/IFC5-development).
The upstream examples are experimental. OpenAEC proposals are labelled separately.

## Start here

| Directory | Contents |
| --- | --- |
| [architecture](architecture/) | Design questions and decisions about identity, composition, relationships and storage |
| [schemas](schemas/) | Shared domain definitions, their scope and versions |
| [crates](crates/) | Rust workspace with the IFCX parser and document model |
| [examples](examples/) | Small IFCX inputs that illustrate one idea at a time |
| [conformance](conformance/) | Expected results that different implementations can compare against |
| [docs](docs/) | Developer notes and diagrams for the toolkit |

Follow [one object across two layers](examples/) and compare the result with
[the expected attributes](conformance/). The example uses its own vocabulary.
No OpenAEC domain schema has been released here yet.

## Rust workspace

[ifcx-core](crates/ifcx-core/src/lib.rs) implements the document model, JSON
reading and writing, queries and basic layer composition. Its cache, schema
validation and ECS store modules are design sketches.

The other six crates in the [workspace](Cargo.toml) are placeholders for
geometry, editing, a server and C, Python and WebAssembly bindings.
Explorer uses its own [WebAssembly crate](https://github.com/OpenAEC-Foundation/ifcx-explorer/tree/main/crates/ifcx-wasm).

Run the workspace tests from this directory with `cargo test --workspace`.
The Python crate depends on PyO3 0.23. If your default Python is newer than
3.13, point `PYO3_PYTHON` at a supported interpreter such as Python 3.12 for
that command.
