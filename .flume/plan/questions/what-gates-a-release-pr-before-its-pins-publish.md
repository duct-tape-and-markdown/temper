# What gates a release PR whose engine pins are not yet published?

specs/distribution.md "Versioning" makes the bump, release commit and tag
human, and a cut shipped when the registry round-trips. It rules nothing on
CI over the release PR or on the post-publish npm lock sync. GH #90: in
`.github/workflows/temper.yml` both jobs (`gate`, `loop-gates`) run
`npm --prefix sdk ci` first; on a release PR it fails `EUSAGE` (the
`release` rule, "Why the npm locks trail the tag"), so no cargo gate or
`check` runs (0.0.30 #82, 0.0.31 #89). `release.yml` does not sync the
locks after smoke, so `main` stays red until a human commits it.

Two halves, each a fork:

1. Release-PR coverage. (a) split the gates so the cargo ones run in a job
   with no `npm ci`; note `cargo test` is not wholly npm-free
   (`tests/it/builtin_lock_frozen.rs` builds the real SDK), so that job
   carries clippy, fmt and the npm-free tests, and the SDK-seam tests stay
   with the install. (b) the cut keeps the pin bump out of the PR until
   after publish, so CI runs whole. (c) as today, gates run by hand.
2. Lock sync. (a) `release.yml` runs the sync after a green smoke and
   pushes (or opens a PR with) `chore(release): sync the npm locks`.
   (b) stays the release skill's human step.

Recommended: 1(a) and 2(a), as the issue asks. `temper.yml` is in build's
fence, but `release.yml` is human-only (the `release` rule; the fence
comment in `.flume/declaration.ts`), so 2(a) lands by a human
`chore(release)`/`chore(harness)` commit, never a build entry. The ruling
is a sentence in "Versioning" naming what gates a release PR.
