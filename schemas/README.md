# Shared schemas

This directory is reserved for versioned OpenAEC domain definitions.
The first topics for discussion include geometry, CAD, structural analysis,
geotechnics, planning and cost. No names or data structures are fixed yet.

When proposing a shared concept, describe its meaning, author, upstream basis,
units, reference targets and the difference between an omitted value and an
explicit value. Identify any existing definition that could be reused. Include
a small [example](../examples/) and its [expected result](../conformance/).

Distinguish the constraints on one value from checks that require a composed
model. A consumer may contribute an attribute before another layer supplies
the referenced object.

The [Rust document model](../crates/ifcx-core/src/document.rs) handles the
IFCX envelope. Application preferences and implementation details belong
with the application that owns them.
