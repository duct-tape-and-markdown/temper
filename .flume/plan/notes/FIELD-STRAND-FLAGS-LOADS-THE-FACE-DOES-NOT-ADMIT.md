# Field strand flags loads the face does not admit

Shipped in src/telemetry.rs `provider_face`, fed by `read::member_load_conditions`
(which replaces `member_load_moments`). `read::explain` now takes
`&telemetry::LoadConditions`: a member's moment, the globs its paths-match channels
declare (graph::declared_globs), its kind, and the kind's cite from the `kind`
fact rows (kind_facts_over_floor, so built-ins cite through the floor).

Scope of "not admitted": only the glob condition. Two disagreements:
- a load whose trigger_path none of the member's globs match (an uncompilable glob
  counts as matching, as in dead_registration);
- a session_start load with no trigger_path of a member that declares globs.
Not judged: a placement-held member (on-read-beneath home, an on-demand absence
gate) loaded at session start. Ancestor CLAUDE.md loading depends on the session
cwd, which the record does not carry, so calling that a face finding would not be
true for its reader. If the spec means every on-demand condition, a later entry
needs a cwd column on the tap record first.

Coverage lines still count a non-admitted load as its trigger; the face finding
sits beside them rather than removing the load from coverage.
