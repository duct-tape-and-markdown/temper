# Harness map carries the method

Shipped: MECHANICS in `sdk/src/reference.ts` replaces "Fix the artifact, or
challenge the contract" with "Change the harness": four numbered steps
(contracted first; satisfy/extend/amend before add, prose first; intent before
structure; a finding as contract feedback, the fix/challenge stance folded in
once), an Anti-patterns list (the four §3 names) and a Guards paragraph
(advisory, new members expected, source wins until emit). Budget test holds.

Re-emitted: `src/bundled_reference/SKILL.md`, the shipped example's SKILL.md
and its lock row hash (`examples/base-harness`, via a temp copy with the SDK
and tsc vendored).

Owed to a human `chore(harness):` commit: this repo's own
`.claude/skills/harness-map/SKILL.md` — `temper emit .temper --dry-run` now
reports it to emit. Outside build's writable paths, so the dogfood shows drift
until re-emitted.

Observation: the "Editing a projection" anti-pattern restates the `temper
emit` bullet in "Run the gate" in brief; left as-is since the spec names it in
the list, but a later trim could drop the clause from the bullet.
