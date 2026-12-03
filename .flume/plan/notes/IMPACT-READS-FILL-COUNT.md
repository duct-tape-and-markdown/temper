# impact reads the fill count

Shipped: `left_unfilled` (src/read.rs) names a requirement when
`coverage::fill_count` with the member removed is zero and the full count is
not. Removing a member also removes its embedded nodes: every node whose id
starts with `address_of(kind, id)/`, along with their opt-ins and the edges
they draw. `count_satisfiers` is retired.

Observed:
- The strand's wording is still satisfier-shaped: "it is the only member
  filling them" and "every requirement it fills has another satisfier". Under
  `edges`, the reason may be an edge rather than a satisfier. The default fill
  output is unchanged, so I left the text alone. A wording pass could name
  edges when `fill = edges`.
- Cost: candidates now span the whole roster, not just the member's own
  `satisfies`, because under `edges` a member can strand a requirement it
  never names. That is two `fill_count` passes per roster requirement for
  each `explain <member>`, so R×N. It is fine at today's roster sizes. If a
  cost pin ever covers `explain`, hoist the edge-target index.
- `requirement_detail`'s "rests on a single satisfier" line still reads the
  opt-in set (`satisfiers_of`), not the fill count. Under `edges`, a required
  requirement with one satisfier plus edges reaching it still says removing
  the satisfier fails the gate. That is the same defect in the reverse
  strand, and it was out of this entry's scope.
