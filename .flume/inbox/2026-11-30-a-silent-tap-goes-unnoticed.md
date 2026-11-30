# A tap that stops recording a population goes unnoticed

From 2026-09-23 to 2026-11-30, no flume tick session reached `.temper/tap.jsonl`: tick worktrees lacked `.temper/node_modules`, so every tap hook failed at `command -v`. Load conformance counts only the sessions it sees, and `pipeline.md`, "Telemetry", has the reader state an absence "where the lock declares tap registrations", but only for an empty log. A log that keeps growing from one population while another stops is never stated, so the gap ran two months.

Acceptance:
- **new:** `explain` with no target (0125's overview) reports the tap's freshness per population: the main checkout's sessions and the linked worktrees' sessions, each with its last record's age. A population silent past a declared window reads as a finding in the narration, never a gate;
- **kept:** the tap stays advisory, and nothing here enters `check`'s exit code.
