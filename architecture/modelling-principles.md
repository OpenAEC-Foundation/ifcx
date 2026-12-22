# Modelling principles

When connecting two objects, ask **which one depends on the other?**
Then ask **what should the reference still point to after a change?**

## Choosing what to model

| Modelling task | Use |
| --- | --- |
| Describe an existing object | An attribute on its path |
| Identify a part within a whole | A stable key in `children` |
| Reuse a definition | `inherits` |
| Express a dependency between objects | A reference in an attribute on the dependent object, pointing to what it uses |
| Track the connection itself | A relationship with its own identity and named endpoints |

A [domain schema](https://github.com/OpenAEC-Foundation/ifcx-schema) defines each attribute's meaning,
its units where relevant, and the role and allowed targets of a reference.

## Which way should a reference point?

**Follow the dependency.** If A depends on B, put the reference in an
attribute on A and point it at B. Ask which object could still be
recorded independently if the other had never existed.

In the Weka Hills example, two boreholes each record an interval of
alluvium. The ground model interprets those intervals as a single
layer. The observations can stand on their own. The interpretation
depends on both.

![The interpreted alluvium layer in the ground model references the observed alluvium intervals in boreholes WH_011 and WH_012.](diagrams/boreholes.svg)

The solid arrows show what belongs to each structure. The dashed arrows
point to the exact observations used, down to the interval within each
borehole. In the IFC5 alpha example at `1a63082`, the
[interpreted layer](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Geotech/WekaHills_GeologyModel.ifcx#L59-L87)
stores both references in `bsi::ifc::geotechnicalStratum` under
`observations[].ref`. Their targets are the alluvium intervals in
[WH_011](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Geotech/WekaHills_GI.ifcx#L59-L76)
and [WH_012](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Geotech/WekaHills_GI.ifcx#L129-L147).

A second model can interpret the same observations differently without
editing either borehole. To find the models that use an interval, look
up incoming references in the composed model. Storing a list of models
on each interval would require updating the field records every time
someone creates or retires an interpretation.

If the dependency gives no clear direction, ask who makes the statement
and define that role in the schema.

## Replacing a door closer

A door type defines a closer position once. Door 102 inherits it. The
child key `k7` gives the position its address, `door102/k7`. An attribute
at that path can describe the position on this door without changing the
type or any other door.

![Door 102 has a position that previously held closer A and now holds closer B. The damage report still refers to closer A.](diagrams/door-closer.svg)

Replacing A with B leaves both references intact. The dimension still
refers to the position. The damage report still refers to closer A,
even if A moves to another door.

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

![A Monday task schedules the work of driving six piles. A cost item prices that same work, which applies to piles P01 through P06.](diagrams/shared-work.svg)

The task and cost item both depend on the work. Neither needs to point
to the other. Moving the task to Tuesday leaves the work and priced
quantity unchanged.

If the team needs progress per pile, each part can have a path within the
work. For example, `driving/a` identifies the job of driving pile P01.
Count the work once, even when both the whole and its parts are visible.

## One beam, several representations

A physical beam, an analytical member and a set of finite elements can
all describe the same span. They change independently. The
[structural analysis example](structural-analysis.md) shows where the
references go and what to review when a column moves.

## Open questions

- When copying an assembly, which references should point to new objects
  and which should retain their original targets? See the
  [discussion of local identifiers and context](https://github.com/buildingSMART/IFC5-development/discussions/158).
- How should a schema express an ordered set of children when order matters?
  See the [discussion of child relationships](https://github.com/buildingSMART/IFC5-development/discussions/160).

The IFC5 alpha at `1a63082` illustrates
[a relationship with two named roles](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Hello%20Wall/hello-wall.ifcx#L1381-L1393).

[Architecture](README.md) · [Layer composition](layer-composition.md)
