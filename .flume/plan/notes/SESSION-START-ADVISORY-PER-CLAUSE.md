# SESSION-START-ADVISORY-PER-CLAUSE: shipped; one pin outside files[] moved

- `tests/it/reporters.rs` `all_four_reporters_render_the_same_non_empty_finding_set`
  parsed session-start advisory bullets as whole findings; it now compares the
  advisory heading as per-clause counts of the source's warns, and blocking and
  checked findings whole. The entry's files[] did not predict this edit.
- Clause lines are ordered by clause id (BTreeMap), not by first appearance.
- The guard's `root.fresh` finding on `src/drift.rs` (the shared-concept
  supporting doc's declared input) was standing at session open and fired on
  every shell call; it is dogfood drift outside build's writable paths, so a
  human re-emit is needed.
- `cargo doc` warns on private links in `src/admissibility.rs` (pre-existing,
  exit 0).
