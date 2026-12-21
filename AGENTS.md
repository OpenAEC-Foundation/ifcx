# Working on OpenAEC IFCX

This repository holds shared IFCX definitions, small examples and the Rust
implementation. Start with the [repository guide](README.md).

## Deciding what belongs here

- Use [buildingSMART IFC5 development](https://github.com/buildingSMART/IFC5-development)
  as the primary technical reference. Cite the revision you used. Distinguish
  the alpha format, ongoing proposals and OpenAEC decisions.
- Record design choices and open questions in [architecture](architecture/README.md).
  The diagrams in [docs](docs/README.md) are early sketches. Use Explorer and
  the domain apps to find concrete use cases. Check their assumptions against
  the upstream work before adopting a shared rule.
- Keep IFCX layer composition separate from Git history. Describe which
  contributions form a model independently of how files are versioned.

## Changing a schema or behaviour

1. Check for an existing definition before adding one in [schemas](schemas/README.md).
   Describe its scope, units where relevant, references and compatibility.
   Keep application settings in the application that owns them.
2. Add the smallest synthetic input that demonstrates the change in
   [examples](examples/README.md). For multiple layers, specify their order.
3. Put the expected result in [conformance](conformance/README.md) so another
   implementation can check it. State the behaviour the case covers.
   The [shared path test](crates/ifcx-core/tests/shared_path.rs) shows how
   to reuse the same files from Rust.

## Working on the Rust implementation

- Keep [ifcx-core](crates/ifcx-core/src/lib.rs) safe Rust. Check the source
  and tests before describing a feature as implemented.
- When changing how documents are read or written, test a save and reopen.
  Preserve unknown attributes and explicit null relationship markers.
  Keep missing header fields distinct from explicit empty strings.
- The JSON schema derived from Rust types describes the reader. Check claims
  about IFCX conformance against the specific upstream revision.
- Run `cargo test -p ifcx-core` for core changes and `cargo test --workspace`
  for workspace changes. See the [build notes](README.md#rust-workspace)
  for Python compatibility. For documentation changes, check links and paths.
