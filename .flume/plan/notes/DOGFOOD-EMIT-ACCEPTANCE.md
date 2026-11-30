# DOGFOOD-EMIT-ACCEPTANCE: tests/it/dogfood.rs emits the dogfood from a copy

`tests/it/dogfood.rs` copies `.temper/` (without its lock, so the emit is
fresh) into a temp root, vendors the SDK and tsc via the new
`common::vendor_program_workspace` (also used by the example emit test now),
emits once per run (OnceLock), and asserts named facts. It also asserts the
checkout's `.claude/` and `.temper/lock.toml` bytes are unchanged by the run.
An entry naming a dogfood fact adds a case reading `emitted()`.

`common::copy_tree` now prunes `node_modules` directories: a human's install in
the checkout (real `typescript/` dir) would otherwise be copied whole.

Observed: the rule kind's built-in clauses never appear as lock rows; the lock
declares no rule clause, so `compose::builtin_contract` falls back to the
embedded floor. The pin compares that resolution to `builtin::contract("rule")`.

The committed dogfood `.claude/` still carries `skills/harness-map` and the old
settings; the human chore(harness) re-emit is still owed (the test reads a
temp emit, so it is green regardless).
