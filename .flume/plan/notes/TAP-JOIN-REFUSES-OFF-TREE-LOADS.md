# Off-root InstructionsLoaded loads join no member

Shipped. Off-root = an identity still rooted (`has_root`) or climbing via `..`
after read-time relativization; `explain_target` calls the new
`tap::relativize_against(records, harness_root)`, which shares the tap's own
`run_roots`/`relativize_record` (one home for write- and read-time
relativization), so older absolute in-tree records join.

Observed, not taken:
- `requirement_field` now also skips off-root loads but narrates no
  outside-the-project count; the entry named only the member strand. If the
  requirement strand owes the same line, that is a follow-up entry.
- Old absolute records written from a linked worktree, read from the primary,
  stay off-root (they are under the worktree's root, not the primary's). New
  records are written relative, so this only affects pre-fix log lines.
- The stem fallback still folds unmapped *in-tree* paths by basename, so two
  unmapped in-tree files sharing a stem still collide; untouched here.
