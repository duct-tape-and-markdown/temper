# 0124 — a playbook may require its skill before acting

- **Date:** 2026-11-30 · **Status:** accepted

## Context

A playbook's skill loads when the agent judges a request matches its
description. That's the agent's choice, which load conformance (0123) can
count but never judge. This repo's log shows the `engineering` skill never
invoked since it landed. John's strongest enforcement in another tool refuses
an action until a skill-use hook has fired in the session. temper has both
halves: the tap records skill invocations, and `guard` blocks on
`PreToolUse` with exit 2.

Probes, Claude Code 2.1.332, 2026-11-30, a headless throwaway project with a
simulated tap on `PostToolUse` (matcher `Skill`) and a logging gate on
`PreToolUse`:
- **A synchronous tap is awaited.** A 3 s tap finished before the next call's
  `PreToolUse` ran.
- **An async tap is not.** With `async: true` and a 20 s tap, the next call
  was gated 3 s after the skill call with no record, and the record never
  landed.
- **A subagent's calls carry the parent's `session_id`**, plus `agent_id` and
  `agent_type`. The main agent's calls carry no `agent_id`.

A blind review against code.claude.com/docs/en/hooks, /skills and
/sub-agents (2026-11-30) reshaped the draft.

## Decision

- **A playbook may attach a precondition: an action on its area requires its
  skill's content in context first.** It is opt-in, for an area whose
  guidance is too large for the playbook's rule and whose mistakes are
  costly, since the rule already arrives on touch with no refusal round trip.
  The guard refuses with exit 2, naming the skill and the remedy: invoke it,
  then retry.
- **Evidence is what put the content in this context:**
  - a Skill tool call;
  - a typed `/skill`, which bypasses `PreToolUse` and fires
    `UserPromptExpansion` (hooks, "UserPromptExpansion");
  - a subagent definition that preloads the skill, which injects it at
    startup with no call (sub-agents, "Preload skills into subagents").
- **Evidence is scoped to one context and one compaction epoch:**
  - same session, and same `agent_id`, or none for the main agent, because a
    subagent doesn't see skills its parent invoked (sub-agents, "What loads
    at startup");
  - a fork inherits its parent's evidence;
  - a compaction resets it, because only the first 5,000 tokens of each skill
    are re-attached and older skills can be dropped (skills, "Skill content
    lifecycle");
  - no time limit otherwise.

  The tap record gains `agent_id`, and the tap records the compaction marker.
- **The tap feeding a precondition is synchronous.** An async one races the
  gate and can lose the record.
- **A precondition's guard fails closed.** It sets `onFailure: "block"`,
  since a `PreToolUse` hook that times out or can't start otherwise lets the
  call through (hooks, "Timeouts"). A tap that isn't recording is its own
  refusal, naming the tap, never "skill not invoked".
- **`check` proves each precondition can be satisfied.** The skill must be
  invocable wherever the gated action can happen. A precondition refuses at
  emit when:
  - its skill sets `disable-model-invocation: true`;
  - a gated agent's `tools` omit `Skill`, or its `disallowedTools` include
    it;
  - the skill's own path gate doesn't reach the action's paths. That last
    test is judged as `trigger-agrees` judges containment, and is advisory.
- **It is a context gate, not a security boundary.** It claims the skill's
  content entered this context, never that it was followed. It gates the
  file tools on the area. A shell redirect or an MCP write tool can still
  reach those paths, and the decision says so rather than claiming
  coverage.
- **It gates only the agent's tool calls**, never temper's CLI, so a person
  at a terminal is never refused.
- **There is one precondition per area.** Chained preconditions turn the
  remedy into a puzzle.
- **First instance:** the `temper` skill's playbook (0125) on the harness's sources
  and projections.

## Rejected

- **Refusing inside the CLI.** It would refuse a person with no session, and
  it would be a second gate beside `guard`.
- **Session-scoped evidence.** A subagent would pass on what only its parent
  saw.
- **Injecting the content instead of refusing.** `PreToolUse`
  `additionalContext` arrives alongside the tool result, after the edit, and
  no hook output invokes a skill (hooks, "PreToolUse decision control").
- **Gating every playbook.** The rule already delivers on touch, so a
  refusal pays only where the rule can't hold the guidance.
- **Gating on more than presence in context** (tests ran, the edit followed
  the topic). That is outcome, which the verifier keeps.

## Probed (2.1.332, 2026-11-30, headless)

- **A resumed session keeps its `session_id`.** `--continue` reran
  `SessionStart` with `source: "resume"` under the same id, and the transcript
  comes back with it, so evidence from before the resume still holds.
- **`/clear` starts a new session** (sessions docs, "`/clear`": "start fresh
  with an empty context", the previous session saved). `SessionStart` reports
  `source: "clear"` (hooks docs, SessionStart input). Not probed: headless has
  no `/clear`. A new id resets evidence, and the docs imply one.
- **Within a parallel batch, the Skill call's record landed first.** One
  assistant message carried a Skill call and a Write call. Claude Code ran the
  Skill call, awaited a 2 s tap, then ran the Write call's `PreToolUse`, which
  saw the record. That's one trial. If an order ever inverts, one retry is the
  accepted cost.
- **A fork is `agent_type: "fork"`**, with its own `agent_id`, in both its tool
  calls' payloads and `SubagentStart`. So the guard tells a fork from a fresh
  subagent by payload alone. A fork inherits the evidence of the context it
  was forked from. Which `agent_id` that is, when a subagent forks, isn't in
  the payload. Inheriting from the main agent covers the probed case, since
  the docs (sub-agents, depth limit) have a fork's own Agent tool error out.
- **Not probed:** a skill's frontmatter hooks as an evidence source. Those
  hooks run in parallel with the guard (hooks, "hook handler fields"), so a
  marker they write races the gate. The tap stays the source.
