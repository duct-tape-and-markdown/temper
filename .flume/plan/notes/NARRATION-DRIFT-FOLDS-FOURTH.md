# NARRATION-DRIFT-FOLDS-FOURTH shipped

All five named claims folded; `rg "harness map" src sdk/src tests` is empty.

Beyond the named lines, `PatternOrigin.id` and `.axes` docs in
sdk/src/pattern-origin.ts still spoke of the map's "topic" (topic stem
after `pattern-`, axes "as its topic states them"). Same retired surface,
same file, so folded here: `id` now names what `temper explain
pattern:<id>` addresses, `axes` names the pattern row's `area`.

Observed, not taken: `cargo doc` warns of an unclosed HTML tag `id` and
two redundant explicit link targets in src/graph.rs (:705, :2423,
:2657). The gate passes (warnings only), but they are cheap fodder for a
later sweep.
