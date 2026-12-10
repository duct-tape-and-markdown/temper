# SDK root drops the reference pattern

Shipped. Two observations for plan:

- files[] missed one in-fence consumer: `tests/it/bundle.rs`
  `reference_program()` splices `reference` into the memberless built-in
  program's root import. It failed `cargo test` until it imported from
  `@dtmd/temper/patterns`. It now does.
- files[] named a CHANGELOG.md Unreleased line. The build task forbids
  changelog lines, so none was written. The commit body carries the
  migration (import `reference`, `ReferenceInit`, `Playbook` from
  `@dtmd/temper/patterns`), and the release cut owes it an Upgrading line.

The new test (`root_exports.test.ts`) refuses any root export whose
declaration lives in `patterns`, `playbook` or `reference`, types included.
It holds the root-export half only. The section's import-specifier test
over `sdk/src` is still unwritten.
