# Retired TOML authoring claims cut from src/ comments

Shipped comment-only, as the entry scoped it. The Features::satisfies doc is a
ts-rs seam type, so sdk/src/generated/Features.ts was re-blessed in the same
commit (BLESS_SEAM_BINDINGS=1).

Debt, not taken (the entry said it was not this entry's call):
- `Satisfies.rationale` is always `None`. compose.rs builds every Satisfies
  with `Satisfies::new`, and no lock row carries a rationale. read.rs still
  branches on it ("no rationale authored" at the why/requirements narrations,
  :1800 and :2706), and its docs at :759, :1793 and :2761 still say "authored
  rationale". So `Unit::satisfies_clauses` duplicates `Unit::satisfies`, and the
  read family's rationale arm is dead. Folding the clauses into the name-vec
  would retire both, along with those three docs.
- `Predicate::DependencyExists` has no `predicate_from_row` arm, so only
  in-crate construction reaches it. Its doc now says that. It exists for the
  admissibility fence and its test.
- The `cargo doc` private-link warnings (document.rs:4 `value_to_json` and
  others) predate this entry.
