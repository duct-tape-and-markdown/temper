# VOCAB-STANDARDS-HOLDER: shipped; the revert was a test-harness race

- The prior revert was not the address-substring theory. The judge runs
  nextest, one process per test, and `ensure_sdk_built` (tests/it/common)
  guarded its `rm -rf dist && tsc` with an in-process `Once` only. Concurrent
  processes deleted `sdk/dist` under each other's node programs
  (ERR_MODULE_NOT_FOUND), so which SDK-wired lines failed was random.
  Reproduced with nextest at 4 threads, then fixed with a cross-process file
  lock in CARGO_TARGET_TMPDIR (exclusive to build, shared while reading);
  4 nextest reruns and the judge's runner went 7/7. Any earlier named-lines
  revert of an SDK-wired test may have the same cause.
- reviewRemainder exports from the `patterns` subpath only, beside
  `intentTrace`, which the root doesn't export either. index.ts gains only
  the `ComposedValues` type that `ResolveOptions` now names.
- The review remainder is `enumOf("held", ["check","standards","none"])`,
  not `deny("held", ["review"])`: two `deny` clauses on `held` share the
  label `invariant.deny.held`, which is a malformed lock when both are
  bound. A new holder species must join that list.
- By-value edge resolution is generic (kind.ts `withValueEdge`,
  `composedValues`, `withResolvedValueEdges`). Only `through` uses it; moving
  the fix edge onto it stays derive's.
