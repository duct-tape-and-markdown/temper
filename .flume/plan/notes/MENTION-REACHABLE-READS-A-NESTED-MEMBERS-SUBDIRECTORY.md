# mention-reachable reads a nested member's subdirectory

Shipped as written. graph::mention_reachable now takes the kind registrations
and Placements.homes, both already built in gate.rs before the call.

- Target side: a target homed below the root whose gate_field is its kind's
  paths-listing field is gated by `<home>/**` alone. Any other homed target's
  globs are prefixed with its home.
- Source side: a homed source's scope globs are prefixed with its home.

Observations for plan:

- Narrowing a rule's scope beneath a nested skill's subdirectory (for example
  `apps/web/src/**` against a skill homed at `apps/web`) now draws trigger-agrees,
  because the skill is listed across all of `apps/web/**`. That follows from the
  ruling, but the advisory's guidance tells the author to widen the scope or
  narrow the skill's paths, and a nested skill's paths gate nothing. The guidance
  text may want a nested-aware variant. The test uses an equal scope so both
  halves stay silent.
- A nested target with no listing channel on gate_field (for example a nested
  rule as a mention target) is still gated only by its prefixed globs. A nested
  rule with no paths, which loads on a read beneath its home, reads as ungated
  here. Nothing in the spec rules on rule-as-target, so I left it alone.
