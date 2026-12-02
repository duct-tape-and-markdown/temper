# Cascade's "Tiers depend only downward" holds through a structure check and two lint rules

Cascade (`.temper/standards/architecture.ts` at origin/main 7da4b1c) holds "Tiers depend only downward" by the string "structure; lint (no-require, literal-dynamic-import) keeps every edge visible to it", and "Domains do no I/O" by "structure (no @types/node in a domain, and the dependency allowlist); lint (no-clock-or-random)". Each named check is a file: `tools/structure/check.ts`, and the Biome grit plugins `tools/lint/no-require.grit`, `tools/lint/literal-dynamic-import.grit`, `tools/lint/no-clock-or-random.grit` (wired in `biome.json`).

Under the `specs/distribution.md` ruling "an invariant may be held through the standards beneath it", "Tiers depend only downward" is held through three standards: no edge reaches a higher tier (the structure check), no `require` (lint), dynamic imports are literal (lint), each a check holder naming its file.

Acceptance, extending `CASCADE_STANDARDS` in `tests/it/vocabulary_consumers.rs`:
- **new:** the invariant emits with the three standards beneath it and three `through` edges on its lock row;
- **new:** deleting `tools/lint/no-require.grit` refuses emit;
- **new:** a standard held by `none` reports on the standard, never on the principle;
- **kept:** the existing Cascade breaks (holder tool gone, dangling fix, invariant in a rule).
