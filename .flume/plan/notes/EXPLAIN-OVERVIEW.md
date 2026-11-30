# EXPLAIN-OVERVIEW

Shipped: bare `temper explain` prints `read::overview` — every kind in
`contracts` (the set `kind:` resolves against) with its member count, every
roster requirement with its coverage state, every lock pattern with its
title and member count; each line ends "ask `temper explain <qualified
target>`". `explain_target` now takes `Option<&str>` and returns the
overview before the edge/reachability/tap reads it never uses.

Not done here (outside build's writable paths): the entry's note says 0125
moves the skill description's "which domains are taken" line to this
overview. That edit lives in the harness's `.temper/` sources, a human
`chore(harness):` change, not a build tick. Grep found no such line under
`.claude/` or `.temper/` in this tree, so it may already be gone; verify.
