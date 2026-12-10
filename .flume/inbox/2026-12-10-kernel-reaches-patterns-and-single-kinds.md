# The kernel reaches a pattern and names single kinds; the one-way dependency rule has no holder (session audit)

Observed on main at 7f33e132, during an interactive audit against the
declared-program playbook. The engineering standard's "Dependencies run one
way" rule (kernel reads the face only through its tables, never reaches a
pattern) is held by nothing, and the tree breaks it at these sites:

Kernel reaching a pattern:
- sdk/src/declarations.ts:61 imports `playbookArea` from playbook.ts to
  build the lock's area rows. The playbook can carry its area on the rule
  member it produces, which the lowering reads as member data.
- src/check.rs:356 `declared_temper_skill` and src/install.rs:4305 find the
  reference skill by `REFERENCE_SKILL_NAME` / `PATTERNS_REFERENCE_NAME`.

Kernel naming one kind or one Claude Code path instead of walking the tables:
- src/kind.rs:1526 `member_home` has `.claude/`, `rules/` and `skills/`
  folding built in.
- src/kind.rs:837 special-cases `supporting-doc`'s registration.
- src/deliver.rs:103 and :115 branch on the Grep and Bash tool identities.
- src/gate.rs:1743 folds supporting-doc coverage by kind name.
- src/admissibility.rs:1160 reads skill and agent fields by name for the
  precondition check. This one may be the right depth: the precondition is
  defined over a skill. If so, it says so at the site.
- sdk/src/assembly.ts, emit.ts and declarations.ts import named values from
  builtins.ts (skill, command, requirement, gateHookTool). Part of this is
  that builtins.ts holds temper's own kinds (requirement, tool, dial) beside
  Claude Code's, so the kernel imports the face to reach its own kinds.

What would hold it: a ratchet pin, i.e. a test that lists today's
offending sites and fails when one is added and when a listed site is
gone but still listed. That lets the folds land one at a time, each
shrinking the list. A count of `builtin_kind::<NAME>` comparisons and
pattern imports outside the face and pattern modules is decidable.

Who it serves: the build agent changing temper. A build that fills a
ruling's silence puts one layer's logic into another's generic path with
every gate green (temper 0.0.31, operate-flume-loop's note). The rule only
catches that if something reads for it.
