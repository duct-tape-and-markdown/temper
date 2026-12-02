# VOCAB-FACT-SOURCE-UNVERIFIED shipped: the marker is a `sourced` leaf

Re-landed e1f18438's diff with the two judged titles retitled to this
entry's lowercase lines. Nothing else changed.

Shape: `FactInit.source: Words | Unverified`, where `Unverified` is
`{ unverified: Words }` (an exported type from `patterns`). `factOf` writes a
new `sourced` leaf, `"cited"` or `"unverified"`, on every fact, and the words
go to `source`. The shipped clause is `deny("sourced", ["unverified"])` at
advisory, mirroring the invariant's `held` deny, so the finding id is
`fact.deny.sourced`. It renders as `**Source:** unverified — <missing>`.

What I observed:
- Every fact lock row gains `sourced = "cited"`. The dogfood declares no
  fact, so nothing re-emits here, but an adopter's lock changes. The release
  cut owes a migration note: a source that begins `UNVERIFIED` now reads as
  cited, so adopters should retype it as `{ unverified: ... }`.
- A blank `{ unverified: " " }` refuses with its own message.
- In sdk/test/vocabulary.test.ts, the test titled "the shipped contracts: an
  unheld invariant is advisory…" also asserts the fact clause now, but its
  title still names only the invariant. That's cosmetic, and I left it
  alone so no judged title moved.
