# What does `emit --frozen` write?

The corpus gives two answers that can't both hold:

- `specs/model/adoption.md`, "Install": "`emit --frozen` writes nothing,
  this file included" (ruled in 9090e995).
- `specs/distribution.md`, "What ships — three channels" (CI: "re-run
  `emit --frozen` and byte-compare") and `specs/model/pipeline.md`, "Emit"
  ("CI re-emits and byte-compares") describe the CI check. Every
  `docs/MIGRATING-0.0.2x.md` spells that check as `temper emit --frozen`
  then `git diff --exit-code`, which only works if a frozen emit writes.

The code follows the docs. `EmitOptions::frozen` (src/drift.rs) and the
`--frozen` help (src/main.rs) say "refuse network access; emit performs no
network I/O today". A frozen emit writes its projections and lock, and skips
only the workspace `.gitignore`.

If the adoption sentence is built as written, the documented CI recipe goes
vacuous: a frozen emit writes nothing, `git diff` stays clean, and CI is
green over a stale harness.

Options:

1. **Frozen means no network, and nothing else.** Narrow the adoption
   sentence so a frozen emit skips only the `.gitignore` write (or writes it
   too), and keep the CI recipe as it is.
2. **Frozen means write nothing, and compare.** A frozen emit computes every
   projection, writes nothing, and fails when any byte differs from disk. The
   byte-compare moves into the verb, and the CI recipe and migration notes
   change with it.

Recommended: option 2. "Frozen" reads as "don't change the tree", the
adoption sentence already says it, and a byte-compare built into the verb
can't be skipped by a CI job that leaves out the `git diff` step. Option 1
keeps a flag that does nothing a plain emit doesn't. Option 2 changes the
published CI recipe, so it needs the human's ruling.
