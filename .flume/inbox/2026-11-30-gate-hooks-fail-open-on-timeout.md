# A gate hook that times out or can't start lets the tool call through

From the hooks docs (code.claude.com/docs/en/hooks, retrieved 2026-11-30): "On `PreToolUse`, a timed-out `command` … hook doesn't block the tool call, except for hooks whose failure blocks the action… To block the call when the hook times out, set `onFailure: "block"`." A hook that can't start, or prints invalid JSON, is also a non-blocking error unless `onFailure` is `"block"`. That field requires Claude Code v2.1.295 or later. temper renders its gate hooks (guard) with no `onFailure`, so a hung or unstartable guard fails open.

`specs/distribution.md`'s fail-loud invariant says a gate that cannot reach the engine blocks (exit 2), and 0121 covered the missing binary, the missing platform package and a signal. A timeout and a failure to start are the same class reaching Claude Code by a path that exit 2 can't cover.

Acceptance:
- **new:** every rendered gate hook (guard, and any precondition guard per 0124) carries `onFailure: "block"`;
- **new:** `check` reports a represented gate hook missing it as stale, with `emit` as the remedy, and install's re-run converges it;
- **kept:** the tap and the session-start reporter stay non-blocking. They are advisory, and a failed tap must never stop work.

Cite the hooks page at the render site. The field's minimum Claude Code version is a fact the provider face carries.
