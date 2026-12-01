# `check <subdir>` resolves the lock's paths against the cwd, not the named root

Found by dotclaude and reproduced from temper on 0.0.28 (2026-12-01). In `~/repos/dotclaude`, whose `user/` is a nested governed root with its own `user/.temper/lock.toml`:
- `temper check user` reports all 7 of `user/`'s projections as `root.locus-declared` undeclared ("0 declared");
- `cd user && temper check .` reports none.

`check`'s own help: the path argument "resolves the same way for every reporter — a harness root … Every spelling of one harness resolves to the same verdict". Two spellings of one harness give different verdicts here, so the lock's declared paths seem to be joined against the cwd rather than against the harness root the argument names.

Acceptance:
- **new:** `temper check <dir>` run from a parent directory and `temper check .` run inside `<dir>` give the same findings, for a `<dir>` holding its own `.temper/lock.toml`;
- **kept:** `check` of a workspace directory (`<dir>/.temper`) still gates the harness root enclosing it.
