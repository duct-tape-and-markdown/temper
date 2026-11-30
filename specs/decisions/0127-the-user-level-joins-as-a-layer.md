# 0127 — the user level joins as a layer

- **Date:** 2026-11-30 · **Status:** accepted

## Context

0030 named the user slot (`~/.claude`) and reserved it, "ungoverned today".
It also carried one precedence stack for every kind (user < project < local <
invocation), cited from the settings page. 0106 collapsed user scope to a
coverage note. Two facts moved:
- the user level is now a temper program with its own lock (dotclaude, live
  on three machines);
- the two scopes mostly co-reside in a session rather than override each
  other.

On 2026-11-30 a project rule's "design session argues the design" section
turned out to duplicate the user posture, and was found and cut by hand.

How the scopes compose (code.claude.com/docs, retrieved 2026-11-30):

| Surface | Across user and project | Source |
|---|---|---|
| `CLAUDE.md` | both load, user first | /memory, load order |
| rules | both load, user first; "Neither set overrides the other: if a user rule and a project rule conflict, Claude may follow either one" | /memory, "User-level rules" |
| hooks | merge | /hooks |
| list settings | "combines the lists instead of picking one" | /settings, "Lists merge instead of overriding" |
| scalar settings | project over user | /settings, "Settings precedence" |
| same-name skills | personal over project | /skills, "Resolve skills that share a name" |
| same-name subagents | project over personal | /sub-agents, location priority |

## Decision

- **Composition is cited per kind** on the claude-code face. This corrects
  0030's single stack, which held for settings and was reversed for skills.
- **The user level joins as a layer, through the existing `--layer`** and
  never by default (`authoring.md`, "Layers"). The joined lock's members and
  requirements enter the read side, as 0030 and 0032 already define a joined
  lock as a layer. 0030's bounds hold: a joined layer only adds findings, and
  each is announced.
- **Decidable findings only:**
  - a requirement declared in both scopes;
  - a same-name skill or subagent, with the side that wins under its kind's
    precedence.
- **Domain overlap is review.** `explain` narrates both scopes side by side,
  marked by scope.
- **Temper never writes the user level.** Delivery into `~/.claude` stays
  with source control and the user's own scripts (0034).

## Rejected

- **Install merging shared keys into `~/.claude/settings.json`**
  (portfolio-c9's item 1). That file is machine-local and the runtime writes
  it, so writing it breaks 0034. Rejected, not parked.
- **Joining the user lock by default** (from an environment variable or a
  discovered path). It would make every project verdict depend on the
  machine without saying so.
- **A predicate for overlapping domains.** Matching intent by meaning is
  mining prose (invariant 1).

## Scope bound

John, 2026-11-30: "this capability should fall under existing mechanisms, if
it balloons in scope we should reconsider." Reopen this decision instead of
extending it if building it needs any of:
- a new predicate;
- a new verb;
- a default join;
- a write path outside the committed tree;
- a user-scope locus of its own beyond the joined lock.
