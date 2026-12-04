# Nested rule stays in its subdirectory

Shipped: each delivered path rule now carries a home, the directories the
rule locus's leading `**` spans (new `extract::leading_globstar_span`, beside
`globstar_span`, sharing `span_match`). `touches` refuses any path not beneath
that home before matching globs, for file and directory touches alike. Root
rules have an empty home and behave as before.

Left as the entry said: a nested rule's globs still match root-relative paths.
Whether Claude Code resolves a nested rule's `paths` against its subdirectory
is UNVERIFIED (no probe), so a nested rule over `src/**/*.rs` still never
matches `apps/web/src/x.rs`. The test uses `**/*.rs` so it holds either way.
A probe settling the glob base would be a spec ruling, then a follow-up entry.

Still standing (not this entry): `path_rules` reads the builtin kinds, not
the program's relocated rule kind, so a relocation's `exclude` (e.g.
`tests/fixtures`) does not fence deliver. The fixture rule under
`tests/fixtures/extract_equivalence/.claude/rules/` now attaches only for
paths beneath that fixture, which shrinks but does not close that gap.
