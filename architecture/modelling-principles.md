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

Give each fact one authoritative representation per independent contribution.
Use [separate layers for competing proposals](proposals-and-derived-values.md)
and identify the inputs behind any stored calculation.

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

## Reusing shared domain objects

**Any application that creates shared domain objects should also let
users select existing ones, regardless of which application created them.**
This applies to work, materials, quantities and openings.

1. **Find candidates.** Look in the project for objects of the right kind.
   Show their names, sources and relevant differences. A matching name or
   set of building elements can suggest a match. Let the author confirm
   which object they mean.
2. **Reuse or create.** Keep an existing reference when editing. When the
   author selects an object, reference its exact path. If the author needs
   a new independent object, give it its own persistent UUID in a writable
   layer. Keep it stable when the name or scope changes.
3. **Keep edits local.** Changing a task or cost item should change its own
   data and references. Changing the shared object itself is a separate
   decision. Show which other tasks or cost items may need review.

When independent authors create two objects for the same purpose, keep
both paths during [composition](layer-composition.md). Reconciling them
requires an explicit choice. Update the affected references in writable
layers and flag outstanding references before retiring either object.

## One project, several hierarchies

Physical parts, tasks and cost items each have their own structure.
A task can refer directly to a pile. Supplying and driving the same pile
are different jobs. The pile alone cannot tell an estimator which job
the planner scheduled.

A task and a cost item can refer to a shared scope of work (`Work`)
when they describe the same job.

![A Monday task schedules the work of driving six piles. A cost item prices that same work, which applies to piles P01 through P06.](diagrams/shared-work.svg)

Both the task and the cost item depend on the work. Either the planner
or the estimator can define it first. The other should be able to select
it by its existing path. A separate supply item points to the supply work
even though both jobs involve all six piles.

The [OpenAEC work schema](https://github.com/OpenAEC-Foundation/ifcx-schema/blob/v2026.52.1/parts/work.ifcx)
defines the full scope in the `elements` field of `openaec::work`.
A task or cost item can list its own subset in an `openaec::work::reference`
entry. Omitting `elements` from that entry means the whole scope.

| Driving the piles | Monday task | Tuesday task | Cost item |
| --- | --- | --- | --- |
| One task | P01–P06 | — | All six |
| Split over two days | P01–P03 | P04–P06 | All six |
| Move P03 to Tuesday | P01–P02 | P03–P06 | All six |

Only the task assignments change. The driving work keeps its path and
the estimator counts six piles once. If a seventh pile is added to the
work itself, review both schedule coverage and the priced quantity.

A task split alone needs no new work identity. If the team needs a
separate progress record for each pile, each part can have its own path
within the work, such as `driving/a` for P01. Count the work once.

See the [six-pile example](../examples/README.md#six-piles-two-jobs) and
[expected result](../conformance/README.md#reusing-shared-work).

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
