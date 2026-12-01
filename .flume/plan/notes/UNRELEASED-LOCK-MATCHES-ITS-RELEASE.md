# Unreleased lock matches its release

Shipped: `engine_stamp::stamp_agrees(running, recorded, facts)` is the one
predicate; `crate::engine_agrees(recorded)` binds it to ENGINE_STAMP and the
embedded `builtin_lock::FACTS` (now a pub(crate) const, the same bytes build.rs
digests). gate.rs engine-matches, check.rs load_fault and compose.rs
retire_stale_builtin_rows all route through it. The unreleased-reads-release
direction stays a mismatch, per the entry.

Observed: no test can run the gate as a *released* engine (the test binary is
always a checkout build), so the acceptance is proved at the predicate, not
end-to-end. A release-built smoke (TEMPER_RELEASE=1) against a committed
unreleased lock would close that; the release workflow's registry smoke is the
natural home. build.rs now carries `#[allow(dead_code)]` on the shared module,
since the predicate is engine-only.
