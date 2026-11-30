# Launch conformance judges sessions whose launch loads lie outside the project

Found 2026-11-30 on the dogfood right after FIELD-STRAND-JUDGES-LAUNCH-AND-ON-DEMAND-LOADS (74d4c5ee). `temper explain collaboration` reads "judged in the 230 sessions whose record opens with a launch load — loaded in 13 of 230", followed by 217 per-session findings. `collaboration` loaded in every one of those sessions. 569 of the log's records are flume-worktree loads written with absolute paths before TAP-RELATIVIZES-AGAINST-A-CANONICAL-ROOT. TAP-JOIN-REFUSES-OFF-TREE-LOADS correctly joins them to no member, but liveness still counts their sessions as opening with a launch load. The member side and the liveness side read different record sets, so every such session yields a false finding.

`contract.md`, "Read verbs": a launch member is judged "in every session whose record opens with a launch load, the one session the record proves the tap was live for". The tap's liveness is liveness for this project. A session whose launch loads all lie outside the project root proves nothing about this tree. Treat it like the off-tree records it consists of: out of the denominator, and counted out loud.

Acceptance:
- **new:** a session whose `session_start` records all name paths outside the project root leaves the launch denominator, and the narration counts such sessions in one line;
- **new:** a launch member's narration lists at most a few missing sessions by id, then the count, so a large miss reads as one finding, not hundreds of lines;
- **kept:** a session with one in-project launch load that lacks the member is still a finding.
