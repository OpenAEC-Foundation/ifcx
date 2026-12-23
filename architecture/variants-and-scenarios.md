# Variant groups, variants and scenarios

**OpenAEC design proposal.** Keep independent choices separate. A team
can explore two pile plans and three schedules without making six copies
of the project. Save a combination worth sharing as a named scenario.

| Concept | Question | Example |
| --- | --- | --- |
| Variant group | Which alternatives are mutually exclusive for this choice? | Pile plan |
| Variant | What is one alternative within the group? | Plan B with eight short piles |
| Scenario | Which choices do we want to use together? | Site trial pairs plan B with the two-crew schedule |

## Two pile plans and three schedules

For a complete scenario, choose one variant from each required group.
Here the groups are **Pile plan** and **Schedule**. The arrows point from
the saved scenario to the two variants it selects.

![The Site trial scenario selects pile plan B, with eight short piles, and the two-crew schedule. Plan A, with six long piles, and the other two schedules remain available.](diagrams/variant-groups.svg)

Store references to stable group and variant identities. Renaming a plan
keeps the selection intact. Another scenario can reuse plan B with the
whole-job schedule. Adding a group for the estimate would let the team
vary pricing independently too.

Both plans describe the same job, driving the foundation piles. In each
view, the selected plan supplies the pile list for the [shared work](modelling-principles.md#one-project-several-hierarchies)
`werk-heien`. Planner schedules that work and Calc can price it. Switching
from six to eight piles calls for a fresh check of the duration and priced
quantity, even if the schedule still fits.

## Which combinations work?

| Schedule variant | Plan A · six long piles | Plan B · eight short piles |
| --- | --- | --- |
| Whole job | Fits all six | Fits all eight |
| Driving sequence for A | Fits the required layout | Blocked by the requirement for A |
| Two crews | P07 and P08 are missing for crew 2 | Crew 1 drives six and crew 2 drives the other two |

These checks cover the selections and task references in this example.
The team still needs to assess feasibility before approving the work.

- **Reusable schedule.** One task references the entire job. Omitting
  `elements` from its [work reference](https://github.com/OpenAEC-Foundation/ifcx-schema/blob/b897f79a5f6e2ac787c24a7847cab82fe93da749/parts/work.ifcx#L35-L54)
  lets it follow the selected scope.
- **Explicit requirement.** The planner designed a driving sequence for
  A's layout. The [reference follows the dependency](modelling-principles.md#which-way-should-a-reference-point).
  Store the reference to A on the schedule variant. Selecting B breaks
  this requirement even if every task target still exists.
- **Requirement implied by the data.** The second crew's task references
  the actual piles labelled P07 and P08 in B. Check their identities in
  the selected work. Finding matching labels elsewhere in the file is
  insufficient. The task references already explain why A fails.

## Switching a plan

Start with plan A and its driving sequence. Switch only the pile plan to B.

1. Keep the chosen schedule visible and explain that its sequence requires A.
   Let the planner inspect the mismatch and save a draft.
2. Offer the whole-job schedule, the two-crew schedule or a new sequence
   adapted to B. Wait for a choice. Preserve the original sequence for A.
3. Recheck the selected combination after the change. Block release while
   required selections, references or coverage checks remain unresolved.

A **project default** can select a scenario on open. A **local preview**
changes only the current session. Saving a new scenario leaves the default
intact. Record **approval** as a separate decision tied to the choices and
[revisions reviewed](federation-and-version-control.md#what-did-the-team-agree-to).
A later change to a selected variant can require a new review.

## Selection and composition

A variant may identify an ordinary object such as a [pile plan](https://github.com/OpenAEC-Foundation/ifcx-schema/blob/b897f79a5f6e2ac787c24a7847cab82fe93da749/parts/foundation.ifcx#L225-L237).
Several alternatives can coexist in one layer. A variant may also select
several layers, for example a faster schedule and the extra cost of a
second rig. A [layer](layers-and-sections.md) groups independently authored
contributions. A revision identifies a state of one contribution over time.

Resolve the scenario before applying [layer precedence](layer-composition.md#from-a-project-file-to-a-view).
Include the shared inputs and selected layers in project order. Where
alternatives coexist in a layer, follow the selected objects when finding
tasks and quantities. A later layer can replace a value at the same path,
but tasks with distinct paths from both schedules would survive. Counting
every task in the file could schedule the same work twice.

The proposed role of `ifcx-api` is to resolve selections and explicit
requirements for all tools. Check that the selected variants exist and
belong to the specified groups. Report duplicate or missing selections.
Domain validators then check the composed view. In this example, each
selected pile should be scheduled once for driving and priced once for
that job.

## Basis and scope

The IFC5 alpha at `1a63082` defines [nodes](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp#L14-L19)
and illustrates [attribute replacement at a path](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/composition/compose.ts#L26-L57).
The selection rules above are proposed for OpenAEC. The shared definitions
for groups, scenario references and requirements still need agreement in
[ifcx-schema](https://github.com/OpenAEC-Foundation/ifcx-schema).

[Architecture](README.md) · [Modelling principles](modelling-principles.md) · [Project API](project-api.md)
