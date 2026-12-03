# A pathless Grep pays what is owed

Shipped as named: the Grep arm in `src/deliver.rs` now treats an absent
`path` as touching nothing and still calls `attach`, so owed parts drain.
Test `parts_still_owed_attach_on_a_grep_call_that_names_no_path` fails on
the base (no context returned) and passes here.

Observed, not fixed: every session's `temper guard` PostToolUse hook in this
worktree reports `root.fresh` on `src/drift.rs` (an input of
`rule:engineering`) as stale against the lock. Pre-existing (the session
start advisory names it too); this tick did not touch `src/drift.rs`. A
human re-emit of the dogfood clears it.
