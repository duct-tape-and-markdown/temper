# REQUIREMENT-DETAIL-READS-FILL-COUNT shipped

requirement_detail's load-bearing line now reuses left_unfilled: it still
requires exactly one opt-in satisfier, and additionally that removing it
strands the requirement by fill_count. The default-fill output is unchanged.

Observed:
- left_unfilled computes fill_count for the whole roster, and this caller
  needs one requirement. That's harmless at read scale. If a third caller
  wants a single requirement, split out a per-requirement predicate.
- Under an `edges` fill, a required requirement reached by exactly one
  non-opt-in edge (no satisfier) gets no load-bearing line, because the
  line names satisfiers only. The entry scoped it that way. Whether the
  reverse strand should name the sole edge's source is a design question
  for plan, not built here.
- Every Bash call in this session tripped the dogfood guard on stale
  root.fresh inputs (src/drift.rs, tests/it/check_cost.rs). It is
  pre-existing and fixed by a re-emit, outside this tick's writable paths.
