# Modelling principles for OpenAEC IFCX

**Working draft · v0.1**

Each discipline contributes to one shared model. Add facts about the same
object at the same path. Connect distinct objects through references.

Start with one question. **What should a reference still point to after a change?**

## One window, two contributions

A designer names a window. A drafter adds a label at the same path.

```text
Design layer     ── name “Window” ──┐
                                    ├── One window with both attributes
Drawing layer    ── label “W-01” ───┘
```

Changing the label preserves the window's identity. A drawing symbol with
its own placement can refer to the window and move independently.
[See the two inputs](../examples/README.md) and
[their combined result](../conformance/shared-path.json).

## Choosing what to model

| What needs to be expressed? | Use | Example |
| --- | --- | --- |
| A fact about an object | An attribute on its path | A window label |
| A part within a whole | A stable key in `children` | A door closer position |
| A reusable definition | `inherits` | Door 102 inherits the parts of its type |
| A connection between objects | A reference with a named role | A pile design cites a ground investigation |
| A connection with its own history | A relationship with its own identity and named endpoints | A recorded installation linking a closer to its position |

A [domain schema](../schemas/README.md) defines each attribute's meaning,
its units where relevant, and the role and allowed targets of a reference.

## What survives a replacement?

Door 102 inherits a closer position from its type. Within that door, the
stable child key `k7` gives the position its address, `door102/k7`.
A role attribute there can identify it as the closer position.

```mermaid
flowchart LR
    Door["Door 102"] -->|child k7| Slot["Position door102/k7"]
    Slot -. previously held .-> Old["Closer A"]
    Slot -->|now holds| New["Closer B"]
    Report["Damage report"] -->|concerns| Old
```

A dimension can stay attached to the position. The damage report stays
with A, even if A moves to another door.

- Use a **composed path** when the parent and key define the identity.
  Even a UUID used as a child key can identify a position.
- Give an object a **persistent UUID** when it needs an independent
  history or must retain its identity across moves.
- Preserve existing identifiers. Flag a missing target as **unresolved**
  and keep the original reference.

## One project, several hierarchies

Physical parts, tasks and cost items each have their own structure.
A task can refer directly to a pile. Supplying and driving the same pile
are different jobs. The pile alone cannot tell an estimator which job
the planner scheduled.

**Proposal to test.** A task and a cost item can refer to a shared scope of
work (`Work`) when they describe the same job.

```mermaid
flowchart TD
    Task["Task on Monday"] -->|schedules| Work["Drive six piles"]
    Cost["Cost item for driving"] -->|prices| Work
    Work -->|applies to| Piles["Piles P01 to P06"]
```

Moving the task to Tuesday leaves the work and priced quantity unchanged.
If the team needs progress per pile, each part can have a path within the
work. For example, `driving/a` identifies the job of driving pile P01.
Count the work once, even when both the whole and its parts are visible.

## Layers, storage and history

- **Composition** combines the selected layers in a specified order.
- **Storage** locates the records. Rebuilding an index must preserve paths
  and references.
- **Version control** records changes over time. A Git revision can capture
  the chosen layers, their order and the schema versions. Commit order does
  not determine layer order.

## When to revisit a principle

Use these defaults across disciplines. A question specific to one domain,
such as how to measure driven length, belongs in its schema. Revisit a
principle when an upstream change affects it or a concrete example loses
identity, meaning or data. Show the smallest such example and what should
survive the change.

## Technical basis

The [IFCX Core project](https://info.buildingsmart.org/standards/calls-for-participation/ifcx-core-modularisation-call-for-project-sponsorship/)
and the [IFC5 alpha node model at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp#L14-L19)
provide the starting point. See the upstream examples of
[an attribute on one occurrence](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Hello%20Wall/hello-wall-add-specific-fire-rating.ifcx#L20-L35)
and [a relationship with two named roles](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Hello%20Wall/hello-wall.ifcx#L1381-L1393),
and the [path composition algorithm](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/composition/compose.ts#L122-L180).
The [post-alpha storage design](https://github.com/buildingSMART/IFC5-development/pull/105)
is a separate proposal.

<details>
<summary>Design checks and open questions</summary>

### Design proposals to test

The window example checks one composition step. These additional tests would
cover editing and storage.

| Idea | How to test it |
| --- | --- |
| Edit one contribution independently | Change the drawing label to `W-02` and save only the annotation. Confirm that the base file is byte-for-byte unchanged and that opening the base alone shows no label. |
| Preserve data from other disciplines | Add a cost attribute unknown to the drawing tool. Edit the label, reopen the model in the cost tool and compare the original cost value. The [reader tests](../crates/ifcx-core/tests/roundtrip.rs) cover preservation on a single read and write. |
| Read only what a query needs | Request window labels without decoding mesh data. Compare the returned paths and labels with a full read, including a label contributed by a second layer. Measure bytes read and peak memory. |
| Keep local indexes disposable | Reorder the stored records without changing their paths. Rebuild the local index and verify that the same windows and labels are found. Changing the annotation must invalidate any cached view that uses it. |

For the last two experiments, distinguish the index specified by a candidate
exchange format from a local acceleration cache. Record the exact upstream
revision for the experiment. A local cache can be discarded at any time.

### Open questions

| Topic | Question | Starting point |
| --- | --- | --- |
| Identity | How should a copy allocate identifiers and remap internal references? | [Local identifiers and context](https://github.com/buildingSMART/IFC5-development/discussions/158) |
| Composition | How should contributions to the same field combine, and when should the application surface a conflict? | [IFCCAD discussion](https://github.com/buildingSMART/IFC5-development/discussions/156) |
| Relationships | How should a schema express an ordered set of children? | [Child relationships](https://github.com/buildingSMART/IFC5-development/discussions/160) |
| Storage | How can compact tables preserve paths when records move? | [Post-alpha index](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp) |

For a proposed decision, record its status, upstream revision, rationale and
the smallest example that distinguishes the alternatives. Link to the affected
[schemas](../schemas/) and [checks](../conformance/). Behaviour observed in a
consumer application can motivate a question without settling it.

</details>
