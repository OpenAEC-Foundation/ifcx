# Layer composition

**Keep the layer order explicit and check disagreements separately.**
Two authors can contribute to one object by addressing the same path.
A project can require review even when the composed value is unambiguous.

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

## Decide which documents belong together

**OpenAEC proposal.** Use an ordinary IFCX file, conventionally
`project.ifcx`, as the entry point for the default view. The building
project has its own identity in the model. Several entry points can
present different views of that same project.

![The default project and an analysis view both import the same structural subproject. That subproject imports the frame and foundations.](diagrams/project-views.svg)

The arrows represent imports. An engineer can open the structural
subproject alone or include it in either view. A solo author can keep
everything in one file. No project wrapper is needed in that case.
See [two schedules sharing one estimate](layers-and-sections.md#two-schedules-one-estimate)
for a reason to keep one source external.

| Mechanism | What it expresses | Example |
| --- | --- | --- |
| `children` | Structure within a hierarchy | A borehole contains observed intervals |
| An attribute containing a `ref` | An object depends on another object | An interpreted stratum points to those intervals |
| `imports` | Documents to load, including schemas and model contributions | A project brings the investigation and interpretation together |

Prefer [object references across disciplines](modelling-principles.md#which-way-should-a-reference-point).
A ground model can refer to an observation without knowing its filename.
Move the observation to another file, preserve its path and update the
project imports. If the target is absent from the current view, preserve
the reference and report it as unresolved. Use a direct import when
opening one document should also load another.

## From a project file to a view

1. **Federate.** Resolve the selected imports into an ordered list of
   contributions. Retain the source of each value so tools can explain
   overrides. Report missing inputs and import cycles.
2. **Compose.** At the same path, a later contribution to the same
   attribute replaces the earlier value. Other attributes survive.
   An omitted attribute leaves the earlier value in place. Resolve
   inheritance and child paths using IFCX composition.
3. **Validate.** Check each input, compare sources before composition
   discards their differences, and inspect the resulting model. Report
   problems without silently changing the order or the values.

**Version control** can recover the files for any of these steps.
A newer commit gives a layer no extra precedence. Follow
[column K1 through four revisions](federation-and-version-control.md)
to see why the sources matter even when the result stays the same.

## Set precedence with ordinary layers

Start with the fewest layers the authors can maintain independently.
List them from lowest to highest priority. For a column, the architect
may own the name and finish while the engineer owns its section.

| Order | Contribution | Fields written |
| --- | --- | --- |
| 1 | Preliminary design | Name, width, finish |
| 2 | Structural design | Width, concrete grade |
| 3 | Architectural finish | Final name and finish |
| 4 | Agreed exceptions | Only the values the team explicitly settled |

**Whole layer.** Use the stack order when one contribution can override
another everywhere they overlap.

**Domain or attribute.** If the desired order reverses for some fields,
split the contributions by responsibility. For example, the last finish
layer should omit the width. Copying an old width into it would undo the
engineer's change.

**One exception.** Write a targeted override on the original path in a
decisions layer. A single decisions layer can handle many exceptions.

Create another layer for an independent authoring responsibility, a
review boundary or a distinct priority. Keep related edits together.
A file is a storage unit, a layer is an ordered contribution and a domain
defines meaning. A domain can span several layers.

[Select the variants in a scenario](variants-and-scenarios.md#selection-and-composition)
before applying precedence. Alternatives may share a layer, and a single
variant can bring several layers into the view.

## Choose the unit of replacement

The alpha implementation replaces **one whole attribute** at a shared
path. If the first layer supplies `example::section` as
`{"width": 300, "height": 500}` and the next supplies `{"width": 350}`,
the resulting section has no height. Layer order cannot recover it.

Use separate attributes when authors must edit width and height
independently. Keep a value and its unit together when replacing one
alone could change the meaning. The [shared schema](https://github.com/OpenAEC-Foundation/ifcx-schema)
should define that boundary so every reader applies the same rule.

See how [two proposals for the tip level of P01](proposals-and-derived-values.md#two-proposals-for-one-design)
affect the calculated pile length.

An explicit override can matter even when it equals the value below it.
See [how two occurrences respond to a change in their definition](opinions-and-history.md#why-keep-an-equal-value).

## Decide when to review

These are proposed OpenAEC validation policies for a group of layers.
They all produce the same composed model for the same ordered inputs.

| Policy | When two sources disagree |
| --- | --- |
| Ordered | Accept the override according to layer order |
| Warn | Show the differing values and their sources |
| Review | Require a current decision before release. Keep the working view available |

Without a review policy, ordinary composition is sufficient. For a team,
start with one configuration node in the entry file's `data`. A project
can narrow checks to a domain, an attribute or a particular object.
Read the configuration before evaluating the layers it governs.
If shared office rules are added later, define how the project loads
and overrides them without letting a rule choose its own precedence.

When two authors have equal authority and must agree, choose **Review**.
The stack still provides a reproducible working view. A validator can
flag disagreements even when Git merges the files cleanly.

## Where the application fits

Let a project API resolve the inputs, expose the source of each value
and run the checks. Keep the core responsible for composing the
ordered inputs.
Let authors choose a writable layer and save only their contributions.
A reader that ignores the optional review rules can reproduce the
ordered model but cannot certify that it meets the project's release rules.

If the team agrees on an exception, add the override to a normal layer.
[Record what was agreed](federation-and-version-control.md#what-did-the-team-agree-to)
so the next change can trigger review.

## Reopening an earlier drawing

A drafter changes a window label from `W-01` to `W-02`.
The model still contains one window at the same path.

| Layers in the view | Earlier revision | Later revision |
| --- | --- | --- |
| Design alone | Window without a label | Window without a label |
| Design and drawing | Window labelled `W-01` | Window labelled `W-02` |

Read across a row to compare revisions. Read down a column to compare
views of one revision.

## Checks to try

- Change the label to `W-02` and save only the drawing layer. The design
  file should remain byte-for-byte unchanged. Opening it alone should show
  no drawing label.
- Add a cost attribute the drawing tool cannot interpret. Edit the label
  and reopen the model in a cost tool. The original cost value should still
  be present. The [reader tests](../crates/ifcx-core/tests/roundtrip.rs)
  cover preservation on a single read and write.

## Basis and scope

The IFC5 alpha at `1a63082` illustrates [an entry layer built from selected files](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-cli/ifcx-cli.ts#L85-L103),
[attribute replacement at a shared path](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/composition/compose.ts#L26-L57),
[inheritance and child paths](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/composition/compose.ts#L122-L180)
and [an attribute on one occurrence](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Hello%20Wall/hello-wall-add-specific-fire-rating.ifcx#L20-L35).
The examples here assume an explicit, resolved layer order.
[Upstream issue #144](https://github.com/buildingSMART/IFC5-development/issues/144)
and [PR #148](https://github.com/buildingSMART/IFC5-development/pull/148)
describe import precedence and duplicate nested imports.
The [IFCCAD discussion](https://github.com/buildingSMART/IFC5-development/discussions/156#discussioncomment-19147465)
covers explicit conflict resolution. The project conventions and policies
above are design guidance for OpenAEC.

[Architecture](README.md) · [Federation and version control](federation-and-version-control.md) · [Compact storage](storage.md)
