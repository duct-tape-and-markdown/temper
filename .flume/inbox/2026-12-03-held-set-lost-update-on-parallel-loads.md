# Parallel InstructionsLoaded hooks lose held-set writes, so deliver re-attaches a held rule

Observed 2026-12-04T01:16Z in flume's build tick f69ab20c (temper 0.0.34),
read by temper from flume's transcript and tap, without modifying either.

- Transcript line 45: Claude Code natively loaded `.claude/rules/platform-facts.md`
  (`nested_memory`). Line 46 shows the same for `.claude/rules/engineering.md`.
- flume's tap: both loads were recorded at `2026-12-04T01:16:22.598658Z`, the
  same microsecond, as two `instructions_loaded` events with
  `reason: path_glob_match`.
- Transcript line 61, 4 s later, with no compaction between them:
  `temper deliver` attached platform-facts.md ("its text follows"), but not
  engineering.md.

This breaks distribution.md, "Per shell touch": deliver never attaches a rule
the agent already holds.

Cause, verified by reading `src/deliver.rs`:
- Claude Code runs one hook process per load, in parallel.
- The `InstructionsLoaded` arm of `deliver` reads the session's held file, adds
  its own rule, and writes the whole file back.
- `write_held` makes each write atomic (a staged file and then a rename), but
  not the read-modify-write sequence.
- So two loads landing together each read the old set, and the last writer
  drops the other writer's rule. Here engineering's write won and
  platform-facts' was lost.
- The doc comment's bound, "at most a rule delivered twice", covers a store
  failure. It does not cover a race, which happens on every multi-rule load
  burst. SessionStart loads 7 to 9 files at once in every tick.

Where the fix belongs: serialize the held file's read-modify-write. One way
is an exclusive lock on the store (`std::fs::File::lock`, stable since
Rust 1.89). Another is an append-only record that the next read folds. A
pin needs parallel `InstructionsLoaded` firings against one session.

## Second instance, temper's own session

The race reproduced in an interactive temper session, abf3f099. After its
compaction, four files reloaded between 2026-12-04T03:27:54.602083Z and
.602209Z: CLAUDE.md, collaboration.md, the user CLAUDE.md and
CLAUDE.local.md. The tap recorded all four. The session's held file
afterwards listed only `CLAUDE.local.md`, the last of the four by timestamp.
