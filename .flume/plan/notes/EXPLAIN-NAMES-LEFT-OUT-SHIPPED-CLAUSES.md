# EXPLAIN-NAMES-LEFT-OUT-SHIPPED-CLAUSES

Shipped. The shared computation lives in `src/compose.rs`: `shipped_clauses(kind, kinds)`
(the embedded default over the kind's base chain, top-level clauses), `same_clause`
(label + severity + predicate), `with_when_bodies`, and
`left_out_shipped_clauses(shipped, in_force)`. CHECK-ANNOUNCES-LEFT-OUT-SHIPPED-CLAUSES
should read these rather than walk the chain again; for the root it can pass
`builtin::root_contract().clauses` as `shipped`.

Observed, for plan to weigh:
- Equality is structural, as the entry's notes say, so a shipped clause the author
  keeps but re-severities reads authored in force **and** is listed as left out. That
  is literal to "same clause", but a reader may take "left out" to mean the address is
  gone. If the spec means address-level, `same_clause` is the one place to change.
- A left-out `when` clause is named once at top level; its body clauses are not
  listed beneath it.
- `narrate_kind`'s "nothing declared" guard does not count left-out clauses, so a
  kind with no counsel, locus, layout or hosting that declares `[]` would read the
  empty line and not its left-out list. No shipped kind reaches it today (every
  built-in declares a locus).
