# Consumer scope kind beside the vocabulary: pinned green

Both pins hold on the base, as ruling cd83ceec's probe said. They live in
tests/it/vocabulary_consumers.rs: `cascade_scoped` edits the Cascade
fixture so it declares a `scope` kind (leaves area, owner), admits it with
`[...admission(), { host: rule, admits: [scope] }]`, and replaces the two
prose "Area: … Owner: …" orientations with scope nodes. `cascade_standards_edited`
now delegates to a new multi-edit `cascade_standards_with`.

Observed only: a clause written `{ severity: "error" }` emitted without
complaint. It failed only at `check`, as a gate.load-fault ("outside the
closed `required`/`advisory` vocabulary"). `Severity` in sdk/src/contract.ts
is `"required" | "advisory"`, so either the fixture typecheck does not run
before emit or it does not refuse there. An adopter who mistypes a severity
learns of it one verb late, and `check` then loses the whole gate, not just
that clause. Plan should look at whether emit ought to refuse that lock row.
