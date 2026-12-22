# From a physical beam to a finite element model

**Worked example · OpenAEC proposal.** How can an engineer refine a mesh
or change a support without editing the building? Give the physical beam,
the analytical member and the finite elements distinct identities.
[Follow the dependency](modelling-principles.md#which-way-should-a-reference-point)
when linking them.

## One beam, three representations

A beam spans two columns. The engineer represents it by a line between
the column axes and chooses how to model the supports. A solver divides
that line into four elements using the finite element method (FEM).

![The four finite elements refer to member S7. S7 refers to physical beam B12.](diagrams/beam-to-fem.svg)

The arrows show **stored references**. To highlight all elements associated
with a selected beam, follow incoming references twice. The building can
remain unchanged when a second engineer creates another analysis.

## Keep the models independent

Use separate roots and `children` for the three hierarchies. Give each
object its own path. Putting the analytical line on the beam's path would
make it hard to distinguish two interpretations of the same beam.

| Contribution | What it owns in this example |
| --- | --- |
| Building | Beam `B12`, its physical section, placement and solid geometry |
| Analysis | Member `S7`, joints `N1` and `N2`, effective section properties, material assumptions, offsets, releases, supports and loads |
| Solver run | Mesh nodes, element connectivity, mapping to members, solver settings and results for that run |

These contributions can live in one file or in separate [layers](layer-composition.md).
For a standalone analysis, supply all inputs needed to solve it. If the
building layer is absent, keep the reference to `B12` unresolved.
Check separately that the analytical model supplies the required stiffness data.

Two solvers can share the same analysis and generate different meshes.
Keep solver-specific options with each run. Give each mesh a distinct
identity so that element numbers are unique within their own mesh.

## Where the references go

These two excerpts show one member and the first of its four elements.
The paths stand in for stable identifiers. The `example` attributes are
illustrative. Shared definitions belong in [ifcx-schema](https://github.com/OpenAEC-Foundation/ifcx-schema).

```json
[
  {
    "path": "S7",
    "attributes": {
      "example::member": {
        "start": { "ref": "N1" },
        "end": { "ref": "N2" },
        "physicalElements": [{ "ref": "B12" }]
      }
    }
  },
  {
    "path": "E1",
    "attributes": {
      "example::element": {
        "member": { "ref": "S7" },
        "interval": [0.0, 0.25]
      }
    }
  }
]
```

The interval runs from the start of `S7` to a quarter of its length,
measured from `N1` towards `N2`. This lets a viewer locate a result on
the member even when the solver uses its own element numbers.

- A continuous beam can span several analytical members. Each can refer to
  the same beam and identify the portion it represents.
- An equivalent member can represent several physical parts. List each source.
- A fictitious rigid link may have no physical counterpart. Give it a role
  in the analysis and omit the physical reference.

## What happens when the right column moves?

**A reference records a dependency. The update policy determines what changes.**
For this example, use engineering review between the building and the
analysis, then regenerate the mesh from the approved analysis.

1. **Check the source.** The designer moves the column and lengthens `B12`.
   Compare the relevant geometry with the revision the engineer used.
   The same identifier can now describe a different span.
2. **Review the idealisation.** Show the proposed position of `N2` beside
   the current one. Preserve deliberate offsets and releases. Check other
   members sharing `N2` before accepting the change.
3. **Run again.** After acceptance, generate a new mesh. Keep earlier results
   attached to their original analysis revision, mesh and load case. Mark
   them out of date for the revised analysis.
4. **Feed back a design change.** If the engineer proposes a larger section,
   let the proposal refer to `B12`. The building author can accept it in
   the design layer.

For traceability alone, a link to the source revision may be enough. For automatic
updates, also specify a reproducible rule, such as following the column
axis with a signed offset, including units and the reference frame.

## Checks to try

- Refine four elements to eight. The identities of `B12` and `S7` stay
  stable. An old result for `E1` still resolves against the original mesh.
- Open the analysis without the building, save it and load both layers
  again. The link to `B12` should resolve without recreating the beam.
- Load a second analysis of the same beam. Changing a support in one
  analysis should leave the other analysis and the building untouched.

## Basis and scope

The [IFC5 alpha Weka Hills example at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/examples/Geotech/WekaHills_GeologyModel.ifcx#L79-L87)
shows how an interpretation references its sources. IFC 4.3 describes
[analytical members, supports and loads](https://ifc43-docs.standards.buildingsmart.org/IFC/RELEASE/IFC4x3/HTML/lexical/IfcStructuralAnalysisModel.htm).
The mesh mapping and review process above are proposed OpenAEC conventions.

[Architecture](README.md) · [Modelling principles](modelling-principles.md) · [Layer composition](layer-composition.md)
