# EXPLAIN-KIND-COUNSEL-AND-CLAUSES shipped; two provenance notes

- `src/builtin_lock.toml` did not move: no shipped kind declares `fieldGuidance`,
  so the re-derived rows are byte-identical (`builtin_lock_frozen` green). The
  new `field_guidance` column is omitted when empty.
- Clause provenance diverges by mechanism between the two readers. `explain`
  (Rust) marks a clause built-in when it structurally equals a clause (label,
  severity, predicate) in the embedded default contract of the kind or a base.
  The reference kind topic (`sdk/src/reference.ts`, `isShippedClause`) marks by
  JS identity. They differ when a program re-writes a shipped clause verbatim
  (not spread): explain says built-in, the reference says authored. The lock
  carries no provenance column, so the engine can only judge structurally. If
  the two must agree, the fix is a `shipped` marker on the clause row written
  by the SDK — a seam change for plan to weigh.
- Field counsel is stored as a name-keyed table (`BTreeMap`), so `explain`
  lists it in field-name order, not authored order (the guidance rule keeps
  authored order). Fine for a read; noted in case order becomes a contract.
- Counsel provenance: own counsel equal to the shipped row's reads built-in
  (an imported built-in's row carries its shipped guidance verbatim).
