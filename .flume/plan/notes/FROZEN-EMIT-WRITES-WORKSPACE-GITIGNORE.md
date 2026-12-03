# FROZEN-EMIT-WRITES-WORKSPACE-GITIGNORE shipped

emit_program now gates ensure_workspace_gitignore on dry_run alone. The
frozen-skip test is retired and replaced with a test that a frozen emit
writes the gitignore and a pin that a dry-run emit writes none.

Observed, not acted on: the dogfood's guard hook reports root.fresh for
src/drift.rs and tests/it/check_cost.rs (the engineering skill's declared
inputs) from session open, before this tick touched anything. The lock is
stale against trunk. Re-emitting .temper is a human chore(harness) job
that this build cannot do.
