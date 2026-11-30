# 0123 — the field strand judges load conformance

- **Date:** 2026-11-29 · **Status:** accepted

## Context

The tap records what loaded, while `explain`'s field strand only counted it
("evidence narrated, never judged"). Reading this repo's log (641 records,
231 sessions) by hand showed the comparison a reader could make: launch
members appear at launch in 231 of 231 sessions, the `rust` rule loads in 76
sessions after a matching read, and a user-scope `CLAUDE.md` is counted as
the project's memory. The author's question is "why didn't my rule apply",
and nothing answered it. A blind review (2026-11-29, no docs reachable, so
its runtime claims are UNVERIFIED) reshaped the first draft.

## Decision

- **The field strand judges load conformance** (`contract.md`, "Read
  verbs"). A load condition is an implication. Its trigger (a file read, a
  session start) is the agent's doing, and its load is the harness's. The
  strand judges the load given the trigger, reports the trigger as
  coverage, and calls a member with no observed trigger unexercised, never
  failing.
- **The judgment never enters `check`.** `check` is hermetic: same tree,
  same verdict on any machine. A trace is per-machine and history-dependent.
  Invariant 2 stands. The trace is the telemetry verifier's evidence, and
  this decision gives that verifier a reader.
- **A negative verdict needs proof the tap was live.** A session whose
  record opens with a launch load proves it at launch, so a launch member
  missing from such a session is a finding. A path rule's missing load
  needs the reads themselves recorded, so it waits.
- **A load the declared condition doesn't admit is about the provider
  face.** The face's load model is a cited fact, and the runtime
  contradicted it. The author can't fix it.

## Rejected

- **Amending invariant 2 so trace verdicts share `check`'s.** This was the
  first draft. It blurs the guarantee that makes `check` trustworthy, and
  the verifier slot already holds the trace.
- **Judging skill triggering.** Whether a skill's moment came and whether
  to invoke it are one model choice. That's the agent's behavior. A probe
  can force `/skill` and test the load, never the description.
- **Probe sessions as part of this decision.** They would only supply
  triggers for members the field never exercised, never judge outputs.
  Reopen them when coverage shows members that real use never reaches.

## Deferred

These are record fields the strand will want, each resting on a fact to cite
or probe first:
- a tool-read event, so a path rule's missing load can be judged;
- a hash of the loaded bytes, tying a load to the locked revision;
- the Claude Code version, if the payload carries it (UNVERIFIED).
