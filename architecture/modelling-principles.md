# Modelling principles

**What should a reference still point to after a change?** The answer
determines whether a part needs an identity of its own.

## Choosing what to model

| Modelling task | Use |
| --- | --- |
| Describe an existing object | An attribute on its path |
| Identify a part within a whole | A stable key in `children` |
| Reuse a definition | `inherits` |
| Connect separate objects | A reference with a role defined by the schema |
| Track the connection itself | A relationship with its own identity and named endpoints |

A [domain schema](https://github.com/OpenAEC-Foundation/ifcx-schema) defines each attribute's meaning,
its units where relevant, and the role and allowed targets of a reference.

## Replacing a door closer

A door type defines a closer position once. Door 102 inherits it. The
child key `k7` gives the position its address, `door102/k7`. An attribute
at that path can describe the position on this door without changing the
type or any other door.

```mermaid
flowchart LR
    Door["Door 102"] -->|child k7| Slot["Position door102/k7"]
    Slot -. previously held .-> Old["Closer A"]
    Slot -->|now holds| New["Closer B"]
    Report["Damage report"] -->|concerns| Old
```

A dimension stays attached to the position. The damage report stays
with A, even if A moves to another door.

- Use a **composed path** when the parent and key define the identity.
  A UUID used as a child key still identifies a position within its parent.
- Give an object a **persistent UUID** when it needs an independent
  history or must retain its identity across moves.
- Preserve existing identifiers. Flag a missing target as **unresolved**
  and keep the original reference.

Give the connection its own identity when someone needs to track it.
An installation record can link the position to A. An inspection can
then refer to that installation long after B replaces A.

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

## Open questions

- When copying an assembly, which references should point to new objects
  and which should retain their original targets? See the
  [discussion of local identifiers and context](https://github.com/buildingSMART/IFC5-development/discussions/158).
- How should a schema express an ordered set of children when order matters?
  See the [discussion of child relationships](https://github.com/buildingSMART/IFC5-development/discussions/160).

The IFC5 alpha at `1a63082` illustrates
[a relationship with two named roles](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Hello%20Wall/hello-wall.ifcx#L1381-L1393).

[Architecture](README.md) · [Layer composition](layer-composition.md)
