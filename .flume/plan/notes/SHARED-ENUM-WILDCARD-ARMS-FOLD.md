# Shared-enum wildcard arms folded

All seven named sites now match exhaustively (tap raw_path and presence,
engine rootless, graph mention/trigger pick, compose regions, drift entry split
and layout host). reporter::context partitions Severity in one exhaustive match.
Line numbers in the entry had drifted in drift.rs (the matches sit near
:3898 and :4118 now); the sites themselves were where the descriptions said.

Observation: the two Predicate sites (engine.rs rootless, graph.rs) now spell
all ~38 variants each. That is the cost of the compiler holding the seam on a
wide enum. If Predicate keeps growing, a classifying method on Predicate (one
exhaustive home that answers "sizes unclaimed files?" or "mention-family?")
would let these call sites shrink back to a `matches!` over that answer
without reopening the `_` seam. Not done here because it would add surface.
