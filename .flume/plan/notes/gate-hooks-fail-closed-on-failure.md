# Guard rows fail closed: onFailure "block" shipped

- Render home: `install::render_gate_handler` writes a gate handler's
  `command` and, per `GateVerb::on_failure`, the guard's `onFailure:
  "block"`; `drift::gate_rendered_fields` calls it. 0124's precondition
  guard should take its failure policy from the same `on_failure` seam
  rather than a second literal.
- Stale reading: `handler_rendering` demotes a handler running today's
  command without its verb's `onFailure` to `GateRendering::Retired`, so
  the existing retired path reports it (emit remedy) and the represented
  re-run converges it. The retired clause now says "retired rendering of
  the gate hook" (was "...gate command"), since the command may be current.
- A verb owing no policy (SessionStart, tap) reads its command alone, so an
  unrepresented SessionStart carrying a stray `onFailure` is not demoted.
- `examples/base-harness` re-emitted (settings.json + lock).
- Not done here (outside build's writable paths): the dogfood
  `.claude/settings.json` + `.temper/lock.toml` re-emit. Until a human
  `chore(harness):` re-emit lands, check on this repo reports both guard
  rows stale.
- This worktree has no `.temper/node_modules`, so the dogfood PostToolUse
  guard blocked every Bash call's result with the install hint — working as
  designed, noisy for build ticks.
