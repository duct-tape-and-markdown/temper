# Nested address collision refuses by name at compose

Shipped `refuseCoincidentNested` in `sdk/src/emit.ts`, run right after
`refuseBrokenSource` and before any address-keyed table is built.

Observed: `sdk/test/vocabulary.test.ts` "a standard named by value but
composed twice refuses at emit as ambiguous" composed the same standard twice
under one host, so its input was a same-address collision that now refuses
first. It was rewritten to compose the second copy under a second host, so it
still exercises by-value ambiguity across two addresses (its title is
unchanged). The playbook standard-key collision entry
(PLAYBOOK-STANDARD-KEY-COLLISION-NAMES-TOPICS) should expect this floor to
fire for a same-host collision unless its own check runs earlier.

File-child collisions (two `supporting-doc` children with one name under one
host) still reach the bare `duplicate identity key` throw in `memberTable`
(refusals.test.ts pins that wording). The spec's "refuse at compose, naming
the address and its host" covers them too; that refusal is not in this entry's
scope and is left for plan to file.
