# Guard enforces a playbook precondition

Shipped: `precondition_decision` (src/install.rs) runs beside `area_decision`,
fed by `tap::skill_evidence` over the log. Judging choices plan may want
pinned in the spec:

- "Tap not recording" means the log holds no record from this session. A
  session whose very first tool call is an area edit reads the same, so the
  refusal names the tap and adds "if placed, invoke the skill and retry". The
  alternative was a lock-side test (a telemetry verifier over `SkillInvoked`):
  deterministic, but it says "declared", not "recording". `check` could own
  that half as an admissibility finding: a precondition with no tap declared
  over `SkillInvoked`/`Compaction`. Nothing judges it today.
- A fork reads main-agent records as its own, compactions included. A main
  compaction after the fork therefore resets the fork too, which is stricter
  than its real context. It fails closed.
- Preload resolves `agent_type` to the lock's `agent` member by name and reads
  `skills` off its projection. It is evidence from the context's start, which
  the subagent's own compaction resets. An agent not emit-owned preloads
  nothing.
- Skill identity matches when `address_of("skill", invoked) == precondition`.
  A nested skill's Skill-tool name is unprobed, so nested preconditions may
  never match. A typed command strips a leading `/`; the docs don't say
  whether `command_name` carries one.
- A log read error refuses (fail closed) and names the log.
