# Conformance cases

Each case pairs small inputs with an expected result that can be checked
independently of a programming language.

## Reusing shared work

After the [six-pile edit](../examples/README.md#six-piles-two-jobs),
check the following entries in `openaec::work::reference`.

| Path | `work` | `elements` |
| --- | --- | --- |
| `taak-heien-1` | `werk-heien` | `paal-01`, `paal-02` |
| `taak-heien-2` | `werk-heien` | `paal-03`, `paal-04`, `paal-05`, `paal-06` |
| `post-heien` | `werk-heien` | Omitted |
| `post-leveren` | `werk-leveren` | Omitted |

Both original work objects still cover all six piles. Each pile occurs
in exactly one of the two driving tasks. The driving item still prices
six piles at the example rate of EUR 250 each, totalling EUR 1,500.
The [reuse check](../architecture/modelling-principles.md#reusing-shared-domain-objects)
fails if the edit creates a third work object, merges supply with driving
or changes the priced quantity.

## Project edit

Open the [layered example](../examples/README.md#move-p03-in-a-layered-project)
and allow edits only to planning. Move P03 to Tuesday and update both task
names in one batch. Before applying the batch, the project must still show
the original allocation. After applying it, reopen the planning source and
compare its `data` with [project-edit.json](project-edit.json) as JSON values.

The entry, work and cost sources must be unchanged. The estimator still sees
the six-pile item at EUR 1,500. An intervening change to the same planning
source must reject the entire stale batch. Run `cargo test -p ifcx-api` to
check the [session rules](../crates/ifcx-api/tests/session.rs) and wrapper.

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
