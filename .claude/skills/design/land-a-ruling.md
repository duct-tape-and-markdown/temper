<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# Land a ruling

**Done means:** one `specs:` commit carries the ruling in the section it governs, with its why and rejected alternatives in the body.

1. Derive first. Most questions are already answered by the spec, a past
   ruling (`git log` on the section), an invariant or intent: cite what settles it. A question is open
   only when two answers fit every source and nothing ranks them.
2. Hold a position and state the strongest real objection to it, including
   when the proposal is John's or a peer's.
3. List what the design conversation settled. Check each point against the text
   you are about to commit; a point the text omits never ships.
4. Write the ruling into the spec section it governs, in the present tense: the
   rule, the failure it prevents, and any rejected alternative that still
   binds. The story stays out of the spec. A ruling that changes a parked thread updates its ledger entry.
5. Delete the question file in the same commit, between plan ticks (check
   `pnpm flume status` and the loop log for a running plan slice).
6. Run `cargo run -- check .`, commit one ruling as `specs: …` with the why
   and every rejected alternative in the body, and push under the ship lock. Wake
   `plan-derive` so the ruling becomes entries.

**Check:** `cargo run -- check .` is green and the commit touches one spec section's ruling.
