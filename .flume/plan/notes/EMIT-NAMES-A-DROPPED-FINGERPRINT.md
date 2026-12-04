# Emit names a dropped input fingerprint

Shape: `EmitReport` gained a `dropped_inputs: Vec<DroppedInput>` field rather than
a new `EmitOutcome` variant. A dropped input is a lock row, not an artifact outcome,
so it carries no kind/name/source_path triple for `EmitEntry`. That leaves
`EmitOutcome` and install.rs's exhaustive match alone. install.rs renders it through
`render_emit` and needs no edit.

The restore pointer reads only the `path_claims` family (the invariant/playbook
holders), never the root `{ file }` tool claims: the spec names an invariant's
check. It prefers the dropping member's own claim, and otherwise takes any member
that claims the path.

This is the prior reverted attempt, re-landed unchanged: its revert was the red base
(dogfood copy missing claimed holder files), which 793f94b1 fixed. The dogfood lock
was already re-emitted under the path claims (b88c5e6e), so `emit .temper --dry-run`
now reports no drops; the report shows only on a future drop.

The tally line is unchanged. Drops render as extra lines above it, so no existing
snapshot moved.
