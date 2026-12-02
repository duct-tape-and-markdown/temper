# KIND-EDGE-FIELD-ACYCLIC shipped: acyclic is a field fact

Shipped as the interface states. Observations for plan:

- A self-targeting edge field must spell `to` as a getter, since the kind is in its
  temporal dead zone while kind() runs. kind() therefore judges "targets its own kind"
  only when `to` is readable; a getter that throws ReferenceError is judged again by
  emit's walk (refuseAcyclicCycles in sdk/src/kind.ts), the one predicate in both
  places. "Own kind" is read as: the one target kind carries this very EdgeField object,
  declared or inherited. That admits a subkind inheriting the base's field and refuses a
  subkind adding an acyclic field aimed at its base (base members lack the field).
- The walk also covers file members' own edge fields (member.fields), not only
  embedded values, so an `at`-locus adopter kind's acyclic field holds too. No test
  pins the file-member path yet; a later entry could add one.
- An edge spelled by bare nested key (not a full address) is not normalized to the
  node address, so a cycle written that way is missed — the retired check had the
  same gap.
- `acyclic` does not reach the lock's rows: the refusal is SDK-side at emit, and the
  engine reads nothing new.
