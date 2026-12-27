# OpenAEC IFCX architecture

**Working draft · v0.1**

Each discipline contributes to one shared model. Authors can describe
the same object at the same path or connect distinct objects through
references. The aim is to preserve that meaning across applications,
storage formats and project revisions.

## Start with one edit

Move pile P03 from Monday to Tuesday in [the six-pile example](../examples/README.md#six-piles-two-jobs).
The planner changes two tasks. The estimator still prices one job covering
six piles. Both tools refer to the same work, even when they organise it
differently.

| Step | Where to start | What to check |
| --- | --- | --- |
| Model the work | [Shared objects and references](modelling-principles.md#reusing-shared-domain-objects) | Moving a pile preserves the identity of the work. |
| Save the edit | [Project API](project-api.md) and [lossless saves](saving-and-merging.md) | Only the intended planning data changes. An unrelated price edit survives. |
| Reopen in another tool | [Expected references and total](../conformance/README.md#reusing-shared-work) | Each pile is scheduled once. The estimate still covers all six. |

The [Rust example](../crates/ifcx-api/examples/pile_driving.rs) exercises
the edit on JSON sources. Record what the applications actually read back
in [the cross-tool test tracker](https://github.com/OpenAEC-Foundation/ifcx/issues/18).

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
| [Hybrid storage for Beatrix](storage.md#hybrid-storage-for-beatrix) | Can one package use different index encodings per layer? | Changing a price in Calc without decoding the CAD index |
| [Incremental saves and compaction](incremental-saves.md) | When do row numbers change and how do references stay valid? | Removing K2 and saving two more edits to the width table |

These are OpenAEC design choices informed by the
[IFCX Core project](https://info.buildingsmart.org/standards/calls-for-participation/ifcx-core-modularisation-call-for-project-sponsorship/)
and the [IFC5 alpha node model at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp#L14-L19).

## Questions for future discussions

| Design question | Where to follow it |
| --- | --- |
| How can independently authored sources keep their schema versions when bundled together? | [Schema compatibility](https://github.com/OpenAEC-Foundation/ifcx-schema/issues/6#issuecomment-7995774261) and [shared imports](https://github.com/OpenAEC-Foundation/ifcx/issues/15) |
| How can several proposals for one value coexist, and when does a decision need review? | [Pile tip level](https://github.com/OpenAEC-Foundation/ifcx-schema/issues/11) and [review check](../conformance/README.md#pile-tip-level) |
| How do tools agree on scenario selections and requirements? When is a separate branch useful? | [Variant groups](https://github.com/OpenAEC-Foundation/ifcx-schema/issues/12) and [federation and version control](federation-and-version-control.md) |
| Which drawing data can travel with a model while keeping links to its elements? | [Plan view and source references](https://github.com/OpenAEC-Foundation/open-bim-suite/issues/513) |
| How do writers prevent lost updates to a file or a project with several sources? | [Local writers](https://github.com/OpenAEC-Foundation/ifcx/issues/13) and [server transactions](https://github.com/OpenAEC-Foundation/ifcx/issues/14) |
| How can an edit withdraw an override and reveal the lower value again? | [Opinions and history](opinions-and-history.md) and [incremental saves](incremental-saves.md) |
| How can a reader recover editable layers and their imports from a combined file? | [Question on the post-alpha draft at `e54b563`](https://github.com/buildingSMART/IFC5-development/pull/105#issuecomment-7995760799) |
| Which encoding and block sizes suit selective reads and small edits? | [Compact storage](https://github.com/OpenAEC-Foundation/ifcx/issues/16) and [on-demand reads](https://github.com/OpenAEC-Foundation/ifcx/issues/17) |

The [OpenAEC sections experiment](storage.md#openaec-sections-01-experiment)
can [reconstruct ordered sources](../conformance/README.md#experimental-section-package)
from a package. Its layer mapping is an OpenAEC proposal. The adapter
currently reads the whole package and cannot write it back.

## When to revisit a principle

Use these defaults across disciplines. Domain decisions such as how to
measure driven length belong in the relevant [schema](https://github.com/OpenAEC-Foundation/ifcx-schema).
Revisit a principle when an upstream change affects it or a concrete
example loses identity, meaning or data.

Record a proposed change on the relevant page with its status, rationale,
upstream revision and the smallest example that shows the problem. Link to
the [expected result](../conformance/README.md) when available.
