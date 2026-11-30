# 0126 — the routing rule names the temper command

- **Date:** 2026-11-30 · **Status:** accepted

## Context

0125 made the `temper` skill product text, the same in every harness, with an
allow rule for `temper explain`. On the dogfood, `temper` isn't on PATH: the
engine is `./.temper/node_modules/.bin/temper`, the tool member every gate
hook runs. So the skill's first command fails, and `Bash(temper explain *)`
never matches the command that works. The same holds for any adopter with
temper as a dependency. Plan raised the question
(`what-command-does-the-explain-allow-name`).

## Decision

- **The routing rule carries the command** (`distribution.md`, "What ships",
  3). The rule is already rendered per harness (its paths). It names the
  harness's temper command: the tool member the gate hooks run. The skill
  stays product text and says to run temper as the rule names it.
- **The allow names that same command's `explain`.** Emit refuses when the
  gate hooks run different tool members.
- **No settings member, no allow.** A query then prompts.

## Rejected

- **The skill renders the command.** It breaks 0125's sameness and the
  bundle's byte-identity, to carry one fact the per-harness rule already
  can.
- **Synthesizing a settings member to hold the allow** (plan's lean). It
  writes configuration a harness didn't declare. A prompted query is a loud,
  one-step cost.

The objection kept: a session that loads the skill by description, without
touching a harness path, never sees the rule, so it runs bare `temper` and
fails. That failure is loud, and the rule loads on the first harness read.
