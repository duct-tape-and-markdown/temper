# Test-fixture fold residue: shipped

`common::write_lock(root, declarations, members)` now takes members; its 228
existing callers pass `Vec::new()` (mechanical, script-driven). That arg is
why the diff is net-positive in lines (+~180) though the residue it folds is
gone: a members-free spelling beside it would have been the second surface.

`common::Explain` (struct of `read::explain` inputs, `Default` = empty,
`.run(target)`) replaces every per-file wrapper (read_verbs `explain`,
`explain_over_log`, `explain_kind`, `explain_patterns`; nested_member
`explain`) and every direct 18-positional call (read_verbs, check_cost).
`read_verbs::kind_contracts` stays local: a fixture derivation, not a wrapper.

Lock setups folded onto write_lock: coverage_note, install, layer_join,
layout_edge_slot, layout_kind (3 incl. intent_payload-derived), layout_prose_import,
memory_gate, prose_include, read_verbs, reporters, check_cost
(represented_projection_harness).

Kept as emit subjects (report/err/expect, re-emit idempotence, reap,
projection bytes, lock-row encoding): acceptance, hook_kind, json_document_format,
lock_declaration_rows (whole file: the lock rows emit writes are its subject,
`emitted` helper included), memory_contract, declared_input (input fingerprint
family), local_locus, locus_template, kind_extension, nested_member, toml_document,
settings_local_kind, memory_local_kind, check_cost cost probes,
install `emit_from_harness` (teardown mode, not default options).
