---
# temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file.
paths: ["**/.claude/rules/**/*.md","**/.claude/skills/*/*.md","**/.claude/skills/*/SKILL.md","**/AGENTS.md","**/CLAUDE.md",".claude/settings.json",".temper/**","docs/decisions/*.md","docs/decisions/superseded/*.md","docs/flows/*.md","docs/glossary.md","docs/systems/*.md"]
---
# This harness

This file belongs to the temper harness: `.temper/` holds the program that declares it,
and the other files this rule loads on are the members that program emits. Change a
projection through the module or prose file that owns it, then run `temper emit`;
a direct edit is drift that `check` and `guard` report.

Before adding to, restructuring, or changing this harness, use the `harness-map` skill: its map is the contract in force here, and it routes to one topic per pattern, requirement and kind.
