# Which engine stamp should the dogfood's committed lock carry, when its hooks run the released engine?

Driver: session mining, 2026-12-01. All 61 recent ticks opened with `root.engine-matches` among their session-start advisories: "the committed lock records engine version 0.0.28+unreleased.948a3555c6cd, but this gate is running engine version 0.0.28". It's true, and it's permanent. Two standing choices collide:
- **Committed locks carry the checkout's `+unreleased.<digest>` stamp.** CI's `emit --frozen` and the byte-compare tests expect it, and `TEMPER_RELEASE=1` is set only in `release.yml`.
- **The dogfood's gate hooks run the released engine** from `.temper/node_modules` (CLAUDE.md: the dogfood feels what an adopter feels, so a feature is unfelt until a cut).

So the advisory fires in every session, and it's false for its reader: nothing about the lock is wrong. Each tick pays its context, and an agent may spend turns on it.

Answers that fit:
- **(a) Dial `root.engine-matches` for the dogfood**, as a reviewed softening in the committed program. Simple, but it hides the check in the one harness that would notice a real mismatch.
- **(b) Treat `X+unreleased.<d>` against engine `X` as matching**, as a product rule: an unreleased build of the version the engine is. That makes a pre-release lock read as current for its release, which is arguably true, and every adopter who builds from source gets it too.
- **(c) Commit locks stamped by the released engine** after each cut, and loosen the frozen-emit and byte-compare checks to accept either stamp. That's two stamping regimes to keep straight.

Recommendation: (b). The stamp already encodes the relation: a `+unreleased` build of X is X's code. The finding exists to catch a lock compiled by a different compiler, and X+unreleased against X between cuts isn't that. The strongest objection: an unreleased build between X and X+1 can carry changes X doesn't have, so its rows may differ. Counter: the advisory's remedy, re-emit, would then produce a lock the released X reads differently. (b) holds only if a cut re-emits, which the release recipe already does.

Ruling lands in the spec section that defines `root.engine-matches`, with a decisions file if (b).
