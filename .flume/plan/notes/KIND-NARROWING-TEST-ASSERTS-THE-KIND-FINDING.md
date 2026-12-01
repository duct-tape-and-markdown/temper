# Kind-narrowing test asserts the kind finding

Shipped. `a_kind_narrowing_to_a_base_admits_its_subkinds_members` now asserts the absence of `requirement.review-coverage.kind`, behind a pin: the same fixture narrowed to `skill` must report the kind finding naming `0001-adopt` as a `decision`, which proves the kind clause judged the decision satisfier.

Verified red by mutation: swapping `wrong_kind`'s `is_kind` filter (src/engine.rs) for exact kind equality fails the test at the absence assertion. The old `requirement.count` check passed over that mutation.

Observation: the kind finding's subject is the requirement (`::review-coverage:`), not the member, so `findings_at(run, label, member)` can't address it. The pin matches the message text instead.
