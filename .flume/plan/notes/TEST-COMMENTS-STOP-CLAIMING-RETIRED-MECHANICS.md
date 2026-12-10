# Retired-mechanism test comments cut

Every named line was cut or corrected in place. The acceptance grep ("no comment
under tests/it names a scratch import") also hit files the entry did not list,
so the same phrases were cut there: gate_fail_loud.rs:112,
lock_declaration_rows.rs:9 and :249 (an `import::run` reference), emit.rs:18 and
:4036, and common/mod.rs:413 and :1217.

Left standing, because it is not a comment: the test fn
`emit::check_harness_and_session_start_gate_the_raw_harness_with_no_scratch_import`
still names the retired mechanism. Renaming a test changes its identity for any
pin or tests[] line that names it, so this tick did not rename it. If plan wants
the name to agree, that is a separate one-line entry.
