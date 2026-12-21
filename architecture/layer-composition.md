# Layer composition

**Combine the selected layers in a specified order.** Contributions can
describe the same object independently by addressing the same path.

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

## Reopening an earlier drawing

A drafter changes a window label from `W-01` to `W-02`.
The model still contains one window at the same path.

| Layers in the view | Earlier revision | Later revision |
| --- | --- | --- |
| Design alone | Window without a label | Window without a label |
| Design and drawing | Window labelled `W-01` | Window labelled `W-02` |

Read across a row to compare revisions. Read down a column to compare
views of one revision.

A Git revision can preserve the selected layer versions, their order and
the schema versions. Commit order does not determine layer order.

## Checks to try

- Change the label to `W-02` and save only the drawing layer. The design
  file should remain byte-for-byte unchanged. Opening it alone should show
  no drawing label.
- Add a cost attribute the drawing tool cannot interpret. Edit the label
  and reopen the model in a cost tool. The original cost value should still
  be present. The [reader tests](../crates/ifcx-core/tests/roundtrip.rs)
  cover preservation on a single read and write.

**Open question.** If two authors set the same field, when should the
application report a conflict? See the [IFCCAD discussion](https://github.com/buildingSMART/IFC5-development/discussions/156).

The IFC5 alpha at `1a63082` illustrates
[path composition](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/composition/compose.ts#L122-L180)
and [an attribute on one occurrence](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Hello%20Wall/hello-wall-add-specific-fire-rating.ifcx#L20-L35).

[Architecture](README.md) · [Modelling principles](modelling-principles.md) · [Storage](storage.md)
