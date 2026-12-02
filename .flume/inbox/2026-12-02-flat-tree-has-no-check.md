# The flat-tree invariant is held by nothing, and a test can hold it

`.claude/skills/engineering/flat-tree.md` ("The tree stays flat"): `src/` is a flat module list. Its holder is `none`, so check reports `invariant.deny.held` on every run. Its tell, "a directory under `src/`", is decidable for Rust modules. `src/bundled_reference/` is a data directory (the shipped SKILL.md), not a module, so the rule to test is "no `.rs` file below `src/`'s top level", not "no directory".

Once a test holds it, the dogfood can hold flat-tree through that test, as fix-ships-its-test is held through the judge (0c321442; 5e56945b). That edit is a human `chore(harness)`, outside this entry.

Acceptance:
- **kept:** a test that fails naming the path when a `.rs` file sits below `src/`'s top level. Today's tree already obeys the rule, so this is a pin.
