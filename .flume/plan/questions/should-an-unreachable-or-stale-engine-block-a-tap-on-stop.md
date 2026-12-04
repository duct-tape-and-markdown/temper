# Should an unreachable or stale engine block a tap hook on Stop and UserPromptSubmit?

specs/distribution.md, "The placements and their enforcement modes" (the
fail-loud paragraph) has every hook that cannot reach its engine, or whose
engine is older than the lock, exit 2. The tap renders its command through the
same code (`render_gate_command`, src/install.rs), so a tap on `Stop` or
`UserPromptSubmit` exits 2 there. On those events exit 2 blocks: it refuses the
stop (the agent continues) or erases the prompt (code.claude.com/docs/en/hooks,
"Exit code 2 behavior", retrieved 2026-11-27, as the paragraph cites).

The missing-binary branch already behaved this way before the stale-engine
check (feaa8d22), so nothing new is unspecified; the question is whether the
spec means it for an observational hook. Both fit the text: (a) every hook
fails loud by exit 2, tap included; (b) a tap fails loud without blocking (a
non-blocking error, or exit 2 only on events where it does not block), since
a tap that blocks Stop on a stale engine can hold the agent in a stop loop.

Recommendation: (b). A tap records and never judges; refusing a stop over a
recording failure makes the observer the gate. Answering it is a `specs:`
edit to that paragraph.
