# The reference skill's default description is invoke-first

Shipped: `reference()`'s default TRIGGER (sdk/src/reference.ts) now opens
"Invoke this skill first, before you …" and keeps the same moments (emit /
check / explain, reading a finding, fix-or-challenge, adding to or
restructuring the harness). src/bundled_reference/SKILL.md re-rendered; the
byte-equality test is green.

Owed, outside build's paths: the dogfood's .claude/skills/temper/SKILL.md
still carries the third-person description until a human chore(harness)
re-emit (and a cut, since the dogfood runs the released engine/SDK).

Observed: every Bash call this tick tripped the PostToolUse guard with
`root.fresh` — declared input `src/drift.rs` (rule:engineering) no longer
matches the dogfood lock's fingerprint. Pre-existing on this base, not
caused here; the dogfood lock wants a re-emit.
