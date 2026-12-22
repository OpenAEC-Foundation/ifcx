# Federation, composition, validation and version control

**Worked example · OpenAEC proposal.** The structural engineer changes
column K1 from 400 to 450 mm. The drawing still shows 375 mm. What changed,
and can the team issue the drawing?

| Responsibility | Question | Answer for K1 |
| --- | --- | --- |
| Federation | Which contributions do we bring together, in what order? | Architecture, structure, then decisions |
| Composition | Which width appears in the model? | The last contribution sets 375 mm |
| Validation | Does the decision still cover the inputs? | The engineer changed a reviewed value. Reopen the decision |
| Version control | What changed between revisions? | Only the structural contribution changed from R3 to R4 |

## Read down for a model, across for its history

Each revision is a snapshot of the same project. All three layers use
the same object path (shortened to `K1`) and attribute `example::width`.
All widths in this synthetic example are in millimetres. A dash means
that the layer contributes no width.

![K1 across four revisions. The structural width rises from 400 to 450 mm in R4. The decisions layer still supplies 375 mm, so the model stays at 375 mm and the decision needs review.](diagrams/column-revisions.svg)

- **R1.** The architect proposes a 300 mm column.
- **R2.** The architect changes the width to 350 mm. The engineer proposes
  400 mm. Structure comes later in the stack, so the model shows 400 mm.
  The project requires review when these two sources disagree.
- **R3.** The team agrees on 375 mm. A separate layer contributes that value
  and records the two proposals the team reviewed.
- **R4.** The engineer changes 400 to 450 mm. The decision still wins in
  the stack. Comparing only the composed models would miss the change.

**Layer order determines precedence within a revision.** A reviewer
can inspect R4 with the decision in place, or temporarily leave out the
decisions layer to see the engineer's 450 mm proposal.

## Two edits or two contributions?

![Two branches of one structural layer merge into a new revision. In a federation, the architectural, structural and decision layers remain separate.](diagrams/merge-and-federation.svg)

**Two edits to one layer.** Suppose two engineers start from the same
300 mm width in `structure.ifcx`. One changes it to 350 mm, the other
to 400 mm. A [three-way merge](https://git-scm.com/book/en/v2/Git-Branching-Basic-Branching-and-Merging)
compares both branches with their common base. An IFCX-aware merge tool
could match edits by path and attribute. If the team settles on 375 mm,
the merged revision of that layer contains 375 mm.

**Two independent layers.** In R2 the edits belong to separate files.
Git can merge them cleanly even though the disciplines disagree about
K1. Keep both contributions. In R3 the decision adds a third contribution
without rewriting either source.

## What did the team agree to?

| Agreement | Record it as | When structure changes to 450 mm |
| --- | --- | --- |
| Follow the engineer's width | Structural layer takes precedence | The model follows the new width |
| Accept this particular 400 mm proposal | Approval tied to the reviewed source and value | The earlier approval no longer applies |
| Set a separate width of 375 mm | An override plus a decision recording the inputs | The model keeps 375 mm. Review the decision again |

K1 uses the third option. Treat the decision as an [object with its own identity](modelling-principles.md#choosing-what-to-model)
when a reviewer needs to refer to it or track its history.

For example, the following two entries could live together in
`decisions.ifcx` at R3. The first sets the width. The second explains
it. The attributes and shortened identifiers illustrate a possible
schema, with all widths in millimetres.

```json
[
  {
    "path": "K1",
    "attributes": { "example::width": 375 }
  },
  {
    "path": "decision-17",
    "attributes": {
      "example::decision": {
        "target": { "ref": "K1" },
        "attribute": "example::width",
        "reviewed": [
          { "source": "architecture", "value": 350 },
          { "source": "structure", "value": 400 }
        ],
        "accepted": 375,
        "reason": "Agreed after coordinating the frame and facade"
      }
    }
  }
]
```

## What travels with the project?

Use `project.ifcx` as the entry point for the default view. This proposed
`imports` excerpt lists the layers from lowest to highest priority.

```json
{
  "imports": [
    { "uri": "./architecture.ifcx" },
    { "uri": "./structure.ifcx" },
    { "uri": "./decisions.ifcx" }
  ]
}
```

- **Project file.** Select the layers and include or reference the review
  rules. For K1, check disagreements between architecture and structure
  before applying the decision.
- **Decisions layer.** Write 375 mm as an ordinary attribute on K1.
  Identify the reviewed layers by stable document IDs. Moving a file
  should leave its identity intact.
- **Validator.** Retain each value's source before flattening the layers.
  Compare current contributions with the reviewed inputs and check that
  the decision matches the effective value. Flag changed or missing inputs
  for review. Leave the composed value intact.
- **Git and the hosting service.** Git tracks snapshots, branches and
  merges. The service can manage permissions, record approvals and run
  the same validator before allowing a release. A clean merge alone
  cannot establish that the decision is current.

For a small project, version the project file and its local layers together.
For a reproducible release, also pin or package any external inputs,
including schemas. A complete export should open and validate offline
without a `.git` directory. See [what survives a save](opinions-and-history.md#what-survives-a-save)
for the exact contributions and evidence K1 needs at R4.

## Checks to try

1. Open R3 offline. K1 should measure 375 mm and the decision should match
   both source values.
2. Change only the structural width to 450 mm. Expect the same model width
   and a review request. A project may block release while review is pending.
3. Reopen R3. Its review should still match, even after the R4 edit.

## Basis and scope

The IFC5 alpha at `1a63082` illustrates [federation in layer order](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/workflows.ts#L154-L176)
and [replacement of an attribute at a shared path](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/composition/compose.ts#L26-L57).
The example assumes the explicit order above. [Upstream issue #144](https://github.com/buildingSMART/IFC5-development/issues/144)
discusses precedence for nested imports. The project convention, review
rules and decision records are OpenAEC proposals.

[Architecture](README.md) · [Layer composition](layer-composition.md) · [Modelling principles](modelling-principles.md)
