# Install leaves the tap log and the workspace's node_modules trackable

Probed 2026-11-28 with temper 0.0.27. `temper install --yes` on a fresh git repo writes no ignore entry for `.temper/node_modules/` or for `.temper/tap.jsonl`, the log `src/tap.rs` (`LOG_FILENAME`) appends to on every hooked event. On the fresh probe, `git status --untracked-files=all` lists 388 files under `.temper/node_modules/`, and `git check-ignore` matches none of them. This repo ignores the log by hand (`.gitignore`, `/.temper/tap.jsonl`). agent-posture's adopter wrote both ignore lines by hand before its first commit. Install supplied neither.

The tap log is per-session runtime output. A committed copy churns on every session and puts one person's hook events in the shared history.

Acceptance:
- **new:** after `install --yes`, `git check-ignore` matches `.temper/tap.jsonl` and `.temper/node_modules/`, through an ignore file install owns (for example `.temper/.gitignore`), never by rewriting the consumer's root `.gitignore`;
- **kept:** a re-run of install converges: it leaves that ignore file unchanged.
