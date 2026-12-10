# Containment treats any uncompilable gate glob as matching

Shipped as written: is_scope_contained_in_gate (src/graph.rs) now collects the gate
matchers as Option<Vec<_>>, so one uncompilable glob makes the scope contained.

Observed:
- The uncompilable glob is still loud. The skill's `glob-valid.paths` clause reports
  `[abc` at required severity, so containment staying silent hides nothing. The new
  test asserts that finding as its vacuity pin.
- graph.rs:882 calls uncontained(&gate, &scope) with the arguments reversed, for the
  reverse direction. There an uncompilable *scope* glob now takes the same leniency.
  That is consistent with the posture, but no test pins it.
- I did not fold the three homes of the leniency (here, dead_registration ~:1654,
  telemetry.rs ~:446). Each is a one-line any/all over compile_glob. A shared helper
  would not land net-negative.
