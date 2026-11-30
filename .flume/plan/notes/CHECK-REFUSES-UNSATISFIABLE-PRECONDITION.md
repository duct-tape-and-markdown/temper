# Precondition satisfiability ships at check only; emit never reaches it

`admissibility::precondition_admissibility` (called from `gate::gate` beside
`satisfies_label_admissibility`) judges each `[[declaration.area]]` row with a
`precondition` against the composed `skill` and `agent` members:
`precondition.admissibility` (error) for `disable-model-invocation: true` and
for an agent that reaches a guarded file tool (`install::GUARD_MATCHER`, now
`pub(crate)`) but whose `tools` omit `Skill` or `disallowedTools` include it;
`precondition.reach` (warn) when the skill's `paths` gate does not contain the
area, via `graph::uncontained` (now `pub(crate)`), the same witness
`trigger-agrees` uses.

The entry note says "emit refuses where check refuses admissibility; build
confirms the emit path reaches the judge". It does not: `drift::emit_program`
runs no gate judge at all (no admissibility judge is reached from emit today).
The only emit-time refusal is the SDK's own in `sdk/src/playbook.ts`
(precondition on a user-only playbook), which covers the first case for a
playbook-built skill only. Agent-tool and reach cases are check-only. Whether
emit should run the admissibility tier is a design question for plan; 0124
says "refuses at emit".

Judging choices plan may want pinned in the spec: an agent that can call no
Write/Edit/MultiEdit is not "gated" and owes no `Skill`; `Skill(<name>)`
entries count only when they name this skill; `disallowedTools: Edit(x)` does
not remove Edit. The main agent's `permissions.deny` on Skill is not judged.
A precondition naming no composed skill is silent here.
