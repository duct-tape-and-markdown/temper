# KERNEL-NAMES-THE-GUARDED-AREA-NOT-THE-PLAYBOOK

Shipped as written. Two things the acceptance didn't quite get right:

- The acceptance wants `rg -i playbook sdk/src/generated/` to return nothing, but
  `sdk/src/generated/PatternRow.ts` (:10, :14) is generated from the PatternRow example
  values (`playbook-deploy`, "the `deploy` playbook"). The entry keeps those values, so
  the two hits remain. The acceptance's carve-out for PatternRow should cover the
  generated binding as well.
- The entry's re-bless command (`cargo test --test seam_bindings_current`) has no target
  to run, because the suite is one `it` binary. The command that works is
  `BLESS_SEAM_BINDINGS=1 cargo test --test it seam_bindings`. The `rust` rule's Tests
  section gives the same broken spelling. That rule lives in `.claude/`, which build
  can't write to, so a human needs to fix it.

The test-side prose still says "playbook precondition/area":
`tests/it/common/mod.rs:835,956` and the `//!` headers of `tests/it/precondition.rs` and
`tests/it/precondition_admissibility.rs`. That is outside this acceptance (tests are
exempt), but it is the same naming. Fold it in if the family reopens.
