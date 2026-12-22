# Incremental saves and compaction

**OpenAEC proposal.** Start each editable layer with a compact snapshot.
Save small changes separately and leave the base intact. When the cost
of reading the changes grows, write a fresh snapshot with a new index.
The application opens both representations as the same layer. Keep the
[project's import order](layer-composition.md#from-a-project-file-to-a-view)
independent of how often each layer is saved.

## What happens when K2 disappears?

A structural layer contains four columns. In this example the author has
removed K2 and checked its references. We follow just the widths, in
millimetres. The short names stand for stable object paths.

**On save**, record the removal in a change file. K2 disappears from the
current layer. The base still holds its 350 mm value. K3 still reads
400 mm from row 2.

**On compaction**, copy the remaining values into a new table. For each
value, put the row number returned by the new table into the new index.

![After removing K2, its 350 mm row remains in the base. Compaction moves K3 from row 2 to row 1 and K4 from row 3 to row 2. K3 still measures 400 mm.](diagrams/column-compaction.svg)

K3 now points to row 1. Keeping its old row number would silently give
K3 the width of K4, **450 mm**. A bounds check would pass. Verify the
value at each path after reopening the snapshot.

### What counts as removal?

Removing a child connection can leave the target in use elsewhere.
A `DELETE` opinion on a width suppresses that attribute and needs no
component row. Keep the opinion itself so an earlier width stays hidden.
[Withdrawing an override](opinions-and-history.md#compacting-a-sequence-of-edits)
lets the lower layer show through.

The example assumes that no retained contribution needs K2's width.
Only then can compaction drop that row. **Open question.** How should
a change file express removal of a whole object and report surviving
references to it? The [draft opinion model](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp#L16-L41)
defines opinions on named entries. It leaves this object-level operation
open.

## How can three files all use row zero?

Take the compacted table above as the new base. The engineer widens K3
to 425 mm, saves, then widens K4 to 475 mm and saves again. Each change
file carries its own small index and just the component values it supplies.
With binary storage each file can have its own CBOR tables.
The diagram follows the first row of each input into the next snapshot.

![The base stores K1 at row 0. The first change stores K3 at its own row 0 and the second stores K4 at its own row 0. The next snapshot holds K1 at 300, K3 at 425 and K4 at 475 mm.](diagrams/local-component-rows.svg)

- **Check the sequence** before applying it. Each change identifies the
  layer and its exact predecessor. Stop on a gap or a different base.
  [Merge parallel edits](federation-and-version-control.md#two-edits-or-two-contributions)
  against their common base. Reconstruct each layer before composing
  the project. Git can version the project independently.
- **Find the edit** by layer, object path, field group and entry name.
  The first change targets `K3` → `attributes` → `example::width`.
  Unmentioned entries keep their previous state.
- **Read the value** from the file that supplied the opinion. Resolve
  [component type and row](storage.md#how-the-post-alpha-index-works)
  within that file. Keep this source with the reference until the writer
  copies the value.

## Writing a binary snapshot

A change file records edits. The differences between row numbers in a
binary index only compress addresses. In the first example, within one
restart group, the original sequence `0, +1, +1, +1` becomes `0, +1, +1`.
The last difference is still `+1` even though K4 moved to row 2.

1. Reconstruct the authored layer, including provenance, explicit overrides,
   deletions and unknown components. Preserve UUIDs, child keys and order.
2. Build the new component tables and index together. Recompute any local
   node numbers, references inside values, row differences and offsets.
   Encode the new CBOR array lengths and regenerate affected compression
   frames.
3. Reopen the result and compare it with the base plus changes by path
   and named entry. Check the original layer as well as the composed view.
4. Publish the new index and tables together in one atomic switch, only
   if the layer still matches the inputs. On failure keep the old snapshot
   and changes available. Leave any [history archive](opinions-and-history.md#how-much-history-travels-with-a-project)
   intact.

Start with whole snapshots. If measurements justify it, try
[independently compressed blocks](storage.md#make-blocks-independently-readable).
A reference could then use `type → block ID → local row`. Keep other
block IDs stable and update every reference affected by a repack.
Measure bytes rewritten, reopen time and directory size before choosing
a block size or when to compact.

## Basis and scope

The IFC5 post-alpha proposal at `e54b563` includes a
[previous version and a change blob](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-api.tsp#L65-L90).
The [example server](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/sdk/server/cs/Application/LayerService.cs#L84-L136)
checks the previous version when supplied and writes an updated snapshot.
The [IFCCAD experiment at a5fa2ab7](https://github.com/OpenAEC-Foundation/ifccad/blob/a5fa2ab71b295cbdb818756b3fccf962325fd2f3/src/ifccad/experimental/compact.rs#L146-L224)
writes a binary index and CBOR tables. Its [reader](https://github.com/OpenAEC-Foundation/ifccad/blob/a5fa2ab71b295cbdb818756b3fccf962325fd2f3/src/ifccad/experimental/compact.rs#L379-L391)
requires dense rows. The change files described here are an OpenAEC
proposal. They could travel together with the base in one package.
Their encoding and packaging remain open.

[Architecture](README.md) · [Compact storage](storage.md) · [Opinions and history](opinions-and-history.md)
