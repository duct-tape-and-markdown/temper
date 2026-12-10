# Retired table spellings leave the comments

Shipped as written, plus one same-class site the entry did not list:
`src/drift.rs` (`edge_to_from_table` doc) placed the `edge` fact's
required-column refusal in `crate::main`; it lives in
`drift::edges_from_declarations`, and the doc now links it.

Debt (not this entry's call): `Primitive::key` (`src/kind.rs`) has no
caller in `src/` or `tests/` that grep finds — every `.key()` call site is
`Predicate::key`. It is `pub`, so clippy stays quiet; it looks like a
zero-consumer export ("An export earns its consumer"). Confirm with LSP
findReferences before filing a cut.

Left standing: `tests/it/requirement_roster.rs:866` and
`tests/it/common/mod.rs:1291` name `[requirement.*]` as retired, and
`requirement_roster.rs:118` holds `[[kind.skill.clause]]` in a fixture string.
