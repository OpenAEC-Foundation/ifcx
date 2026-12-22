# Conformance cases

Each case pairs small inputs with an expected result that can be checked
independently of a programming language.

## Shared path

Compose [base.ifcx](../examples/shared-path/base.ifcx) and
[annotation.ifcx](../examples/shared-path/annotation.ifcx) in that order.
Compare the resulting data entries with [shared-path.json](shared-path.json).
Compare JSON values, ignoring the order of object keys.

Expect one entry with the original path and both attributes. Two entries,
a regenerated path or a missing attribute fail this case. This checks only
the combination of distinct attributes at a shared path. Precedence, deletion,
inheritance and schema validation are outside its scope.

Run the [Rust check](../crates/ifcx-core/tests/shared_path.rs) from the
workspace root with `cargo test -p ifcx-core --test shared_path`.

## Save and merge

[save-and-merge.json](save-and-merge.json) checks [saving onto a file that someone
else changed](../architecture/saving-and-merging.md). In every case:

- `opened` is the file as it was opened and `current` is what is there now.
- `base` and `ours` are what the application writes right after opening and now.
- `separate` names the attributes whose fields say something each by itself.
- `result` is the file to save. Compare JSON values. A case with `clash` instead
  must be refused, and names those places.

[unknown-data.ifcx](unknown-data.ifcx) is a file with data of other software at every
level, long numbers and one path in two nodes. Open it in an application and save it without
a change: it must stay the same to the byte. After a change only that value differs.

Run `cargo test -p ifcx-save` from the workspace root.
