# Provider literals read from the face

Shipped as named. The hook event names already had face homes
(`SESSION_START_EVENT` and siblings in `builtin_kind`); reporter.rs and
bundle.rs now read them. Two new face tables: `PATH_RULE_TOOLS`
(`["Read", "Edit"]`, read by `read.rs::path_rule`) and
`CLAUDE_DIR_REMEDIES` (path → cited remedy, which `coverage_note::cited_remedy`
walks). The remedy is a table rather than a single constant, so the kernel walks
face data and never compares against one path. In the SDK, `SHELL_MATCHER` moved
into `builtins.ts` beside `GUARD_MATCHER`/`DELIVERY_MATCHER`.

Observed: test modules in reporter.rs and bundle.rs still spell
"SessionStart"/"PreToolUse" in their assertions. That is deliberate: the
assertions pin the wire bytes independently of the constant. `cargo doc
--document-private-items` prints pre-existing private-link warnings in
admissibility.rs. They are not fatal and not from this tick.
