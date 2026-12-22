# OpenAEC IFCX

This repository documents how OpenAEC applications share a model through IFCX
and provides a Rust implementation. The [architecture](architecture/README.md)
and [conformance cases](conformance/README.md) apply across programming languages.

We use [buildingSMART's IFC5 development](https://github.com/buildingSMART/IFC5-development)
as the technical reference. The architecture distinguishes the experimental
IFC5 alpha format from OpenAEC proposals and decisions.

## Where to contribute

| Question | Where to work |
| --- | --- |
| How should applications handle identity, relationships, layers and storage? | [Architecture](architecture/README.md) in this repository |
| How can another implementation check its behaviour? | [Example inputs](examples/) and [expected results](conformance/) in this repository |
| How should the Rust reader, writer or query API behave? | [ifcx-core](crates/ifcx-core/) in this repository |
| What does a shared attribute mean, and which schema release defines it? | [ifcx-schema](https://github.com/OpenAEC-Foundation/ifcx-schema) |
| How do several disciplines work together on a building? | [ifcx-explorer](https://github.com/OpenAEC-Foundation/ifcx-explorer) for the reference building, viewer and integrations |

## Explore the architecture

The [illustrated modelling guide](architecture/modelling-principles.md) shows
what a damage report refers to after a door closer is replaced and how a
planner and an estimator can refer to the same pile-driving work.

For a small, testable example, follow [one object across two layers](examples/).
One layer supplies its name and another adds a drawing label. Compare the
composed object with [the expected result](conformance/shared-path.json).

## Rust workspace

The [workspace](Cargo.toml) contains three crates.

- [ifcx-core](crates/ifcx-core/) reads and writes IFCX JSON, filters entries and
  combines contributions at the same path across layers. See the
  [Rust API guide](docs/README.md) for examples.
- [ifcx-save](crates/ifcx-save/) [saves an opened file without losing anything](architecture/saving-and-merging.md)
  in it. It is also available as `ifcx_core::save`.
- [ifcx-save-wasm](crates/ifcx-save-wasm/) is that crate for tools in
  TypeScript, for the browser, a worker and Node. `node crates/ifcx-save-wasm/build.mjs`
  builds and checks `target/ifcx-save`. Copy that folder to the tool.

Run `cargo test --workspace` from the repository root. To check browser
compatibility with the WebAssembly target installed, run
`cargo check -p ifcx-core --target wasm32-unknown-unknown`.
