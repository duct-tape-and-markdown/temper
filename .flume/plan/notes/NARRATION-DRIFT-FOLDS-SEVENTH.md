# NARRATION-DRIFT-FOLDS-SEVENTH shipped; two loose ends

All eleven named files folded; comment lines net -9. Counts were cut rather
than corrected (prose constructors, harness() fields, edge-target facts,
builtins' facts), so they cannot drift again.

- Dogfood lock stale: `src/drift.rs` is a declared input of
  `skill:engineering/supporting-doc/shared-concept`, so the run_typecheck doc
  edit moves its fingerprint and the guard reports `root.fresh` until an
  interactive session re-emits `.temper` (outside build's writable paths).
  The edit changed no claim that doc rests on.
- Possible gap, sdk/src/kind.ts refuseSegmentedKey: the cut paragraph said a
  `collections` entry key was legal because it lands in a "leaf tail" spanning
  the remainder after the third slash. The grammar (member-address.ts
  `segment`) now cuts at every `/`, and the leaf is the final segment alone,
  so an entry key carrying `/` would spell extra segments and could read as a
  member address. Nothing refuses it at compose that I found. The comment now
  only says the entry key is not refused here; whether it should be is a
  model question for plan.
