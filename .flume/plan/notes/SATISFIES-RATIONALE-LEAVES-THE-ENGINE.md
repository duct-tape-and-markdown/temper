# Satisfies rationale retired; one sweep observation

Shipped as written: `Satisfies` carries `requirement` alone, `Unit::satisfies`
is the one list, and `CustomMember`'s opt-ins map off it in `read.rs`.
`satisfiers_of` now returns `Vec<Member>`, without the dead `Option<String>`.

Observation: `satisfiers_of`'s union of the custom listing with `by_kind` was
justified by the rationale the custom listing carried. With that gone, the
custom listing adds nothing to the reverse walk that `by_kind` lacks (every
custom member's opt-ins come from the same `Unit::satisfies` that feeds
`Features::satisfies`). `CustomMember` and `Member.satisfies:
Vec<Satisfies>` may now be a second home for `by_kind`'s satisfies edges, and
so a fold candidate under "One job, one home". I did not check whether any
caller threads a custom member that `by_kind` lacks, so this is not filed as
a fold.
