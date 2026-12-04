# Stale-engine hooks name the install: shipped, three observations

Shipped as the entry names it: the check is in `render_gate_command`
(src/install.rs). Today's 0.0.34 rendering joins `retired_gate_renderings`,
and `examples/base-harness` is re-emitted with it.

- The dogfood's `.claude/settings.json` was not re-emitted (that is a
  session's job). Until it is, `temper check` here reports the gate hooks
  stale (retired rendering), and the dry-run emit gate reports
  `emitted settings`.
- The check reads the lock at `.temper/lock.toml`, the same fixed
  workspace `INSTALL_HINT` already names. `emit` itself can project from a
  workspace with another name (`RunnerTools::workspace`), and a hook there
  finds no lock and passes the engine's own failure through. That matches
  the hint's existing reach and is not a new gap. If it matters, the fix is
  to thread the workspace into the renderer for the hint and the lock
  together.
- The comparison uses release lines: `-V` (no commit) against the lock
  stamp minus its `+unreleased...` metadata. Two unreleased builds of one
  line that disagree on built-ins pass through to the engine's own stamp
  error, which is the engine's job to word.
- The tap renders through the same code, so a stale engine under a tap on
  `Stop` or `UserPromptSubmit` now exits 2. That exit blocks on those
  events. The missing-binary branch already did the same before this
  change, and the spec names tap hooks, but someone should read whether a
  blocking tap on those events is what they want.
