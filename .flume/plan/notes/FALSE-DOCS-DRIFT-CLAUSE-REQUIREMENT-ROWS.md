# FALSE-DOCS-DRIFT-CLAUSE-REQUIREMENT-ROWS shipped

Corrected the three named docs in src/drift.rs and re-blessed ClauseRow.ts and
RequirementRow.ts. A fourth instance of the same falsehood sat in
ClauseRow::kind's doc ("inside a RequirementRow's clauses it is the
requirement's set-scope demand"). It was fixed in the same commit, since it was
the same claim the entry corrects, one field up.

Not filed: `cargo doc --document-private-items` emits pre-existing
private-link warnings in drift.rs (ClauseRow::from_table, read_lockfile,
resolve_source_dependency). The gate passes them, since they are warnings.
