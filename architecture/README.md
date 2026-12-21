# Architecture

Start from the [IFCX Core project](https://info.buildingsmart.org/standards/calls-for-participation/ifcx-core-modularisation-call-for-project-sponsorship/)
and the [alpha schema at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp).
The [post-alpha proposal](https://github.com/buildingSMART/IFC5-development/pull/105)
is under development.

## Open questions

| Topic | Question | Starting point |
| --- | --- | --- |
| Identity | Which identifiers survive a save, an independent copy or the replacement of a component? | [Local identifiers and context](https://github.com/buildingSMART/IFC5-development/discussions/158) |
| Composition | How should contributions to the same field combine, and when should the application surface a conflict? | [IFCCAD discussion](https://github.com/buildingSMART/IFC5-development/discussions/156) |
| Relationships | What follows from the hierarchy, and what needs an explicit reference or order? | [Child relationships](https://github.com/buildingSMART/IFC5-development/discussions/160) |
| Storage | Which references must remain stable when tables and indexes are rebuilt? | [Post-alpha index](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp) |

For a proposed decision, record its status, upstream revision, rationale and
the smallest example that distinguishes the alternatives. Link to the affected
[schemas](../schemas/) and [checks](../conformance/). Behaviour observed in a
consumer application can motivate a question without settling it.
