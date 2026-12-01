# Nested-root check tests pin their subject

Both nested-governed-root check tests in tests/it/cli.rs now assert `run.ok`
and `rule (1)` in the census, for each spelling, before the locus-declared
verdict. I confirmed they go red when the fixture's rule is removed and when
the nested lock is corrupt. The second test's `assert_eq!(from_parent.ok,
inside.ok)` was dropped because the per-spelling `ok` pins imply it. No debt
observed.
