# NARRATION-DRIFT-FOLDS-THIRD shipped

All named claims are fixed. `drift::undeclared_locus_members_from_doc` is now `undeclared_locus_members`. Beyond what the entry named:

- `LocusMemberSite::source_path` doc (drift.rs) still said the judge "joins against the lock's provenance column". It now says emit-owned paths. Same falsified claim as the gate.rs comment.
- The locus-declared guidance also lives in `examples/base-harness/.temper/lock.toml`, which the entry did not list. I regenerated it with the example's own emit, so its `engine` stamp moved too. Regenerating it needs `node_modules/@dtmd/temper` and `node_modules/.bin/tsc` symlinked into the example's `.temper`. The test's remedy text names only the SDK link, not tsc, so a reader following it hits `typecheck_spawn`. That is small friction in that assert message (tests/it/emit.rs:~3685).
- `.temper/lock.toml` (the dogfood) carries the same guidance and now differs from emit by one row. It is outside build's writable paths, so a human `chore(harness):` emit reconciles it. The `emit --dry-run` gate passes regardless.
- `undeclared_layout_members_from_doc` still has the `_from_doc` suffix. I did not check whether it still reads a doc; plan may want to look.
