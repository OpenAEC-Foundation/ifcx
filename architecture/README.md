# OpenAEC IFCX architecture

**Working draft · v0.1**

Each discipline contributes to one shared model. Authors can describe
the same object at the same path or connect distinct objects through
references. The aim is to preserve that meaning across applications,
storage formats and project revisions.

## Topics

| Topic | Main question | Example |
| --- | --- | --- |
| [Modelling principles](modelling-principles.md) | Which way should a reference point, and what needs its own identity? | Interpreting boreholes, replacing a door closer and scheduling pile driving |
| [Proposals and derived values](proposals-and-derived-values.md) | When can several values for one fact coexist? | Two proposals for the tip level of P01 and a calculated pile length |
| [OpenAEC Launcher](launcher.md) | How can each user open the same IFCX file in their preferred tool? | A planner and an engineer opening the same foundation project |
| [Project API](project-api.md) | How can an application edit one source while reading the whole project? | Moving P03 between tasks in one operation |
| [Structural analysis](structural-analysis.md) | How can a solver refine its mesh without changing the building? | One physical beam, one analytical member and four finite elements |
| [Variant groups, variants and scenarios](variants-and-scenarios.md) | How can teams combine alternatives and catch incompatible choices? | Two pile plans and three schedules |
| [Layer composition](layer-composition.md) | Which contributions form a view and which overrides require review? | Sharing a structural subproject between two views |
| [Layers, revisions and sections](layers-and-sections.md) | When should a project import a file, and what must survive packing? | Two Planner schedules sharing one Calc estimate |
| [Federation and version control](federation-and-version-control.md) | Why can a decision need review when the composed model looks unchanged? | Following column K1 through four revisions |
| [Saving and merging](saving-and-merging.md) | How does an application save a file it only partly understands? | Changing a task while a colleague saves the same file |
| [Opinions and history](opinions-and-history.md) | Which contributions survive a save and which edits belong in Git? | Reopening a decision on K1 and editing two occurrences of a CAD block |
| [Compact storage](storage.md) | How can we read one value without decoding the entire model? | Finding a window label after repacking component tables |
| [Incremental saves and compaction](incremental-saves.md) | When do row numbers change and how do references stay valid? | Removing K2 and saving two more edits to the width table |

These are OpenAEC design choices informed by the
[IFCX Core project](https://info.buildingsmart.org/standards/calls-for-participation/ifcx-core-modularisation-call-for-project-sponsorship/)
and the [IFC5 alpha node model at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp#L14-L19).

## Questions for future discussions

| Topic | Starting question |
| --- | --- |
| Shared schemas | When should two disciplines share a definition, and how can it evolve without breaking existing files? |
| Validation | How should a schema express which disagreements require review? |
| Project references | How should a reader handle repeated imports and unavailable external sources? |
| Incremental changes | How should a change file withdraw an override so the lower value becomes visible again? |
| Compact storage | Which block sizes work well for both selective reads and small edits? |
| [Variants and scenarios](variants-and-scenarios.md) | How should a project encode group membership, selections and requirements? |
| Variants and history | When should a design alternative use a separate view, a branch or both? |

## When to revisit a principle

Use these defaults across disciplines. Domain decisions such as how to
measure driven length belong in the relevant [schema](https://github.com/OpenAEC-Foundation/ifcx-schema).
Revisit a principle when an upstream change affects it or a concrete
example loses identity, meaning or data.

Record a proposed change on the relevant page with its status, rationale,
upstream revision and the smallest example that shows the problem. Link to
the [expected result](../conformance/README.md) when available.
