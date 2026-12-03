# flat-tree is held by a test

Shipped `tests/it/flat_tree.rs`: the pin `no_rs_file_sits_below_the_top_level_of_src`
walks `src/` (walkdir, min_depth 2) and fails naming every nested `.rs` path; a
vacuity guard asserts `src/lib.rs` exists. A second test drives the same walk over a
temp tree to show it names `split/inner.rs` and passes a `.rs`-free asset dir.

The skill's "Held by: nothing" line for flat-tree (the advisory
`invariant.deny.held` finding at session open) is now stale; updating it in
`.temper/` is the human chore(harness) the entry named.
