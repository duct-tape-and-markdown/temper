<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# The gate hooks

## Members

- `hook:SessionStart`: the advisory report at session start — its kind in [kind-hook.md](kind-hook.md).
- `hook:PreToolUse:Write|Edit|MultiEdit`: the guard over every file write — its kind in [kind-hook.md](kind-hook.md).
- `hook:PostToolUse:Bash`: the guard's shell edge, judging the tree a `Bash` call left — its kind in [kind-hook.md](kind-hook.md).
