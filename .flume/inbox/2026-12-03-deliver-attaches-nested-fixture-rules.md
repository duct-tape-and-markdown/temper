# deliver attaches a nested project's rule, resolving its globs against the root

Observed 2026-12-03 in temper's primary checkout (engine 0.0.34, live
session). A Bash call touching `src/deliver.rs` attached, among others,
`tests/fixtures/extract_equivalence/.claude/rules/rust.md`, with the header
"applies to `src/deliver.rs`".

That rule belongs to a fixture harness nested under `tests/fixtures/`. Its
`paths` globs are written for that fixture's own tree. Matching them against
the root's `src/` gives a false match, and a rule from outside this harness
lands in the agent's context.

The fence exists elsewhere: engineering.md, "Cost scale", names "a nested
governed root" as one of the discovery fences every reader shares. deliver's
rule set appears not to honor it. Unverified: whether deliver finds rules by
its own walk or through the discovery index.

Native Claude Code behavior for nested `.claude/rules` was not probed here.
The fix should state it with a citation or a probe before relying on it.
