# Does the tap record a rule `temper deliver` attaches, and as what?

specs/model/pipeline.md "Telemetry" bounds the tap to harness events (the
load reason, the triggering path) and calls the record "a fact about what
fired"; specs/distribution.md "Per shell touch" makes `temper deliver` the
reach a native load misses. Today deliver (src/deliver.rs `attach`) writes
only its held store and `additionalContext`, so the tap shows only native
loads, and a reach judgment read from it undercounts (measured 2026-12-10:
~12k chars per session delivered, invisible to the log).

Fork: (a) the deliver hook appends a record of its own kind (rule, session,
agent, touching tool), distinct from `instructions_loaded`; (b) it appends
an `instructions_loaded`-shaped record with a delivery reason; (c) the tap
stays harness-only and the reach reader consults something else, or nothing.

Recommended: (a). A delivery is temper's act, not a harness event, so (b)
writes a record claiming the harness fired what it did not; (c) leaves the
reach reader blind to half of what reached the agent. The ruling is a
sentence in "Telemetry" (what the log carries besides harness events) and
one in "Per shell touch".
