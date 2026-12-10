# UNTESTED-SIBLING-CASES-PINNED shipped

All three sites stood at pick time; none dropped. Each test was checked by mutation
(reverted afterwards), not only run green:

- reporters.rs: re-keying `left_out_shipped_clauses` on `same_clause` turns the
  tuned-not-left-out test red.
- many-edges.test.ts: removing the file-member `draw` call in `refuseAcyclicCycles`
  turns the new file-member test red, and only that test, so nothing else covered the path.
- emit.rs: the version-less payload test drives a real node program that writes
  `{"declarations":{}}` and exits before the pipe prints. Before b70102bc the peek
  mapped this to `UnsupportedSeamVersion { got: 0 }`.

The entry says "announced as tuned", but no announcement family for tuned clauses
exists. The spec rules only "tuned, not left out" (builtins.md "Default contracts").
The test asserts that, plus non-vacuity: a clause the contract does not restate is
still announced.
