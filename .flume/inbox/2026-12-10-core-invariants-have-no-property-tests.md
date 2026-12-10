# temper's core invariants are properties, and nothing tests them as properties

temper's central promises are claims about every input, not one input:

- `emit` is byte-reproducible (intent, invariant 3).
- No read or lowering represents less than it was given: every authored
  span reaches a row, a projection, or a finding (intent, invariant 6).
- A writer and its reader agree (the engineering posture, "A seam gate
  reads what the real writer wrote").

Each is held today by example tests: snapshots, the gauntlet, and a
reader test for each consumed key over one malformed value. An example
test covers only the edge cases someone thought to write. The posture's
own history shows the silent-drop class reaching the field past those
tests ("Three field incidents in one week were the same silence"; the
first consumer harvest's partial enumerations).

Checked on main at f03107c1: no property-testing crate in `Cargo.toml`, and
none in `sdk/package.json`. Adding one widens the sanctioned set, which
the posture ("Libraries before hand-rolls") makes a human call proposed
through this inbox. `proptest` is the common Rust crate for this. The
candidates are generated harness trees: emit twice and compare bytes,
read every generated span back, and round-trip writer rows through the
real reader.

Prompted by Geoffrey Huntley's 2026-11-12 talk
(https://ghuntley.com/answer/, "property-based testing"): unit tests
"only test what you specify, so edge cases slip through".
