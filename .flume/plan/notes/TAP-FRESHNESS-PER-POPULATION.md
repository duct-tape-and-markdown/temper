# Tap freshness per population

Shipped. `TapRecord` gains `population` (`primary` / `linked_worktree`), stamped at
`tap::append` by `tap::locate`, the same git read that homes the log, so the two
cannot disagree. `TAP_RECORD_VERSION` is now 3: v2 records lack the field and are
counted as older-version records and as "carry no population" in the freshness
block. `telemetry::freshness` is the one renderer. The overview, the member field
strand and the requirement field strand all end with it.

Observations:
- "The lock declares tap registrations" is still judged by a roster telemetry
  verifier (`read::declares_telemetry`), not by the lock's tap hook rows. A
  harness that wires taps with no telemetry requirement gets its absence stated
  without the declared-wiring clause. The spec says "lock declares tap
  registrations", so a future entry could read the registration rows instead.
- The age reads the wall clock inside `read::explain` and `explain_target`
  (`SystemTime::now()`), and `telemetry::freshness` takes `now` as a parameter.
  `read::explain` has no clock parameter because threading one would have touched
  ~15 test call sites. `telemetry::field` now carries an
  `allow(clippy::too_many_arguments)`.
- Timestamps are parsed by a hand-rolled `epoch_secs` (days_from_civil), mirroring
  the tap's own hand-rolled writer. If a date crate is ever sanctioned, both go.
