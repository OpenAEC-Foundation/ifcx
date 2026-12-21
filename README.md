# OpenAEC IFCX

OpenAEC develops shared IFCX schemas, examples and a Rust toolkit here. The
technical starting point is [buildingSMART's IFC5 development](https://github.com/buildingSMART/IFC5-development).
The upstream examples are experimental. OpenAEC proposals are labelled separately.

## Start here

Read the [illustrated modelling guide](architecture/README.md) to see what
happens when a door closer is replaced or a pile-driving task moves by a day.

| Directory | Contents |
| --- | --- |
| [architecture](architecture/) | Design questions and decisions about identity, composition, relationships and storage |
| [schemas](schemas/) | Shared domain definitions, their scope and versions |
| [crates](crates/) | Rust workspace with the IFCX parser and document model |
| [examples](examples/) | Small IFCX inputs that illustrate one idea at a time |
| [conformance](conformance/) | Expected results that different implementations can compare against |
| [docs](docs/) | Rust API guide |

Follow [one object across two layers](examples/) and compare the result with
[the expected attributes](conformance/). The example uses its own vocabulary.
No OpenAEC domain schema has been released here yet.

## Rust workspace

The [workspace](Cargo.toml) contains one crate, [ifcx-core](crates/ifcx-core/).
It reads and writes IFCX JSON, filters data entries and combines contributions
from multiple layers. See the [Rust API guide](docs/README.md) for examples.

Run `cargo test --workspace` from the repository root. To check browser
compatibility with the WebAssembly target installed, run
`cargo check -p ifcx-core --target wasm32-unknown-unknown`.
