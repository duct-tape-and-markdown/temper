# Does a requirement's own `count` clause count edges under `fill: "edges"`?

`specs/model/contract.md`, "requirement — a shipped kind, not a primitive",
says a requirement's clauses are attached "over its opt-in selection". It
also says that under `edges` "a max bound counts inherited edges too", and
that "`check` and `explain` read the one count".

Code (b9775c0d): `coverage::fill_count` counts edges, and `coverage::check`
reads it to judge the `requirement` kind's fill clause. A count clause the
requirement declares itself goes through `roster::selections` →
`engine::judge`, whose members are the opt-in satisfiers only. So
`fill: "edges"` plus the requirement's own `count { max: 1 }` judges the max
over satisfiers, and ignores the inherited edges the sentence says count.

Both readings fit the section:

1. **The fill count is only the fill clause's.** "Over its opt-in
   selection" binds every attached clause. "A max bound counts inherited
   edges" means a max on the `requirement` kind's fill clause. Under this
   reading a requirement's own `count` stays member-grained, and the
   section should say so.
2. **Every cardinality clause on an `edges` requirement reads the fill
   count.** The selection algebra (`contract.md`, "selection") needs to be
   able to count edges, which are not members, under a whole-grain count.

Recommended: option 1. A selection's members are artifacts, the `each`
grain and the kind-narrowing clause judge members, and making edges
countable would put a second kind of thing into the selection algebra to
serve one bound. Either way, the section needs one sentence, because the
current text supports both readings.
