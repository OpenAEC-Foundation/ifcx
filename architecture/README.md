# Architecture

Start from the [IFCX Core project](https://info.buildingsmart.org/standards/calls-for-participation/ifcx-core-modularisation-call-for-project-sponsorship/)
and the [alpha schema at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp).
The [post-alpha proposal](https://github.com/buildingSMART/IFC5-development/pull/105)
is under development.

## One window, two contributions

The [alpha example](../examples/README.md) keeps the window name and the drawing
label in separate documents. Both contributions use the same object path.

```text
base.ifcx         example::name = "Window"        ─┐
                                                   ├─ one window with both attributes
annotation.ifcx   example::drawingLabel = "W-01"  ─┘
```

The [expected result](../conformance/shared-path.json) covers the composed view.
The source documents retain their own identities. A Git revision can record
either file or both. Commit order does not determine layer order.

## Design proposals to test

These are OpenAEC proposals. The alpha example above covers only the first
composition step. Each proposal needs a check before adoption.

| Idea | How to test it |
| --- | --- |
| Edit one contribution independently | Change the drawing label to `W-02` and save only the annotation. Confirm that the base file is byte-for-byte unchanged and that opening the base alone shows no label. |
| Preserve data from other disciplines | Add a cost attribute unknown to the drawing tool. Edit the label, reopen the model in the cost tool and compare the original cost value. The [reader tests](../crates/ifcx-core/tests/roundtrip.rs) cover preservation on a single read and write. |
| Read only what a query needs | Request window labels without decoding mesh data. Compare the returned paths and labels with a full read, including a label contributed by a second layer. Measure bytes read and peak memory. |
| Keep local indexes disposable | Reorder the stored records without changing their paths. Rebuild the local index and verify that the same windows and labels are found. Changing the annotation must invalidate any cached view that uses it. |

For the last two experiments, distinguish the index specified by a candidate
exchange format from a local acceleration cache. Record the exact upstream
revision for the experiment. A local cache can be discarded at any time.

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
