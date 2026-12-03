# COVERAGE-EMBEDDED-EDGE-VACUITY-PIN shipped

The vacuity pin is `embedded_edge::assert_principle_serves_tenet`. It reads
`explain guide:guide/principle/p` and requires the resolved `serves` edge-out
line to `root/requirement/tenet`. Three verdicts call it first: coverage's
unfilled test, and the two read_verbs sole-satisfier tests (through
`embedded_edge_with_a_satisfier`). The pin title has its own test.

Observed: the session hook's `temper guard` reports `root.fresh` on the
dogfood (the src/drift.rs and tests/it/check_cost.rs inputs are stale against
the lock). That predates this tick, which never touches the dogfood.
