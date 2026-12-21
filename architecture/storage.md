# Storage

**Keep logical paths stable when records move.** A path identifies what
a reference points to. An index helps a reader find the data for that path.

## Rebuilding an index

A reader can store a local index to find a [window and its label](layer-composition.md).
Repacking the records may change the window's row number. A dimension
that refers to the window by its path should still find the same object.

| In this example | Before repacking | After repacking |
| --- | --- | --- |
| Window path | `window17` | `window17` |
| Local row number | 42 | 8 |
| Drawing label | `W-01` | `W-01` |

These row numbers illustrate a local storage choice. A reader can
discard and rebuild its cache. An index required by an exchange format
travels with the data.

## Checks to try

- Read the labels without decoding geometry. Compare paths and labels
  with a full read, including a label contributed by a second layer.
  Measure the bytes read and peak memory.
- Reorder the stored records and rebuild the local index. The same paths
  should resolve to the same windows and labels. Editing a label should
  invalidate any cached view that uses it.

Record the exact upstream revision used in each experiment.

**Open question.** How can compact tables preserve paths when records move?
The [post-alpha storage proposal](https://github.com/buildingSMART/IFC5-development/pull/105)
includes an [index design at e54b563](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp).

[Architecture](README.md) · [Layer composition](layer-composition.md)
