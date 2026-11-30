# 0125 — the CLI is the harness's representation

- **Date:** 2026-11-30 · **Status:** accepted

## Context

0093 emitted the harness reference as a committed skill rendered from the
declarations. Its 2026-11-30 amendment made it a playbook named
`harness-map`. Building it showed a second renderer of the graph `explain`
already walks. Three entries shipped green while the dogfood's map fell short
of their acceptance, and each miss was in that renderer. `explain` meanwhile
stayed thin on kinds (no counsel, no clauses), had no overview, and had no
notion of a pattern. John, 2026-11-30: "the cli surface should be kept up to
date as the primary representation of temper's capabilities"; the generated
skill is "a band-aid fix for that deficiency".

## Decision

- **`explain` is the representation** (`contract.md`, "Read verbs"):
  - with no target, an overview of the harness's kinds, requirements and
    patterns;
  - a kind's counsel and the clauses in force, marked built-in or
    authored;
  - patterns as units;
  - each member's source path.

  It reads the current program, so it is never stale between an edit and
  an emit.
- **The skill is product text** (`distribution.md`, "What ships", 3): the
  method, the anti-patterns, and how to ask `explain`, the same in every
  harness. It is named `temper` again. Its description no longer lists
  domains, and the routing rule and findings are what lead an agent to it.
- **Kept from today:**
  - the playbook shape: a path rule over the harness's sources and
    projections routes to the skill;
  - findings point to the skill;
  - 0124's precondition, with this skill as its first instance;
  - an allow rule for `temper explain`, since it is a read verb.
- **Retired:** the generated kind, requirement and pattern topics, their
  renderer, and 0093's committed representation of the harness.

## Rejected

- **The generated map.** It is a second home for what `explain` knows, and
  it stays stale between an edit and an emit.
- **An MCP server** (`temper mcp`). Every job it would do already has a
  home: the routing rule for always-on guidance, the allow rule for
  prompt-free queries, the Bash tap for evidence. The one exception is
  structured results, which nothing has yet needed. It would make temper a
  resident process in every session, with approval friction, and flume's
  ticks exclude project MCP servers (`--strict-mcp-config`). Parked in the
  ledger. Reopen it when agents are seen not running the CLI, or when the
  multi-harness work needs one integration that reaches every agent.
- **Assembling the map at invocation** (`` !`temper explain` `` in the skill
  body). It is still rejected, as in 0093: a failed command aborts the
  invocation. The agent runs the query itself.

## Consequences

The reviewer no longer reads a contract change as rendered prose in the diff.
The program diff and `explain` serve that reader. The "which domains are
taken" line moves out of the skill's description. `explain` with no target
carries it, and the routing rule loads before any harness edit.
