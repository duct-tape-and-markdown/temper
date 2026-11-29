# The tap writes absolute identities when its root arrives relative

Found reading `.temper/tap.jsonl` on 2026-11-29 (temper 0.0.27). Of 641 records, 609 carry an absolute `identity` (`/home/…/repos/temper/CLAUDE.md`). Every record since 2026-10-13 is absolute, and the last relative one was written that day. The emitted tap hook runs `cd "${CLAUDE_PROJECT_DIR:-.}" … && ./.temper/node_modules/.bin/temper tap .`, so `main.rs` passes `workspace_dir = ./.temper`. `append` then relativizes against `workspace_dir.parent()`, which is `.`, and `Path::strip_prefix` of an absolute payload path against `.` fails. `relativize` returns `None` and the absolute path stands. The same holds for `trigger_path` and `parent_path`.

`specs/model/pipeline.md`, "Telemetry": a record is "the member or path the event names". `append`'s own contract is to relativize "against the root the tap ran from". The anchored gate rendering (`adoption.md`, "Install") made the root relative, and nothing noticed, because the reader's stem fallback (see `2026-11-29-tap-join-folds-off-tree-paths-into-members.md`) still joins most absolute paths by basename.

Acceptance:
- **new:** `temper tap .` run from the project root, given an `InstructionsLoaded` payload naming `<abs root>/.claude/rules/x.md`, records `identity` `.claude/rules/x.md`, and `trigger_path` and `parent_path` relativize the same way;
- **kept:** a linked worktree's records relativize against the worktree's own root while the log homes in the primary checkout;
- **kept:** a path outside the root stays absolute.

Resolve the root once, canonically, the way `drift.rs` already canonicalizes both sides, rather than adding a second relativizer.
