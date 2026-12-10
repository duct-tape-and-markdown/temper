# The SDK face names the `.claude` root once

`sdk/src/builtins.ts` exports `CLAUDE_ROOT`, mirroring `src/builtin_kind.rs`. The five
`root: ".claude"` loci read it, and so do playbook's nested-placement guard and its
refusal message. After the change, `".claude"` appears as a bare literal only at that one
declaration.

Observed, not taken: the face still spells `.claude/` inside composite strings. These are
the globs `**/.claude/skills/*/SKILL.md`, `**/.claude/rules/**/*.md` and
`**/.claude/output-styles/*.md`, the roots `.claude/commands` and `.claude/agents`, memory's
`absent` list (`.claude/CLAUDE.md`), and the memory exclusion lists (`.claude/agents`, ...).
All of them sit inside the face, so the dependency rule doesn't cover them. If plan wants a
single spelling there too, that is a separate fold: the globs would become template strings
over `CLAUDE_ROOT`.

`prettier --check` flags builtins.ts and playbook.ts on the base already. It is not a gate.
