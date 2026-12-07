# A layout document's new members go unchecked until emit, with no drift finding (adopter session)

Observed on temper 0.0.36 in a downstream harness. A concept document read
through a layout gained two invariants in a commit that did not re-emit.
`temper check .` exited 0 and its coverage line counted `spec-invariant (4
embedded)`, the lock's count; the file held 6. `temper emit` then added both
as `declaration.nested_member` rows. So check judged the lock's members, the
two new ones were never held to the kind's contract, and no drift finding
named the document as an authored source that moved.

Why it matters: a layout document is the authored home (the reader is its
only face), so the members an author writes there are exactly the ones a
gate is for. A required clause on the kind (here, a degree bound on an edge
field) passes over a member nobody emitted. That is a green over an
unexamined set.

Reproduce: add a member heading to a layout-read document, skip emit, run
check; compare the coverage count with the document.

A second observation from the same harness: an edge field declared with
`enclosingSatisfies: true` gave layout-read members no edge from the host's
`satisfies` list (a degree `min: 1` on the field still failed); only an
explicit field section did. Either the flag does not reach layout members
or its meaning differs from its name. And a layout edge field to
`requirement`, even one named `satisfies`, never counts as a satisfies link:
with the host's list removed, `requirement.count` reported each requirement
unfilled. So an adopter must state coverage twice, on the host and on each
member, and no clause holds that the two agree.
