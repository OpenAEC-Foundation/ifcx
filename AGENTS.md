# Working on OpenAEC IFCX

This repository holds the OpenAEC IFCX architecture, small examples,
language-independent conformance cases and the Rust implementation.
Start with the [repository guide](README.md).

## Deciding what belongs here

- Use [buildingSMART IFC5 development](https://github.com/buildingSMART/IFC5-development)
  as the primary technical reference. Cite the revision you used. Distinguish
  the alpha format, ongoing proposals and OpenAEC decisions.
- Record design choices and open questions in [architecture](architecture/README.md).
  Use Explorer and the domain apps to find concrete use cases. Check their
  assumptions against the upstream work before adopting a shared rule.
- Keep IFCX layer composition separate from Git history. Describe which
  contributions form a model independently of how files are versioned.
- Propose and version shared definitions in [ifcx-schema](https://github.com/OpenAEC-Foundation/ifcx-schema).
  Check for existing definitions and document scope, units, reference targets
  and compatibility there. Keep application settings with the application.

## Changing shared behaviour

1. Describe the rule in [architecture](architecture/README.md). Distinguish
   checks on a single value from checks that need the composed model.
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
  for workspace changes. For changes to browser support, run
  `cargo check -p ifcx-core --target wasm32-unknown-unknown`.
  For documentation changes, check links and paths.
