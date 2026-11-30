# Provider-fact literals folded into the face

All four named sites now read the fact from the face:

- `telemetry.rs` SESSION_START -> `builtin_kind::SESSION_START_LOAD_REASON`.
- `gate.rs` "supporting-doc" -> `builtin_kind::SUPPORTING_DOC`. The const had
  lived in `kind.rs` (the model), itself a provider literal in the generic
  layer; moved to `builtin_kind`, and `kind.rs`'s OnRead lift now reads it
  from there. That lift remains a model-side branch on a provider kind name:
  the knowledge is in the face, but the branch is not. A future fold could
  have the face supply the registration instead.
- `drift.rs` gate-event list (detail and the miette help) renders from
  `install::gate_hook_events()` over GATE_HOOKS. The static `help(...)` attr
  became a `#[help] help: String` field filled at the one construction site.
  Rendered bytes are unchanged.

Not swept: `builtin_lock.rs` tests still spell "supporting-doc" (test
fixtures that read the lock, left alone), and `tests/it/gauntlet.rs:160`
names the events in a comment.
