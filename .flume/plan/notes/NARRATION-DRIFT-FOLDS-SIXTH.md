# NARRATION-DRIFT-FOLDS-SIXTH shipped, with two sites beyond the entry

Every named site is folded. Two things the entry's files[] did not predict:

- `tests/it/emit.rs:2568` carried a `pre-0024` citation. The acceptance says no
  comment cites a deleted decision number, so it was cut too. After this commit
  `rg 'pre-0[0-9]{3}|decision-0[0-9]{3}' src tests sdk/src` returns nothing.
- `src/bundled_reference/SKILL.md` is not the only projection of
  `sdk/src/reference.ts`. `examples/base-harness/.claude/skills/temper/SKILL.md`
  and its lock also move, and `emit::emit_program_runs_the_shipped_example_harness`
  fails until they are re-emitted. A future entry that edits reference.ts
  should list both projections.

`cargo doc --document-private-items` prints existing private-intra-doc-link
warnings (KIND_COLLISION_RULE, CLAUSE_COLLISION_RULE, LOCAL_LOCUS_RULE). They do
not fail the gate. Recorded as debt.
