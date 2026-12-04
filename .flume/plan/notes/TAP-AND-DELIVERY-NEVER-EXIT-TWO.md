# TAP-AND-DELIVERY-NEVER-EXIT-TWO: shipped; no retired-rendering entry needed

- The entry asked that the 0.0.35 exit-2 tap/deliver bytes join
  `retired_gate_renderings`. They don't, because nothing would read them:
  `gate_rendering` recognizes a command only for the `GATE_HOOKS` verbs
  (SessionStart, Guard). Tap and delivery handlers are always re-rendered
  from the program by emit (`drift.rs` `tap_rendered_handlers` and
  `gate_rendered_fields`), so a re-run's emit converges them. The test
  `a_re_run_converges_an_exit_2_tap_or_delivery_rendering_to_the_current_one`
  pins this by seating the exit-2 delivery bytes as an older emit would have
  left them, lock hashes included.
- Observer failure exits 1: a missing binary prints the install hint, and any
  engine failure folds to 1, since clap's usage error on an unknown verb is
  itself exit 2. The engine's own status is not passed through for observers.
- The dogfood's `.claude/settings.json` still carries the exit-2 renderings:
  `emit .temper --dry-run` reports 1 emitted. A human `chore(harness):`
  re-emit picks it up, and the hooks will only feel it after a cut.
- Test helper `seat_older_emit` (tests/it/install.rs) now dedups lock
  rehashes. Two events holding byte-identical groups (InstructionsLoaded
  and PostCompact delivery) share one hash.
