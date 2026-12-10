# NARRATION-DRIFT-FOLDS-EIGHTH: every named site folded

All 19 files' sites cut or restated; comment lines net-negative (about 90 removed, 64 added).
Two ripple facts for the next fold:

- extract.rs doc edits on `Features`/`FencedBlock` move the ts-rs seam bindings
  (`sdk/src/generated/Features.ts`, `FencedBlock.ts`), reblessed here. A narration fold
  touching a `#[derive(TS)]` doc owes that rebless, or `seam_bindings_current` fails.
- reporter.rs test renamed `the_post_edge_block_speaks_...`; the shared helper
  `tests/it/common::post_edge_refusal` (and its five call sites) still calls the post
  edge's block a refusal. It was not named here: it belongs in the next fold.
- Unnamed residue seen in passing: graph.rs still carries `specs/model/...` path pointers
  in comments (:458, :1290, :2176, :2194, :2240, :2726, :2751, :2870), and
  tests/it carries several more. The rust rule retires those.
- kind.rs `edge_placements: None` comment cites `[crate::main]` as where `emit`
  renders a format; the render runs in the SDK, so that is likely the same
  wrong-source shape as contract.rs's fixed `crate::main` claim.
