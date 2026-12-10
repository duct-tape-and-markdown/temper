# ONE-JOB-ONE-HOME-FOLD

Shipped every named site. Two deviations from the entry's files[]:

- tests/it/coverage_note.rs needed no edit: its write_skill already writes
  through common::write_skill (it only builds the SKILL.md body). Left as is.
- common::write_agent takes agent_kind's shape (root, relative, name) and
  returns the path; layer_join's call now passes "reviewer.md". Its body
  heading is agent_kind's "# Reviewer"; layer_join asserted only findings.

tap::relativize keeps its Option<String> signature (deliver keys String sets)
and spells through HarnessRelativePath::from_path. One change at the margin:
a non-UTF-8 path used to come back None and now comes back lossy-spelled, the
same as every other HarnessRelativePath door.

Unrelated observation: `cargo doc --document-private-items` prints ~150
rustdoc link warnings across src/ (the gate passes because it does not deny
warnings). That is a standing signal nobody reads.
