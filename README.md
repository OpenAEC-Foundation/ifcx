# OpenAEC IFCX

This repository documents how OpenAEC applications share a model through IFCX
and provides a Rust implementation. The [architecture](architecture/README.md)
and [conformance cases](conformance/README.md) apply across programming languages.

We use [buildingSMART's IFC5 development](https://github.com/buildingSMART/IFC5-development)
as the technical reference. The architecture distinguishes the experimental
IFC5 alpha format from OpenAEC proposals and decisions.

## Where to contribute

| Repository | What belongs here |
| --- | --- |
| **ifcx** (this repository) | [Architecture](architecture/README.md) for identity, references, layers and storage. The [Rust library](crates/ifcx-core/) reads, writes and composes IFCX documents. |
| [ifcx-schema](https://github.com/OpenAEC-Foundation/ifcx-schema) | Shared domain concepts and application-specific definitions, published together in [schema releases](https://github.com/OpenAEC-Foundation/ifcx-schema/releases). |
| [ifcx-explorer](https://github.com/OpenAEC-Foundation/ifcx-explorer) | The reference building, viewer and Studio integrations that show how disciplines share a model. |

## Explore the architecture

The [illustrated modelling guide](architecture/modelling-principles.md) shows
what a damage report refers to after a door closer is replaced and how a
planner and an estimator can refer to the same pile-driving work. See the
[work schema](https://github.com/OpenAEC-Foundation/ifcx-schema/blob/main/parts/work.ifcx)
and the [six-pile example](https://github.com/OpenAEC-Foundation/ifcx-schema/blob/main/examples/heiwerk.ifcx).

To check an implementation, follow [one object across two layers](examples/).
One layer supplies its name and another adds a drawing label. Compare the
composed object with [the expected result](conformance/shared-path.json).

## Rust workspace

Use [ifcx-core](crates/ifcx-core/) to parse and write IFCX JSON, query entries
and combine contributions at shared paths. Use [ifcx-api](crates/ifcx-api/)
for [project sessions](architecture/project-api.md) that track the source of
a value, apply edits and save one chosen JSON layer through a local
file or a caller-provided conditional write. Use
[ifcx-save](crates/ifcx-save/), also available as `ifcx_core::save`, to
[save an opened file without losing anything](architecture/saving-and-merging.md) in it.

[ifcx-save-wasm](crates/ifcx-save-wasm/) is `ifcx-save` for tools in TypeScript,
for the browser, a worker and Node. `node crates/ifcx-save-wasm/build.mjs`
builds and checks `target/ifcx-save`. Copy that folder to the tool.

Try `cargo run -p ifcx-api --example pile_driving` to move one pile between
tasks while preserving the cost item. See the [Rust API guide](docs/README.md).

Run `cargo test --workspace` from the repository root. To check browser
compatibility with the WebAssembly target installed, run
`cargo check -p ifcx-core --target wasm32-unknown-unknown`.
