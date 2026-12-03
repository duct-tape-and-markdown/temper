# REQUIREMENT-FILL-COUNTS-EDGES: shipped; two counts the edges fill does not reach yet

Shipped: `coverage::fill_count` is the one count. `coverage::check`, explain's
`requirement:<name>` line and the overview's requirement line all read it.
Under `edges` it adds each resolved field edge whose target node is
`(K, root/K/<name>)` with K in `admissibility::requirement_kinds`. It reads the
target kind, not the field name. The lock's requirement row gains an optional
`fill` column (absent ⇒ satisfiers). The SDK `requirement({ fill })` leaf moved
`src/builtin_lock.toml`, so the example lock's engine stamp moved too.

Not reached (spec section, last two sentences):

- A requirement's *own* `count` clause (`roster::selections` →
  `engine::judge`) still bounds the opt-in satisfier set only. The `edges`
  max-bound test exercises the `requirement` kind's `count` clause, the one
  `coverage::check` judges. If "a max bound counts inherited edges too" also
  governs a per-requirement `count`, the selection algebra needs the edge
  count. That is a design call, not a build guess.
- `explain`'s impact strand (`read.rs` `count_satisfiers`, "sole satisfier")
  still counts satisfiers. Under `edges`, removing the sole satisfier need not
  leave the requirement unfilled.
- `satisfiers_of`'s doc claims agreement with `coverage::check`. Under `edges`
  it is the satisfier list, not the count.
