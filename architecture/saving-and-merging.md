# Saving a file you only partly understand

**OpenAEC proposal, implemented in [ifcx-save](../crates/ifcx-save/src/lib.rs).**
Applications save their projects as IFCX and share those files. Each application
knows only part of what is in them. Saving must keep the rest, and must keep
what a colleague saved while the file was open.

## Compare three things

A planner opens `house.ifcx`, changes the duration of one task and saves.

| Name | What it is |
| --- | --- |
| `opened` | The text of the file as it was opened |
| `base` | What the application would write right after opening |
| `ours` | What the application writes now |

Only a difference between `base` and `ours` is a change by the user.
`save(opened, base, ours)` puts just those changes into the file. Everything else
keeps its own text: unknown attributes and fields, the order of keys and
every digit of a number. Without a change the file stays the same to the byte.

- **Pass the file as text.** Parsing `1.50` or a 20-digit number and
  writing it again already loses digits.
- **Make `base` with the application itself.** A field that the application
  drops while reading then looks the same on both sides, and stays in the file.
- **A default stays out of the file.** The drawing layer gives K1 only a label,
  and the application fills in a width of 400 mm. That width is in both `base` and
  `ours`, but not in the file. Changing the label does not write it: it could
  hide the width from the structural layer. A width of 400 mm that is in the file
  stays. Once the user changes a value inside an attribute that the file lacks,
  the whole attribute is written. A default import is written once the user
  changes something in it or moves it past another import. Must a default be in the file, for example
  when moving an old file to a new layout? Leave it out of `base`.
- **Give list elements an `id`.** Without one, elements that did not change
  are matched first. An element that changed belongs to the one in the same
  place between them. If a user removes one element and changes the next, that
  cannot be seen. When the file holds data there that the application does
  not show, `save` fails and names the list.
- **Offer to save under another name** when it fails. `save_copy` always
  works. It writes such a list as the application has it, and the opened file
  still holds the rest.

## When someone else saved in the meantime

Read the file again right before writing. When its text differs from `opened`,
use `save_onto(current, opened, base, ours, separate)`. This is the three-way merge of
[two edits to one layer](federation-and-version-control.md#two-edits-or-two-contributions).

| Situation | Result |
| --- | --- |
| Both changed something else | Both changes are in the file |
| Both changed the same attribute, each another field | Nothing is written, unless the application names it in `separate` |
| Both made the same change, or wrote `1.5` as `1.50` | No clash |
| Both changed the same value in a different way | Nothing is written. The error names the place, such as `K1/example::width` |
| One removed a node that the other changed, or now refers to in `children` or `inherits` | Nothing is written |
| Both added an import, and nothing says which goes first | Nothing is written. A later import goes over an earlier one |
| Both added a node with the same path | Their attributes are put together. The same attribute with another value is a clash |
| Both changed the same list | Nothing is written. Put things that people edit separately in their own nodes |

**An attribute is one place.** Someone changes 1 m to 2 m, someone else to 1 mm.
Field by field that would become 2 mm. Only the application that defines an
attribute knows whether its fields say something each by themselves, such as
the title and the notes of a report. It names those attributes in `separate`.

**Imports need one order.** The file imports `design`. One person adds `structure`
after it, the other `decisions`. Both orders are possible and give another model,
so this is a clash on `imports`. When one adds an import before `design` and the
other after it, the order is certain.

`header.author` and `header.timestamp` follow whoever saves last.

After a merge the application still does not know the other's changes. Keep
the result of `save(opened, base, ours)` as the next `opened`, with `ours` as
the next `base`. With the merged text as `opened`, a later save would write
over those changes. Save one at a time, or the application takes its own
earlier save for someone else's.

New nodes need a path that is unique across writers, such as a UUID. Two
people who both add `task-8` get a clash, or one task with the attributes of both.

## Outside this scope

- References inside an attribute, such as `openaec::work::reference`, are not checked.
  Removing `werk-heien` while someone else adds a task that refers to it gives
  no clash. Another layer may hold the target, so that check belongs to the project.
- Layers stay separate files. This page is about edits to the same file.
- A clean merge says nothing about [whether a decision still holds](federation-and-version-control.md#what-did-the-team-agree-to).
- When the other person only reorders nodes, the old order comes back.

## Check another implementation

[save-and-merge.json](../conformance/save-and-merge.json) holds the cases as data.
Tools in TypeScript can use the same Rust code as a small
[WebAssembly module](../crates/ifcx-save-wasm/) instead.

[Architecture](README.md) · [Federation and version control](federation-and-version-control.md) · [Incremental saves](incremental-saves.md)
