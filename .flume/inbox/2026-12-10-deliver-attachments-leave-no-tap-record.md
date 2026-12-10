# A rule `temper deliver` attaches leaves no tap record

Observed on main at abcdca7a, reading the 2026-12-10 loop run.

`.temper/tap.jsonl` records each `instructions_loaded` the runtime reports.
`temper deliver` (src/deliver.rs, `attach`) attaches a path-scoped rule after
a `Bash` or `Grep` touch the runtime did not load for. It writes only to the
session's held store (`store_path`, `$TMPDIR/temper-deliver-<session>.json`)
and to the hook's `additionalContext`. No tap record says it attached a rule.

What that hides: reach. `specs/builtins.md` (the rule kind) says a reach
judgment over a path gate cannot see reads made any other way, and
`specs/distribution.md` ("Per shell touch") makes deliver the answer to
those reads. The tap is the record a reader judges reach from, and it shows
only half of what reached the agent.

Measured today by subtracting the tap's loads from each held store, over 50
sessions with both: deliver attached temper.md in 33, temper-sdk.md 26,
rust.md 17, engineering.md 15, design.md 14, sdk.md 12,
temper-guidance-rule.md 10, release.md 9, public-prose.md 5. That's about
12k characters per session. The subtraction works only while the held
stores survive in the temp directory, and it assumes the tap saw every
native load.

A deliver attachment has the same shape as an `instructions_loaded`: a rule
reached a context, keyed by session and agent. The spec doesn't say whether
the tap records it as that event, as an event of its own, or not at all.
