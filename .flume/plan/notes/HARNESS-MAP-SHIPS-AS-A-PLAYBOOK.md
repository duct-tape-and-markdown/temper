# The harness map ships as a playbook; the dogfood owes its adoption

- `reference()` now returns a `Playbook` (`rule`, `skill`, `topics: []`, `members`), so
  `members: [reference()]` no longer typechecks. `.temper/harness.ts:95` (the dogfood,
  outside build's writable paths) still spells it that way: the next `temper emit` here
  refuses at typecheck until a human `chore(harness):` spreads `...reference().members`
  and commits the new `.claude/rules/harness-map.md`. No gate runs the dogfood program,
  so nothing red today. The precondition on this playbook (0124) waits on that too.
- The rule's paths derive at emit (`withReference`): `.temper/**` plus every committed
  kind's locus glob over the roster *after* the skill's topics join it, so topic files
  are covered. They grow with kinds, never documents. Sources glob is `.temper/**`, the
  same convention the SDK counsel rule uses; a program living elsewhere is uncovered.
- The reference is not `recordPattern`ed, so the map does not index itself as a
  pattern; `withReference` copies members, which would drop provenance. Not owed by
  the spec, so left alone.
- `Playbook` is now root-exported (types-only) because the root exports `reference`.
- The plugin bundle stays the skill alone; its `SKILL.md` bytes did not move.
- `examples/base-harness` re-emitted: new rule + 10 lock lines.
