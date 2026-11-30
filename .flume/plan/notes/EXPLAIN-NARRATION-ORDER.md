# EXPLAIN-NARRATION-ORDER

Shipped as written. The overview now goes Requirements, Patterns, Kinds. The
Kinds section lists the kinds that have members first, then one line,
`N kinds with no members — ask temper explain with any of kind:a, kind:b`.
That line counts as one `  • ` entry, so TAP-FRESHNESS-PER-POPULATION's
append goes after it, at the end of `overview` in src/read.rs. The source
strand is now prepended in `explain_target` rather than inside `explain`,
because its rows (member_sources) live only on that path. A direct caller of
`read::explain` never sees it, as before.
