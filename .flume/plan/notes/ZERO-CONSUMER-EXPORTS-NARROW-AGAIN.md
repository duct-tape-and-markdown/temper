# ZERO-CONSUMER-EXPORTS-NARROW-AGAIN: shipped, one premise off

Every named item narrowed except `install::GuardedLocus`. The entry said only
private fns name it, but the tree contradicts that: `pub fn guard` (install.rs
~2745) and `pub fn shell_edge_findings` (~2161) take `&[GuardedLocus]`, and
tests/it/install.rs calls `shell_edge_findings`. The entry's own rule, "types in
consumed signatures stay public", keeps it `pub`. A sweep should check
signatures, not only callers, before it names a type again.

The narrowing exposed dead code, which this commit deletes:
- `Bytes::forget` had no caller anywhere.
- `drift::module_stale_from_doc` had no caller. The `MODULE_FAMILY` row in the
  family table (drift.rs ~6121) already judges module staleness.
- `CustomKind::absence_closer` was a test-only wrapper over `absence_gate`. Its
  one test now maps `absence_gate` inline, with the same assertions.

Observed: `cargo doc --document-private-items` prints about 144
`private_intra_doc_links` warnings tree-wide. These are public docs linking to
private items, and this tick adds a few more (`gate_in`, `read_lockfile`,
`builtin_digest`, ...). The gate runs `--quiet` without `-D warnings`, so they
do not fail it. If the bar should ever be `-D`, that is a human call.
