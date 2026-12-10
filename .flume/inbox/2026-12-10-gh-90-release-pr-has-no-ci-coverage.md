# GH #90: release PRs get no CI coverage, and the lock sync needs a human

Routed from duct-tape-and-markdown/temper#90 (open since 2026-12-03). Read
the issue for both cases (the 0.0.30 and 0.0.31 release PRs) and its two
wanted changes.

Still current on main at 5de3c4ee. In `.github/workflows/temper.yml` both
jobs (`gate` and `loop-gates`) run `npm --prefix sdk ci` as their first
build step. A release PR bumps the engine pins to a version that isn't on
the registry yet, so that step fails `EUSAGE` (`.claude/rules/release.md`,
"Why the npm locks trail the tag"). cargo test, clippy, fmt and `check`
never run. `release.yml` doesn't sync the npm locks after its smoke, so main
stays red until someone commits the sync.

The next cut is queued: the board holds its Breaking notes. Steps 1 to 3 of
the cut (changelog and migration note) stay human, per the issue.
