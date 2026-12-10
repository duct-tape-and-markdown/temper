# REFERENCE-TEXT-MEMORY-SUMMARY: shipped

The admission sentence in SKILL_TEXT (sdk/src/reference.ts) now reads "memory orients and instructs; a rule also summarizes and holds the invariants of its standards ...", matching admission(). The bundled SKILL.md carries the same bytes (pin green). The base-harness example was re-emitted with the SDK and tsc symlinked into its gitignored node_modules, and the skill and lock rows moved.

The dogfood's own .claude/skills/temper/SKILL.md still carries the old sentence. `emit .temper --dry-run` reports `emitted skill temper`. That path is outside build's writable set, so a human `chore(harness):` re-emit lands it.

The sentence says only that a rule summarizes. supportingDoc also admits summary, and the text neither claims nor denies that.
