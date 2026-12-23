# Examples

## One object across two layers

These synthetic alpha documents have distinct document IDs. Their contributions
address the same object by its path.

1. [Base](shared-path/base.ifcx) supplies the object's name.
2. [Annotation](shared-path/annotation.ifcx) supplies a drawing label.

Read the two documents together and compare the composed data with the
[expected result](../conformance/README.md#shared-path).
Both attributes use the local `example` namespace and are defined inline
for this exercise.

## Pile tip level

Open [project.ifcx](pile-tip/project.ifcx). It defines the example attributes
and imports three synthetic layers from lowest to highest priority.

1. [Geotechnical proposal](pile-tip/geotechnical.ifcx) sets the design tip of P01 to −18.0 m.
2. [Pile plan](pile-tip/pile-plan.ifcx) sets its head to −0.5 m and proposes a tip at −17.5 m.
3. [Decision](pile-tip/decision.ifcx) sets only the tip to −17.8 m.

The example fixes one variant, a vertical pile at path `paal-01` and levels
in metres relative to NAP. The decision file contains only the override.
Try [changing the view](../conformance/README.md#pile-tip-level) while keeping
the [original proposals](../architecture/proposals-and-derived-values.md) intact.

## Six piles, two jobs

Use the synthetic [heiwerk.ifcx](https://github.com/OpenAEC-Foundation/ifcx-schema/blob/v2026.52.1/examples/heiwerk.ifcx)
from schema release `v2026.52.1`. Both supplying and driving the piles
involve P01 through P06. The two tasks and the driving cost item all
reference `werk-heien`.

Move P03 from Monday to Tuesday in the `elements` of the two task
references. Update the task labels to match the new ranges. Leave both
work objects and cost items intact. Save, reopen and compare the result
with the [shared work case](../conformance/README.md#reusing-shared-work).

## Move P03 in a layered project

[project.ifcx](project-edit/project.ifcx) imports [work](project-edit/work.ifcx),
[planning](project-edit/planning.ifcx) and [costs](project-edit/costs.ifcx)
in that order. This small synthetic adaptation of the
[six-pile example](#six-piles-two-jobs) keeps just the records for the edit.
Schema definitions and the original project hierarchy are omitted. All
prices and dates are illustrative.

Run `cargo run -p ifcx-api --example pile_driving`. The
[example wrapper](../crates/ifcx-api/examples/pile_driving.rs) copies the
project into a temporary directory, changes both tasks together, saves only
planning and checks the [reopened source](../conformance/README.md#project-edit).
The original files stay untouched.

## Read a section package

Pack the **contents** of [sections](sections) at the root of a ZIP named
`sections.ifcx`. Include [the index](sections/index.json),
[the mapping](sections/openaec-layers.json) and
[the table](sections/tables/note.ndjson). The lowest layer takes sections
2 and 1 in that order. The higher layer takes section 0. Both write to
`/wall`. See [the expected sources](../conformance/sections.json).

Run `cargo run -p ifcx-storage --example inspect_sections -- sections.ifcx`
to check an archive. The tests build the example in memory.
