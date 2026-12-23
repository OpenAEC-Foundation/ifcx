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

## Pile tip level

Use the [P01 inputs](../examples/README.md#pile-tip-level) and vary only the
layer order or selection. At `paal-01`, expect one pile named P01 with
`example::headLevel` of −0.5 m NAP in every view.

| Layers from first to last | Effective `example::designTipLevel` (m NAP) | Head minus tip (m) |
| --- | ---: | ---: |
| Geotechnical, pile plan, decision | −17.8 | 17.3 |
| Geotechnical, pile plan | −17.5 | 17.0 |
| Pile plan, geotechnical | −18.0 | 17.5 |

The length is calculated from the view. Dropping the decision must
invalidate a saved 17.3 m length. Recompute it or flag it as stale.
Switching views must leave all three source files unchanged.

As a separate [review check](../architecture/proposals-and-derived-values.md#two-proposals-for-one-design),
record agreement on the original pair of proposals and change just the
geotechnical proposal to −18.2 m. With all layers present, expect the
decision to need review while the tip and calculated length stay unchanged.

## Project edit

Open the [layered example](../examples/README.md#move-p03-in-a-layered-project)
and target only planning. Move P03 to Tuesday and update both task
names in one batch. Before applying the batch, the project must still show
the original allocation. After applying it, reopen the planning source and
compare its `data` with [project-edit.json](project-edit.json) as JSON values.

The entry, work and cost sources must be unchanged. The estimator still sees
the six-pile item at EUR 1,500. An intervening change to the same planning
source must reject the entire stale batch. Run `cargo test -p ifcx-api` to
check the [session rules](../crates/ifcx-api/tests/session.rs) and wrapper.

Use the same inputs to check [local publication](../crates/ifcx-api/tests/local.rs)
and the [storage contract](../crates/ifcx-api/tests/storage.rs).

- Add a separate note to Monday's task in the current file. Keep both the
  note and the new assignments on a second save. Preserve untouched literals
  such as `9007199254740993123` and `1.50` exactly.
- Move P02 instead of P03 in the current file. Expect a conflict on the work
  references and retain the local plan. Leave the file unchanged.
- Replace the file after preparation. Expect a failed conditional write.
  Keep the newer file and allow the local edit to be retried.
- Remove P03 from the driving work in another layer. A planning validator
  checking the updated work must be able to reject publication.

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

## Experimental section package

[sections.json](sections.json) lists the reconstructed sources for the
[section example](../examples/sections) in composition order. The first
layer retains an empty author, the unknown attribute and a null child.
The second omits the author and overrides the note with `Override`.
The physical order of the sections must not change this result.
Run `cargo test -p ifcx-storage` to exercise the mapping, table references,
checksums and a JSON save and reopen of each reconstructed layer.
