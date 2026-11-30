# Field strand judges launch and on-demand loads

Shipped in src/telemetry.rs `conformance`, fed by `read::member_load_moments`
(gate::member_load_moment per member over its kind's channels and placement).
`read::explain` gained a `load_moments` argument; check never reads it.

Calls the next entry (FIELD-STRAND-FLAGS-LOADS-THE-FACE-DOES-NOT-ADMIT) should know:
- A launch member counts as loaded in a live session if any InstructionsLoaded naming
  it appears there, whatever its reason. A launch member loaded with a lazy reason is
  the face disagreeing with the runtime, which is that entry's finding, not this one.
- An on-demand trigger is either an InstructionsLoaded with a trigger_path, or a
  SkillInvoked / UserPromptExpansion naming the member. An on-demand load with no
  trigger_path (e.g. reason session_start) is counted but not judged; it is also
  that entry's case.
- A member whose kind registers no channel gets no moment and no judgment, though
  the load strand calls such a member "loaded unconditionally". If the spec means
  those to be launch members, that is a plan ruling to make.
