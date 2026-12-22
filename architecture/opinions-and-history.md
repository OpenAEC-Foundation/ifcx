# Opinions and history

**OpenAEC proposal.** Save the current contributions of each editable
layer. Build the view from those contributions. Let Git keep the project
revisions. A team should be able to explain and edit today's model
offline, without replaying yesterday's edits.

## What survives a save?

At [revision R4 of column K1](federation-and-version-control.md#read-down-for-a-model-across-for-its-history),
the drawing shows 375 mm. Saving only that number would lose both the
engineer's proposal and the reason to review the decision.

![Architecture still contributes 350 mm, structure 450 mm and the decision 375 mm. The composed view shows 375 mm. The earlier structural value of 400 mm remains evidence for review.](diagrams/column-opinions.svg)

- **Keep all three current widths.** Architecture contributes 350 mm,
  structure 450 mm and decisions 375 mm. Remove the decisions layer
  from the view and K1 should measure 450 mm.
- **Keep the evidence.** [Decision 17](federation-and-version-control.md#what-did-the-team-agree-to)
  records the 350 and 400 mm proposals the team reviewed. A validator
  can compare 400 with today's 450 and reopen the decision offline.
- **Leave superseded edits in Git.** Restore the old architectural width
  of 300 mm or the earlier structural layer from a saved revision.
  That way, the reader only needs the current layers and their evidence.

## What an opinion says

An *opinion* is what one source contributes to a named entry at a path.
For K1, look up `K1` → `attributes` → `example::width` in each layer.
The name identifies the entry. A [component reference](storage.md#how-the-post-alpha-index-works)
locates its value. A reviewer can approve or question that contribution
separately.

The [post-alpha draft at e54b563](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp#L16-L50)
gives named entries in `attributes`, `children` and `inherits` three
possible states. The table follows the [prototype's attribute merge](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/sdk/cs/ifcx-sdk/IfcxFileOperations.cs#L90-L121)
for two ordered layers at the same path, without inheritance. Each row
is a separate choice for the upper layer. All widths are in millimetres.

| Upper layer | Lower width 400 | Lower width changes to 450 |
| --- | --- | --- |
| `VALUE 375` | 375 | 375 |
| `VALUE 400` | 400 | 400 |
| `DELETE` | No width | No width |
| `PASS_THROUGH` | 400 | 450 |
| Entry absent | 400 | 450 |

Omit an entry when a new layer has nothing to contribute. Preserve an
explicit `PASS_THROUGH` when reading and writing a source. For a child,
`DELETE` suppresses the named connection. The target may still be used
elsewhere. These states belong to the draft. The table does not define
a translation to alpha JSON.

## Why keep an equal value?

Two occurrences of a CAD block display text at height 2.5. One follows
the definition. The other explicitly sets 2.5. Now edit the definition.

![Both occurrences start at 2.5. After the definition changes to 3.5, the first follows it and the second keeps its explicit 2.5 override.](diagrams/explicit-override.svg)

Dropping the second override during compaction would change the next
edit. The [IFCCAD experiment](https://github.com/OpenAEC-Foundation/ifccad/blob/a5fa2ab71b295cbdb818756b3fccf962325fd2f3/docs/experiments/uuid-drawing-context.md#L162-L177)
preserves explicit presentation values until the author chooses to
follow the definition. Where the encoding allows it, a writer may share
storage for equal values while keeping each opinion distinct.

## How much history travels with a project?

| Output | What travels with it |
| --- | --- |
| Editable project (default) | Current opinions by source, import order, provenance, references and decision records |
| Flat export (explicit) | Effective model for a particular view. The recipient loses the ability to reconstruct the layers |
| History archive (optional) | Selected earlier sections and their order when a handover needs the history offline |

The [draft API](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-api.tsp#L78-L84)
explores several download modes. These OpenAEC choices describe intent.
Preserve existing historical sections on a round trip unless the user
explicitly requests a condensed copy.

**Layer order** sets precedence in a view. A **section** groups statements
with provenance such as dataset ID, version, author, time and application.
A **block** groups bytes for [efficient reading](storage.md#make-blocks-independently-readable).
A **Git revision** can capture many layers at once. The hosting service
can manage access and reviews. Keep undo, redo and crash recovery local
to the editor. A cached view can always be rebuilt from the ordered inputs.

## Compacting a sequence of edits

An editor may keep a snapshot plus a short sequence of changes. Apply
those changes in order to the exact base of the layer being edited.
Merge parallel edits [against their common base](federation-and-version-control.md#two-edits-or-two-contributions)
before compacting. Replace the sequence with a new snapshot when it
reproduces the same authored state and source information.

See [how three files can all use row zero](incremental-saves.md#how-can-three-files-all-use-row-zero)
for the difference between the identity of an entry and the location of
its value during compaction.

Suppose the decisions layer already sets 375 mm and structure sets 450 mm.

| Edit to the decisions layer | Next view |
| --- | --- |
| Omit width from a change to the finish | 375 mm |
| Withdraw the local width override | 450 mm |
| Author `DELETE` for width | No width |

**Open question.** How should a change file encode withdrawal? A full
replacement of the layer can omit the override. In an incremental change,
`PASS_THROUGH` alone cannot be assumed to undo an earlier `VALUE`.

## Checks to try

- Reopen R4 without Git. Check the three opinions, the 375 mm result,
  the review warning and the 450 mm result with decisions excluded.
- Repack both CAD occurrences, edit the definition and check both heights.
- Compare each source before and after compaction, including unknown
  attributes, child keys, inherited references and explicit deletions.
  Verify any supplied archive still reproduces its earlier revisions.

[Architecture](README.md) · [Layer composition](layer-composition.md) · [Compact storage](storage.md)
