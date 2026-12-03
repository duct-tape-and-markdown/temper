# EXPLAIN-OVERVIEW-SKIPS-EDGE-DERIVATION

Shipped as written. `assembly_edges` and `requirement_kinds` now derive after the
overview's early return in `explain_target`; the targeted strands consume them
unchanged. The test is red on the base: it refuses with "lock `assembly` declaration row
is missing the required `to` column". With the fix it is green.

Observed, not acted on: at every tool call this session, the PostToolUse guard
reported `root.fresh` for `src/drift.rs` (shared-concept supporting doc) and
`tests/it/check_cost.rs` (cost-scale supporting doc). Both are declared inputs whose
fingerprints moved since the dogfood's last emit. These findings came before this tick.
`.temper/` is outside build's writable paths, so the next interactive session should
re-verify those two docs' claims and re-emit.
