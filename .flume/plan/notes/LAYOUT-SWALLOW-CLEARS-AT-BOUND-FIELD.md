# LAYOUT-SWALLOW-CLEARS-AT-BOUND-FIELD

Shipped as named: a field binding its heading clears the pending swallow in
`Layout::read`, and the SwallowedHeading docs and the `swallowed` comment now
name only collections as consumers and starved slots.

Observed: the guard hook reports `root.fresh` on `src/drift.rs` (input of
`skill:engineering/supporting-doc/shared-concept`) on every tool call. That
staleness predates this tick, and a build tick can't write `.temper/`. The
dogfood needs a re-emit plus a re-check of that doc's claims.
