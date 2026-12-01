# 0128 — an unreleased lock matches its release when the built-ins agree

- **Date:** 2026-12-01 · **Status:** accepted

## Context

All 61 recent ticks opened with `root.engine-matches`. The dogfood's lock
carries `0.0.28+unreleased.948a3555c6cd`, because committed locks carry the
checkout's stamp for CI's frozen emit. Its hooks run the released 0.0.28,
because the dogfood feels what an adopter feels. The advisory fired every
session and was false for its reader: the lock was cut from the same commit
the release was. Question `the-dogfood-lock-stamp-versus-its-released-hooks`.

## Decision

**`X+unreleased.<d>` matches engine `X` exactly when `X`'s built-in facts
digest is `d`** (`pipeline.md`, "The lock"). The stamp's digest is already
"of those facts, so it moves exactly when a snapshot goes stale", and the
finding exists to name a lock whose built-in snapshot this engine does not
share. Equal digests mean it does. Unequal ones still fire, with re-emit as
the remedy.

## Rejected

- **Matching on the version prefix alone** (the question's (b) as first put).
  An unreleased build past X can change the built-ins, and it would hide
  exactly that.
- **Turning the advisory down for the dogfood.** It hides the check in the
  one harness that would notice a real mismatch.
- **Committing locks with the released engine's stamp after each cut.** That
  means two stamping regimes, and loosening the frozen-emit and byte-compare
  checks to accept either.
