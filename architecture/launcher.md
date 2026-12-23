# Opening an IFCX project with the OpenAEC Launcher

**OpenAEC proposal.** Use `.ifcx` across applications. A user can choose the
OpenAEC Launcher as the default application for that extension. The launcher
helps them pick an installed tool and hands it the original file. Each tool
can also open IFCX directly without the launcher.

## One project, two people

A planner and a structural engineer both double-click `project.ifcx`. The
planner wants the schedule for driving six piles. The engineer wants to
inspect the foundations. Each has saved a different preference on their
own machine.

![The same project.ifcx opens in Planner for the planner and a structural analysis tool for the engineer. Each user has a local launcher preference.](diagrams/launcher.svg)

The planner can use **Open with** to check the estimate in Calc once.
The next double-click still opens Planner. If the engineer adds a drawing,
the project keeps its name and both users keep their preferences.

## How to choose an application

1. **Respect a direct choice.** Opening from inside a tool or using the
   operating system's **Open with** goes straight to the selected tool.
2. **Check compatibility on double-click.** Use locally registered applications
   and the file format and version they support. Available domain information
   can suggest a useful tool. A shared schema import alone says little about
   which disciplines have contributed data.
3. **Use a remembered choice** if it still supports this file. Otherwise
   open the only compatible tool or offer a choice when several qualify.
   Allow users to remember, change or clear their choice. If compatibility
   is uncertain, ask. If no tool supports the file, explain what is missing
   and leave the file untouched.

Keep the preference in the user's local settings, scoped to the project and
[entry point](layer-composition.md#decide-which-documents-belong-together).
For instance, the same person might open `project.ifcx` in Planner and
`analysis.ifcx` in a structural analysis tool. A local file path can serve
as a fallback when a stable identity is unavailable. Never write an
application preference into the project or use a command supplied by a file.

## What the selected tool receives

Pass the original path directly to the chosen application. For a project
with several layers, pass the entry point even if only one layer contains
planning data. This lets Planner find the shared work and the piles.
The application opens the [project session](project-api.md), resolves
imports and chooses a writable source. Choosing an application leaves
the layer order, permissions and file contents unchanged.

This is a desktop integration proposal. It adds no field to the
[IFC5 alpha document at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/schema/ifcx.tsp#L79-L90).
The choice of [storage encoding](storage.md#one-model-several-encodings)
is independent of the user's preferred application.

## Questions for a first implementation

- How should installed tools advertise the formats they can view or edit?
- Should the launcher ship independently or with IFCX Explorer?
- How should a preference follow a moved project while keeping copies separate?
