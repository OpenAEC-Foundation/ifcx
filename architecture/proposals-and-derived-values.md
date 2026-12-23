# Proposals and derived values

**Within each independent contribution, give each fact one authoritative
representation.** Two authors can still propose different values for the
same fact. Keep both proposals in their own layers. A tool can store a
derived value if it can tell when that value needs updating.

## Are both authors answering the same question?

Consider a foundation plan with one vertical pile, P01. All levels in this
example are in metres relative to NAP, the Dutch height datum.

| Question | Where the answer belongs |
| --- | --- |
| At which tip level did the engineer calculate this resistance? | On the calculation or advice record, together with the relevant pile and soil data |
| Which tip level should P01 have in this plan variant? | On the same design object in each proposing layer |
| At which level did the installed pile actually end? | On the survey or installation record, referring to the installed pile |

All three levels can be equal. Changing the design must still leave the
calculation inputs and field observations intact. An engineer who wants
to propose a calculated level for P01 makes that choice explicit.

## Two proposals for one design

The engineer proposes −18.0 m and the pile planner proposes −17.5 m.
Both write `example::designTipLevel` at `paal-01` in the same variant.
Each layer contributes one [opinion](opinions-and-history.md#what-an-opinion-says).
The project lists the engineer's layer first. With just these two layers,
the working view shows **−17.5 m**. The order alone grants no approval.

![Ordered proposals for P01 at −18.0 and −17.5 m NAP. A third layer sets the tip to −17.8 m NAP. With the head at −0.5 m NAP the vertical length is 17.3 m.](diagrams/pile-tip-level.svg)

The team chooses **−17.8 m** and records that override in a third layer.
Exclude that layer from the view and **−17.5 m** becomes visible again.
A project requiring review should [record the proposals the team reviewed](federation-and-version-control.md#what-did-the-team-agree-to).
If the engineer revises the first proposal, flag the decision for review
even while the effective tip stays at −17.8 m.

Save only the edits to the selected layer. Copying the pile head into the
decision layer would also override any future change to the head.

If two people edit **the same source** in parallel, [merge those revisions](federation-and-version-control.md#two-edits-or-two-contributions)
against their common base. Resolve competing edits to that source explicitly.

## When a second representation helps

For this straight, vertical pile the distance from head to tip is
**−0.5 − (−17.8) = 17.3 m**. A quantity schedule can store this length
to avoid recalculating it on every read. Keep the pile reference, the
input levels and the calculation rule identifiable. When the decision
layer is excluded, the length becomes **17.0 m**. Recompute it or mark the
saved length as stale before using it again.

Application settings can complement the shared data. For example, the
pile planner can save a colour scale for displaying lengths. If a legacy
format also needs a copy of the tip level, refresh it from the shared value
on reopen. Saving the colour scale must never turn that copy into a new
proposal.

## What to check

- **One source.** Check the value against its schema, including the unit
  and height datum. A tool that stores a copy must identify its source
  and how to refresh it.
- **Composed view.** Match the object, variant and meaning before comparing
  proposals. Show their sources, apply the project's [review policy](layer-composition.md#decide-when-to-review)
  and check derived values against their effective inputs.

The [synthetic project](../examples/README.md#pile-tip-level) uses a separate
attribute for the design tip so one author can change it without replacing
the rest of the pile data. Two fields called `tipLevel` inside differently
named attributes coexist. The [IFC5 alpha at 1a63082](https://github.com/buildingSMART/IFC5-development/blob/1a63082ada967c683cfacee2005f8f749c8e1b79/src/ifcx-core/composition/compose.ts#L26-L57)
replaces a whole named attribute at a path. The modelling and review rules
here are OpenAEC guidance. The `example` names are local to this exercise.

[Architecture](README.md) · [Modelling principles](modelling-principles.md) · [Expected results](../conformance/README.md#pile-tip-level)
