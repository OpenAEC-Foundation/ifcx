# Compact storage

**Keep logical paths stable when records move.** A compact file should let
a reader find a window label without decoding its geometry. A dimension
that refers to the window must still work after someone repacks the file.

## One window, three addresses

The [drawing layer](layer-composition.md#one-window-two-contributions)
gives the window a label, `W-01`. Reordering the label table moves that
value from row 42 to row 8. The window keeps the same path, shortened
here to `window17`.

![Window 17 keeps its path and label W-01. The index redirects the label from row 42 to row 8 as the table is repacked.](diagrams/component-address.svg)

| Address | What it identifies | Lifetime |
| --- | --- | --- |
| Object path | The window or a specific occurrence | Across saves, layers and repacking |
| Component type and row | The label value in one table | One snapshot or change file |
| Block and byte offset | Where the encoded data lives | One physical layout |

When moving rows, update every affected reference and publish the index
and tables together. Keep the index required to interpret the package.
A reader can discard and rebuild an extra lookup cache.

For [incremental saves](incremental-saves.md), leave the base tables in
place. Each change file has its own row numbers. See [what happens when
K2 disappears](incremental-saves.md#what-happens-when-k2-disappears)
for an example of rebuilding the index during compaction.

## One model, several encodings

**OpenAEC design direction.** Keep the [authored contributions](opinions-and-history.md)
available to the core. Let readers and writers translate between those
contributions and the physical layout. Applications can request the
composed view or inspect the sources behind a value.

| Encoding | Intended use | Status |
| --- | --- | --- |
| Alpha JSON | Readable examples and existing integrations | [IFC5 alpha at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp#L79-L90) |
| ZIP with a JSON index and component tables | Exchange structured data across tools | [Post-alpha proposal #105](https://github.com/buildingSMART/IFC5-development/pull/105) |
| Binary index and CBOR tables, optionally compressed with Zstandard | Compact working snapshots | [IFCCAD experiment at a5fa2ab7](https://github.com/OpenAEC-Foundation/ifccad/blob/a5fa2ab71b295cbdb818756b3fccf962325fd2f3/docs/experiments/uuid-drawing-context.md#compact-rust-snapshots) |
| JSON directory with JSON or binary indexes per layer | Edit an estimate while leaving CAD compressed | [OpenAEC proposal for Beatrix](#hybrid-storage-for-beatrix) |

For exchange, follow the upstream format supported by both tools.
Keep the experimental `IFCSLOT` layout behind a separate adapter.
Its index and tables depend on IFCCAD's own format revision.

Before conversion, check that the destination can express the source
opinions, unknown components and provenance. Report any loss and require
an explicit export choice before flattening an editable project.

## How the post-alpha index works

At `e54b563`, the [draft index](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp#L16-L87)
groups nodes into sections with their own author, timestamp, application
and dataset information. The index also lists imports and component tables.
A named attribute with a `VALUE` opinion points to a table by `typeID`
and a zero-based row by `componentIndex`.

For example, the following attribute entry could point to the label
after repacking. The names are illustrative. A `DELETE` or `PASS_THROUGH`
entry needs no row to supply a new label.

```json
{
  "name": "drawingLabel",
  "opinion": "VALUE",
  "value": { "typeID": "example:label", "componentIndex": 8 }
}
```

The [TypeScript prototype](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/sdk/ts/IfxcFile.ts#L11-L59)
reads a ZIP containing `index.json` and per-type NDJSON files, with
one JSON value per line. The draft also lists Parquet as a table format.
The prototype reads the archive entries into memory. Separating tables
makes selective reading possible, but the reader still has to implement it.

See [layers, revisions and sections](layers-and-sections.md#inside-a-combined-file)
for what an editable package must preserve when several sources share tables.

## What to try from IFCCAD

### Preserve UUIDs and compress repeated prefixes

For new identities, the [experimental UUIDv8 generator](https://github.com/OpenAEC-Foundation/ifccad/blob/a5fa2ab71b295cbdb818756b3fccf962325fd2f3/docs/experiments/uuid-drawing-context.md#L28-L36)
uses a 96-bit prefix with 90 random bits and six version and variant bits,
followed by a 32-bit counter. Start a fresh prefix for a new allocation
session or when the counter is exhausted.

```text
Full UUID                               Prefix slot    Counter
72586f67-240b-8aed-b273-000000000001         0            1
72586f67-240b-8aed-b273-000000000002         0            2
72586f67-240b-8aed-b273-000000000003         0            3
```

Store the common 12 bytes once and encode differences between successive
counters for each prefix. Two writers can both use local slot 0. Expand
their identifiers before comparing or merging contributions.

Keep existing UUIDs, including those from other generators. Preserve the
difference between a [child key and its target](modelling-principles.md#replacing-a-door-closer).
Use full identifiers at exchange boundaries. The [prefix codec](https://github.com/OpenAEC-Foundation/ifccad/blob/a5fa2ab71b295cbdb818756b3fccf962325fd2f3/src/ifccad/experimental/compact/ids.rs)
is reversible. The issuance scheme remains a candidate for new OpenAEC
identities. [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562.html#name-uuid-version-8)
leaves UUIDv8 uniqueness to the implementation.

### Make blocks independently readable

The [IFCCAD Rust snapshot](https://github.com/OpenAEC-Foundation/ifccad/blob/a5fa2ab71b295cbdb818756b3fccf962325fd2f3/docs/experiments/uuid-drawing-context.md#L223-L269)
encodes row references as differences per component type. Rows 40, 41
and 43 can be stored as `40, +1, +2`. Every 128 nodes the first row
of each type is absolute again. This bounds the lookback for row numbers
once the index has been decompressed.

The current experiment still uses a single index frame and materialises
the whole snapshot. It also omits the original layer history. The
following layout is a **proposed next experiment**.

![A lookup maps a window UUID to index block 2. That block points to row 8 in a label table. Only the relevant blocks are decoded. Geometry stays compressed.](diagrams/partial-read.svg)

1. Look up the window UUID in a small directory. In this example its
   local node number is 310.
2. Seek directly to the index block for nodes 256–383. Give each block
   its own compression frame. Reset all dependent streams there, including
   UUID counters, and make any shared dictionaries available independently.
3. Follow the label reference to row 8. Decode only the relevant range of
   the label table. Large tables need independent blocks too.

A block boundary has no effect on authorship or composition order. Choose
block sizes by measuring actual access patterns. The 128-node interval
is a starting point. See the [upstream storage experiments](https://github.com/buildingSMART/IFC5-development/issues/155#issuecomment-6488900937)
for the trade-off between smaller updates and larger directories.

## OpenAEC sections 0.1 experiment

The [read-only adapter](../crates/ifcx-storage/src/lib.rs) supports one
OpenAEC profile of the [draft index at e54b563](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp).
The layer mapping, table naming and reconstruction rules below are local
choices. The [alpha JSON reader](../crates/ifcx-core/src/parser.rs) stays
independent. An application can detect ZIP bytes under the same `.ifcx`
extension. Applications that only parse JSON still need a JSON source.

The archive root contains [index.json](../examples/sections/index.json)
and [openaec-layers.json](../examples/sections/openaec-layers.json).
The latter names the entry point, embedded schema sources and ordered
`layerStack` from lowest to highest priority. Its `experiment` is
`OpenAEC sections 0.1` or the original `Beatrix sections 0.1`.
Each layer lists its section indices in contribution order. Each section
belongs to exactly one layer and shares its ID. Neither timestamps nor
physical order determine priority. The section header is retained alongside
the start and count in the reconstructed layer. These offsets are local to
one snapshot. They are unsuitable as persistent object references.

An attribute address resolves to row `componentIndex` in the declared
`<typeID>.ndjson` file. Relationship values are paths. A deletion becomes
an explicit null and a pass-through contributes no value. Reconstruct the
header and imports from the layer record, including omitted versus empty
fields. This profile requires a separate schema source for definitions
and an empty inline schema map. Check SHA-256 against the serialized source
using its key order and JSON style (`compact` or `indent2`). Checksums
detect inconsistencies within the package and do not authenticate its sender.

The adapter reads all sources in memory, without extracting files or
following imports. Its limits include 32 MiB input, 128 MiB of ZIP members,
96 MiB of reconstructed sources and 100,000 contributions. Unsupported
packages fail before composition. Selective reads, writing archives and
editing sections independently are outside this experiment.

## Hybrid storage for Beatrix

**OpenAEC research proposal · [IFCX #16](https://github.com/OpenAEC-Foundation/ifcx/issues/16).**
Can Calc change one price in `Beatrix.ifcx` without decoding the drawing
index or geometry? Use standalone IFCX JSON as the reference. Compare
three layouts for the same contributions. The first uses a JSON index
and component tables, the second a binary index and CBOR tables, and
the third lets each layer choose its encoding within one package.

The [post-alpha index at `e54b563`](https://github.com/buildingSMART/IFC5-development/blob/e54b563f1801f4a46ce374efdd40adad1e73a09a/schema/ifcx-index-file.tsp#L43-L87)
lists sections and tables for the file. The proposed hybrid layout adds
a small JSON directory. It records the entry point, layer order, stable
layer IDs, selected revisions, ordered sections, imports and dependencies.
For each layer it gives the location and format version of its index.
Keep node lists out of the directory. Each layer has one authoritative
index, even when several layers contribute to the same object path.

### One drawing and a separate projection

Use the [Beatrix generator at `9bb144e`](https://github.com/OpenAEC-Foundation/ifcx-explorer/blob/9bb144e85f0110658b6280a952ef65ffe50cdaac/viewer/scripts/beatrix_sections.py)
and the [read test in IFCCAD #51](https://github.com/OpenAEC-Foundation/ifccad/issues/51)
as the reference. The test reconstructed nine layers from ten sections.
The following encodings are proposed for the experiment.

| Contribution | Proposed storage | What a reader can do |
| --- | --- | --- |
| Estimate, quantities, work and planning | JSON index per layer with NDJSON tables | Read the estimate and its dependencies while leaving CAD closed. |
| Ground-floor drawing (`urn:beatrix:ground:cad`) | One binary index and CBOR tables for S2 and S3, with independently compressed Zstandard blocks | Open geometry and annotations as one drawing while retaining both sections and their origins. |
| Projection links (S4) | Separate JSON index and NDJSON tables | List the model paths recorded for a line without decoding its geometry. Resolving the targets requires the relevant sources. |
| Building model | Start with the JSON layout, then try binary storage in a separate run | Isolate the effect of changing the drawing encoding first. |

Select layers by ID. S2, S3 and S4 are labels in this fixture. Keep
cross-layer references as stable object paths, including UUIDs. Confine
row numbers and offsets to the local snapshot. Preserve each source's
[imports and schema version](https://github.com/OpenAEC-Foundation/ifcx-schema/blob/main/parts/README.md#definities-in-een-bestand)
when [packing or extracting it](layers-and-sections.md#what-an-editable-handover-must-preserve).
A reader missing a required decoder must report an incomplete view.
A writer may copy an untouched layer verbatim if it can preserve its
dependencies. Otherwise it must refuse the save.

### Change one price in Calc

1. Open the [example budget](https://github.com/OpenAEC-Foundation/ifcx-explorer/blob/9bb144e85f0110658b6280a952ef65ffe50cdaac/viewer/scripts/beatrix_work.py)
   with the CAD index and tables unavailable to the decoder. Check all
   2,703 items and the initial total of EUR 397,443.12 against a full read.
2. Change one unit price. Keep the rate and line total consistent in
   `openaec::cost::estimateItem` and `openaec::calc::price`. Save, reopen
   and check that the budget changed by exactly the difference between
   the two line totals. Compare the stored CAD index and table bytes
   before and after the edit. They should be identical.
3. Reopen the drawing with S4. Check the original 4,571 entities, drawing
   order, 12 dimension anchors and all 5,053 references to 426 model
   paths. Preserve every target of the 478 lines with multiple sources.

For each layout measure file size, peak memory, time to first estimate
and save time. Trace bytes read, decompressed, copied and rewritten
separately. Rebuilding a ZIP can copy the entire drawing even when
the decoder never opens it. Compare a full rewrite with an
[incremental save](incremental-saves.md).

The [sections reader](#openaec-sections-01-experiment) loads the whole
package. [IFCX #17](https://github.com/OpenAEC-Foundation/ifcx/issues/17)
covers selective reads. The [IFCCAD snapshot at `c424adf0`](https://github.com/OpenAEC-Foundation/ifccad/blob/c424adf039e9e9c1c9de0f870ae89080433da5a1/docs/experiments/uuid-drawing-context.md#compact-rust-snapshots)
also loads in full and rejects additional IFCX content. Hybrid writeback
remains untested. Keep the experiment in `ifcx-storage` and CAD validation
in IFCCAD. Leave exchange formats and save defaults unchanged.

## Checks to try

- Compare a selective label read with a full read when the preceding
  index block is unavailable. Measure bytes read, peak memory and latency.
- Repack the tables, then edit the label. Check the original dimension,
  the rebuilt lookup and the invalidation of the cached view.
- Round-trip mixed UUIDs, independent child keys, inherited overrides and
  [all opinion states](opinions-and-history.md#what-an-opinion-says).
  Compare the authored data as well as the composed result.
- Reject invalid offsets and out-of-range rows. Compare bytes rewritten
  for a single edit and a full revision, including directory overhead.
  Record source revisions and settings with every measurement.

[Architecture](README.md) · [Opinions and history](opinions-and-history.md) · [Layer composition](layer-composition.md)
