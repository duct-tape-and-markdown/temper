# Tap records the agent id and a compaction

Shipped. Observations for plan:

- The compaction binds `PostCompact` (matcher `.*`, identity = `trigger`,
  `manual`/`auto`), cited from code.claude.com/docs/en/hooks retrieved
  2026-11-30. Rejected: `PreCompact`, which fires before a compaction that
  another hook can still block (exit 2), so it can record one that never
  happened. Rejected: `SessionStart` source `compact`, which shares its event
  with every session start and carries no trigger. The PostCompact payload
  shape came from a fetched page summary, not verbatim. Neither it nor a
  subagent-side compaction has been probed headless. A precondition guard
  that resets evidence on the marker should probe both once.
- The docs state no presence condition for `agent_id`. "Absent for the main
  agent" rests on the 0124 probe (2.1.332). The docs also say `agent_id`
  names an in-process teammate. A teammate's records would therefore scope
  like a subagent's, which nothing in the corpus rules on yet.
- `Compaction` joins the documented event names, so a telemetry verifier
  may now declare it. It names no member: the field and requirement strands
  skip it in the join, and it never counts as an off-root load.
- `TAP_RECORD_VERSION` stays 2. `agent` is an optional field and reads
  clean on old lines. A pre-change binary would fail on a `compaction` line
  at v2 (LogParse). That is acceptable under lockstep, but a downgrade
  trips on it.
