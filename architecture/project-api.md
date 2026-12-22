# A project session over IFCX sources

**First OpenAEC Rust implementation.** Applications read a shared model
and explicitly choose the source they intend to change. The
[project API](../crates/ifcx-api/src/lib.rs) has no built-in concept of
a task, pile or price. A planning tool can represent a task by its stable
path and read its current attributes through a view.

## One move in two applications

A planner moves P03 from Monday to Tuesday. The estimator still prices all
six piles. Both tasks refer to the same driving work before and after the
move. The supply work keeps its separate identity.

```text
project.ifcx                         Application
   imports
     work.ifcx       ─┐
     planning.ifcx   ─┼─► View ─────► Task wrapper
     costs.ifcx      ─┘                     │  Move P03
                                            ▼
     planning.ifcx   ◄── apply ◄── ChangeSet for planning
```

The [runnable example](../crates/ifcx-api/examples/pile_driving.rs)
reads an activity and its work references, then changes two names and
two assignments together. Its `Task` handle can read a new view after an
edit. The wrapper keeps unfamiliar fields when changing nested data.
It decides which work reference to update and how to label the tasks.
These choices can evolve independently of the project API.

## A source, a view and an edit

| Step | Contract |
| --- | --- |
| Open | Give each layer a unique source ID and choose read-only or writable access. A single document can be the entire project. |
| Read | A `View` borrows the project. Ask for the winning value and its source, or inspect a layer directly for its local value. |
| Edit | Begin an `EditSession` on one writable source. Local reads include pending edits. Dropping the session cancels the batch. |
| Finish | A `ChangeSet` records the target, its starting revision and the final edit per path and attribute. The project is still unchanged. |
| Apply | Check the revision and all addresses before changing any entry. Return the updated source for the caller to inspect or serialize. |

The full view uses [core composition](../crates/ifcx-core/src/compose.rs).
For one attribute, the API searches layers and matching rows from last
to first. Paths match exactly. Inheritance expansion, schema validation
and relationships inferred from other objects are outside this first version.

### Choosing inputs

`Project::from_layers` accepts a resolved list in increasing priority.
`Project::open` accepts an entry layer and a caller-provided resolver.
The resolver sees the importing source and the import record. It controls
I/O, permissions and canonical source IDs. The API visits imports in list
order, loading each subtree before its parent. A missing input, repeated
source ID or cycle fails the open. For a graph that shares a source across
branches, resolve the intended order explicitly and use `from_layers`.
This conservative tree policy is an OpenAEC starting point. See
[layer composition](layer-composition.md) for the open questions.

### Reading a value does not author it

Suppose structure sets K1's width to 400 mm. A drawing tool sees 400 mm.

| Edit in the stronger drawing layer | Local width | After structure changes to 450 mm |
| --- | --- | --- |
| Change only the label | Absent | 450 mm |
| Explicitly set width to 400 mm | 400 mm | 400 mm |
| Withdraw the local width | Absent | 450 mm |

An update replaces a whole attribute. For a partial edit start from the
complete local value. Copying an effective value from a different source
would author an override. Withdrawal removes a local key and keeps the
path. Setting JSON `null` stores a literal value. Suppressing a weaker
attribute with a post-alpha `DELETE` opinion remains a separate operation
outside this API. See [opinions and history](opinions-and-history.md).

Several rows at the same path may supply different keys. Editing a key
updates the row that supplied it. If several rows in the target supply
the same key, the API refuses a change to that key. The caller retains
the entire batch for review.

## Where saving starts

Applying a batch advances a session-local revision of the changed source.
An older batch for that source fails before any write. Other sources can
advance independently. Applications still need to recheck relevant inputs,
for example whether P03 remains part of the driving work.

The revision token cannot detect a file replaced on disk. A storage adapter
must keep the original input, check for intervening writes and coordinate
publication. The example serializes just the planning document and reopens
it to compare [expected values](../conformance/README.md#project-edit).
This exercises a semantic JSON round trip. Preserving the original byte
representation, same-file merging, durable storage and Git history have
separate responsibilities. See [federation and version control](federation-and-version-control.md).

## Technical basis

The [IFC5 alpha at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/composition/compose.ts#L26-L57)
illustrates whole-attribute replacement. The
[post-alpha HTTP proposal at e54b563](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-api.tsp#L65-L90)
uses a previous layer version and an out-of-date response. This local API
is an OpenAEC design. A shared version service is optional.

[Architecture](README.md) · [Rust guide](../docs/README.md)
