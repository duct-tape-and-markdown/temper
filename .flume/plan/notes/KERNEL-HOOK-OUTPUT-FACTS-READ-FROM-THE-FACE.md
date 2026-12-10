# Hook-output facts moved to the face

Shipped as a move: builtin_kind now carries ADDITIONAL_CONTEXT_CAP, the
envelope keys (HOOK_SPECIFIC_OUTPUT_KEY, HOOK_EVENT_NAME_KEY,
ADDITIONAL_CONTEXT_KEY) and the PostToolUse decision pair (DECISION_KEY,
REASON_KEY, BLOCK_DECISION), each cited. reporter.rs and deliver.rs spell none.

Observations:
- reporter keeps `pub use crate::builtin_kind::ADDITIONAL_CONTEXT_CAP;` only
  because tests/it/session_start.rs imports `temper::reporter::ADDITIONAL_CONTEXT_CAP`,
  and the acceptance asked for tests to stay unchanged. A later fold can point
  that import at `temper::builtin_kind` and drop the re-export.
- I also moved `"block"` (the decision value) to the face as BLOCK_DECISION. It
  is a provider literal of the same kind, even though the entry named only keys.
- Doc prose in reporter.rs still names the keys in backticks. That is narration
  of the format, not a literal the code depends on, so it stays.
