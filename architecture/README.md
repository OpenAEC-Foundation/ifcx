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
| [Structural analysis](structural-analysis.md) | How can a solver refine its mesh without changing the building? | One physical beam, one analytical member and four finite elements |
| [Layer composition](layer-composition.md) | How do separate contributions form one view? | Adding a drawing label to a window |
| [Storage](storage.md) | What must stay stable when records move? | Finding the same window after rebuilding an index |

These are OpenAEC design choices informed by the
[IFCX Core project](https://info.buildingsmart.org/standards/calls-for-participation/ifcx-core-modularisation-call-for-project-sponsorship/)
and the [IFC5 alpha node model at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp#L14-L19).

## Questions for future discussions

| Topic | Starting question |
| --- | --- |
| Shared schemas | When should two disciplines share a definition, and how can it evolve without breaking existing files? |
| Validation | Which checks apply to a single contribution and which require the composed model? |
| Project references | How can a reader locate the right contribution when a project spans several files? |
| Variants and history | How can a team compare alternatives within a revision and recover the exact model it issued? |

## When to revisit a principle

Use these defaults across disciplines. Domain decisions such as how to
measure driven length belong in the relevant [schema](https://github.com/OpenAEC-Foundation/ifcx-schema).
Revisit a principle when an upstream change affects it or a concrete
example loses identity, meaning or data.

Record a proposed change on the relevant page with its status, rationale,
upstream revision and the smallest example that shows the problem. Link to
the [expected result](../conformance/README.md) when available.
