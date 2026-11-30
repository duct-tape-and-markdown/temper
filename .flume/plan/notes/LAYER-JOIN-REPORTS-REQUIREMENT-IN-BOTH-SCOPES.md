# Requirement in both scopes: shipped, with a new rule label

- The finding rides a fixed gate rule, `layer.requirement-in-both-scopes`
  (src/gate.rs, `requirements_in_both_scopes`), at warn. No new predicate;
  same shape as `clause.label-collision`. It is not dialable (no clause row);
  if the corpus wants a dial address for it, that is a spec call.
- One finding per shared name, listing every joined layer that declares it
  (deduped), so two layers sharing X with the host still report X once.
- `compose::JoinedRequirement { layer, row }` rides `LockFamily::joined_requirements`;
  `read_layer_clauses` is renamed `read_layers`. Joined requirements never enter the
  host roster: nothing judges their fill or clauses. A joined requirement's own
  clause rows are unqualified and unvalidated; if admissibility of a user lock's
  requirements is wanted (fail-closed), that is a follow-up.
- Sibling LAYER-JOIN-REPORTS-SAME-NAME-SKILL-OR-AGENT can extend `JoinedLayers`
  the same way for member rows; EXPLAIN-NARRATES-JOINED-SCOPES can read
  `joined_requirements` (read.rs currently passes `&[]` layers).
