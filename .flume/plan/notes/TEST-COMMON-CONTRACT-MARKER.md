# TEST-COMMON-CONTRACT-MARKER shipped

`common::contract_marker(kind: Option<&str>)` now lives in tests/it/common/mod.rs, with the
same shape as ada76d9f. Both per-file copies are gone: `contract_marker` in
lock_declaration_rows.rs and `root_contract_marker` in root_contract.rs. The struct-update
spelling of the kind marker in root_contract.rs (`AssemblyFactRow { from: Some("skill"), .. }`)
now calls the builder too. No test file spells a `contract` AssemblyFactRow by hand.
CHECK-ANNOUNCES-LEFT-OUT-SHIPPED-CLAUSES must call `common::contract_marker` and must not
re-add the helper from ada76d9f's diff, which would collide with this one.
