# HAND-SPELLINGS-FOLD-INTO-THEIR-SOURCE

Shipped all three folds. Net -8 lines across the fold: sdk/src -12, src +4 (three
private event consts replace six literal spellings; line count rose by the decls).

- `CLAUDE_ROOT` moved to the head of `sdk/src/builtins.ts`: memory's locus reads it at
  module evaluation, and its old position (after memory) would be a TDZ throw.
- Residue seen, not taken: `command` and `agent` loci (builtins.ts ~:255, ~:374) spell
  `.claude/commands` / `.claude/agents` by hand beside `CLAUDE_ROOT`; the memory
  exclusion list could derive from those loader kinds' roots instead of naming folders.
  `tap.rs` `documented_name` spells the same three event strings for the TapEvent name
  (a different concept that happens to coincide; left alone).
