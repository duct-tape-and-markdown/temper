# RETIRE-EDGES-FILL shipped

- CHANGELOG.md needed no edit: 759d85da had already replaced the
  `fill: "edges"` bullet, so the acceptance grep was already empty there.
- Outside the predicted files: `examples/base-harness/.temper/lock.toml`
  re-emitted. Only its engine stamp moved (the stamp hashes the built-in
  lock), and `emit::emit_program_runs_the_shipped_example_harness` fails
  without it. Any future built-in lock edit owes the same re-emit; a plan
  entry touching `src/builtin_lock.toml` should list that file.
- The edge walk went with the mode. `fill_count` and `coverage::check`
  no longer take the resolved edges or requirement kinds, and neither do
  `read::overview`, `impact_impl` and `requirement_detail`. explain's
  overview no longer runs `graph::resolved_edges`.
- A lock row still carrying `fill = "..."` now reads with the key
  ignored, not refused. The column was unreleased, so no shipped lock
  carries it.
- Human half after ship: re-emit the dogfood (`cargo run -- emit .temper`).
  `.temper/lock.toml` still lists the `fill` leaf. The guard also reports
  `root.fresh` on `src/drift.rs` and `tests/it/check_cost.rs`, which are
  declared inputs of the engineering skill's supporting docs, so this tick's
  edits stale those fingerprints. `docs/MIGRATING-0.0.32.md` is outside
  the build fence.
