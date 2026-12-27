# Layers, revisions and sections

**OpenAEC design proposal.** Keep a contribution's identity when moving it
between files. A single file is a convenient handover. Use an import when
several independently maintained projects need to follow the same source.

Choose the file boundary and the encoding independently. A drawing
can stay in its own file while a team revises it, then travel with
the estimate in a single package. [Hybrid storage for Beatrix](storage.md#hybrid-storage-for-beatrix)
explores keeping the drawing index binary and the estimate index in
JSON. Packing the two together leaves their identities, schema imports
and composition order intact.

## Two schedules, one estimate

Suppose two teams maintain their own schedules in Planner. The tender
team splits the driving of six piles over Monday and Tuesday. The site
team wants to do it all on Monday. Both teams use the same estimate from
Calc. The filenames and prices below are illustrative.

![The tender and site projects each import their own schedule, the same six-pile work and one shared estimate from Calc.](diagrams/shared-estimate.svg)

Each arrow represents an import. The planner and estimator refer to the
same [scope of work](modelling-principles.md#one-project-several-hierarchies),
`werk-heien`. The two schedules can change independently. Each view prices
the work once, regardless of how many tasks cover it.

Suppose Calc revises the driving rate from EUR 250 to EUR 275 per pile.
The estimator saves the rate and line total once in `costs.ifcx`. When each
working project reloads that source, the driving item changes from
**EUR 1,500 to EUR 1,650**. Neither schedule needs editing.

A single shared file could hold both schedules too. The import helps when
the teams exchange their drafts separately. Calc can then publish one
revised estimate without having to update and redistribute both drafts.

For a **submitted tender**, freeze the inputs at submission. Pin the exact
revisions or include them in a self-contained snapshot. If the tender went
out at EUR 1,500, opening it later must still show that amount. A relative
import of a mutable file alone cannot guarantee this.

## What stays the same when the estimate changes?

| Concept | Meaning | Example |
| --- | --- | --- |
| Layer | A contribution the team can edit and publish independently | The same estimate before and after the price change |
| Layer version | One revision of that layer, when tracked | The estimate used for the tender |
| Layer stack | The selected contributions in composition order, from lower to higher priority | Work, tender schedule, estimate |
| Section | Nodes grouped with the dataset, author, time and application they came from | The revised driving item can retain a different author from the unchanged supply item |
| Opinion | A source's statement about one named entry at a path | The estimate item attribute on `post-heien` |
| File | A physical container | A separate estimate or a package containing the whole tender |

First resolve the chosen revision of each layer. Then [compose the layers](layer-composition.md#from-a-project-file-to-a-view)
in the view's order. Saving a newer estimate gives it no extra priority.
A [Git commit](federation-and-version-control.md) can record several layers
together. Keep earlier edits in version control by default. Preserve
[any history included in a handover](opinions-and-history.md#how-much-history-travels-with-a-project).

## Inside a combined file

A section resembles a small document with its own header and nodes.
In the post-alpha draft, the file owns the imports and component tables.
A section can point to a row in one of those tables. Extracting the
section alone would leave that reference without its value.

For example, one possible arrangement of the revised tender draft is shown
below. The layer names on the left describe the mapping we need to preserve.
The rows show the totals within two complete estimate items.

```text
Layer           Sections in the index               Shared component table
Work            Piles and scopes of work
Planning        Monday and Tuesday tasks
Estimate        Original supply item   ──────────►  Row 0   EUR 2,400
                Revised driving item   ──────────►  Row 1   EUR 1,650
```

The two estimate sections belong to **one** current estimate. One section
could also hold both items if they share their origin. Section count alone
cannot tell us how many independently editable layers a file contains.

When [compacting earlier edits](incremental-saves.md), work within each
layer. A previous price in the same estimate can move to history. A price
proposed by a second, independent estimate stays in that layer even when
the first estimate takes precedence.

## What an editable handover must preserve

1. **Identify the sources.** Record the entry point, stable layer identities,
   selected revisions when known, ordered imports and the schema versions
   each source uses. Keep the mapping from layers to their sections explicit.
2. **Pack the contributions.** Preserve each layer's current [opinions](opinions-and-history.md#what-survives-a-save),
   including overridden values, their provenance and unfamiliar data.
   When combining compatible tables, [remap every component reference](storage.md#one-window-three-addresses).
3. **Reopen and extract.** Rebuild the selected source with the tables,
   schemas and dependencies it needs. Preserve object paths, references
   and import relationships. Check each layer before comparing the view.
   An estimator must still be able to edit just the estimate.

If the encoding cannot preserve those boundaries, keep the separate sources.
Offer a [flat export](opinions-and-history.md#how-much-history-travels-with-a-project)
only as an explicit choice. A matching total alone cannot prove that
the original layers survived. After extracting the estimate, verify that
the price change still reaches both working schedules and leaves the
submitted tender intact.

## What IFC5 development defines

- **Alpha at `1a63082`.** The [layer stack](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/layers/layer-stack.ts#L7-L28)
  takes IFCX documents as layers. The [current OpenAEC API](project-api.md)
  works with JSON sources.
- **Post-alpha draft at `e54b563`.** The [index](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp#L43-L87)
  groups nodes by provenance. The [server API](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-api.tsp#L19-L46)
  distinguishes layer IDs and version IDs. The [server test](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/sdk/server/cs/Test/Roundtrip.cs#L46-L96)
  submits two successive versions to one layer. The [SDK tests](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/sdk/cs/ifcx-test/IfcxSDKTest.cs#L105-L141)
  show how several sections can survive even after history is condensed.

**Open question.** How should a combined file identify which sections belong
to each layer and revision, including each source's original imports?
The draft section header has a dataset ID and data version. It specifies
no mapping to the server's layer and version IDs. One option to explore
is an ordered list of layers in the package index, each pointing to its
sections and dependencies. This is an OpenAEC proposal. The current Rust
API does not pack or unpack these sections.

[Architecture](README.md) · [Compact storage](storage.md) · [Opinions and history](opinions-and-history.md)
