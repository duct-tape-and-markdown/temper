# CHECK-ANNOUNCES-LEFT-OUT-SHIPPED-CLAUSES shipped

- compose::left_out_shipped_clauses now keys sameness on the clause id (the 36c833c3
  ruling), not compose::same_clause; explain reads the same function, so its
  left-out list changed with it. same_clause still marks explain's "built-in"
  provenance, so a re-tuned shipped clause reads "authored" and is not listed as
  left out.
- Gap: no test pins the tuned-not-left-out case (a shipped clause restated at its id
  under another severity). Both verbs hold it through the one function, but a red
  case would need a hand-built ClauseRow fixture; worth a pin entry.
- compose::declared_left_out_clauses is the per-owner pass the gate calls: root first,
  then each built-in kind whose contract the lock declares, each diffed against its
  own shipped contract. A subkind never repeats its base's drops. explain diffs the
  base-inclusive chain (shipped_clauses), so explain on a subkind of a declared base
  still names the base's drops. The two verbs answer different questions; worth a look
  if that reads as a disagreement.
- Base-silence check done by hand: with src/ reverted to HEAD and these test files in
  place, all three tests[] lines fail and the pin passes.
