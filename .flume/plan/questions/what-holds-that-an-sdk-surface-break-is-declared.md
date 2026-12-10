# What holds that a narrowed SDK export is declared a break?

specs/distribution.md "Versioning" rules that every break an adopter meets
(an SDK export or signature among them) lands under `### Breaking`, routed
by a `BREAKING:` body line mined at the cut. It names no holder that
notices a break, so the line depends on the build agent's own reading
(GH #88: 0.0.31 removed `line` from `invariantOf`/`factOf` nodes with every
gate green; three export narrowings on 2026-12-10, e.g. `5fe963ec`, were
checked unreachable by hand only). `sdk/test/root_exports.test.ts` holds
nameability of the root and `patterns` faces, never their stability.

Fork:
(a) a gate diffs the emitted `.d.ts` face of each `package.json` `exports`
entry (`.`, `./claude-code`, `./patterns`, `./pipe`) against the last
published version, failing a removal or narrowing unless the commit
carries a `BREAKING:` line. Needs the registry at gate time, and a build
tick's gates cannot read the body it has not yet written.
(b) a committed face snapshot per entry point, re-blessed like the seam
bindings (`BLESS_SEAM_BINDINGS`); any surface change fails until blessed,
so the diff is visible to review and the cut, and the `BREAKING:` line
stays the author's.
(c) stays review-held, as today.

Recommended: (b). It is decidable offline and in-tree, matches an existing
bless shape, and turns "someone noticed" into "the diff shows it". The
ruling is a sentence in "Versioning" naming the holder; whether the
snapshot also refuses an unblessed narrowing without a `BREAKING:` line is
the half (a) adds, and is the human's call.
