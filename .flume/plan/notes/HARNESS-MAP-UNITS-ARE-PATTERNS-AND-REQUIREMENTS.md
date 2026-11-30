# Harness map: pattern units, SKILL.md budget

Shipped. Pattern provenance lives in one new module, `sdk/src/pattern-origin.ts`, a WeakMap keyed by member identity, the same approach as playbook.ts `guardedAreas`. `playbook()` and `gateHooks()` record into it. `SKILL.md` now indexes patterns and requirements. Kinds became a single pointer to `kinds.md`, and lines past the ceiling move to `index.md`.

Observations for plan:
- Not recorded as patterns: `reference()` (the map itself), and `typecheck()`, because its tool lives on `Harness.typecheck` and a tool can be shared with `gateHooks`. If the spec wants either one indexed, it needs a separate entry.
- If `gateHooks` already placed the PreToolUse guard, `withoutRepeatedGateHooks` drops a playbook's own copy. The map then lists that hook under the gate hooks only. The playbook's Shape section still states its guard mode.
- The token count is an estimate at 3.5 chars per token (platform glossary, retrieved 2026-11-30), held to a 4,000 ceiling to leave margin for frontmatter and code-dense text. The description gets 500 of that, and past it requirements are counted rather than named.
- A pattern topic stem maps `:` to `-` (`apps:web:x` -> `pattern-playbook-apps-web-x`). Requirement topics still carry `:` from `playbook:<id>` area requirements (`requirement-playbook:x.md`). That is pre-existing, and the colon is not a portable file name.
- The bundled reference gains `kinds.md`. This needed a `src/bundle.rs` row and an insta snapshot line.
