# Should the runner match SDK test titles case-insensitively?

`.flume/runner.mjs` builds `--test-name-pattern` from `lineRegex(line)`,
which lowercases the line's words. Node's name pattern is case-sensitive.
So an SDK test whose title has a capital letter after the first word never
runs under the filter, and the judge reports its line as `unnamed`, even
when the test is titled verbatim and passes. Rust names are snake_case, so
only the SDK half has this problem.

Probe (2026-12-02, node v22.23.5, the tree at e1f18438): the filter
`a.*blank.*…unverified.*prefix` reported the title "…rather than an
UNVERIFIED prefix" as `fail`. The same pattern written as the regex literal
`/…/i` ran it and it passed. That attempt's afterMerge `named lines` gate
reverted VOCAB-FACT-SOURCE-UNVERIFIED for this.

`.flume/` is human territory, so no build entry can make this change.

**Needed:** a human `chore(flume):` edit to `runSdk` in `.flume/runner.mjs`.

**Recommended:** pass the pattern as `/${pattern}/i`. The verdict is still
decided by `carries`, which already compares lowercase. Until this lands,
plan keeps SDK test titles lowercase, which the queue entry now says.
