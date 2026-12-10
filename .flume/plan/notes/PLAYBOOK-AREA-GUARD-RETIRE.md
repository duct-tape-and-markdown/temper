# PLAYBOOK-AREA-GUARD-RETIRE

Shipped as written. `AreaRow.precondition` is now a required `String`, so the
lock reader refuses an area row without one (`req_str`). That made
`RowError::Vocabulary` in `src/drift.rs` dead, since `mode` was its only
caller, so it is gone too. `LockRowError::Vocabulary` stays because kind and
compose rows still raise it.

`install::with_area` now has one caller, `precondition_decision`. It still
merges a projection finding with the area's refusal, so I kept it.

`tests/it/common`: I dropped the `area(.., AreaMode)` builder.
`precondition_area` is the only area builder now. I did not rename it, which
keeps the guard fixtures unchanged.

The tests[] line lives in `tests/it/precondition.rs`, as plan asked. It
appends a mode-only `[[declaration.area]]` table to the GuardLock fixture's
lock, and asserts that `drift::parse_declarations` reads the lock before the
append and refuses it after. The copy in `lock_declaration_rows.rs` is gone,
so the line has one home.

SDK tests: the guard-only cases are retired. The nested-trigger, one-hook and
no-attachment cases now drive a precondition. The `temper:gate-tool`
assertion moved onto the precondition hook test.
