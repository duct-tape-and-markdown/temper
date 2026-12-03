# DELIVERY-OVER-CAP-PARTS shipped; one spec-reading observation

Shipped as the entry names it. Readings taken, each derived, for plan to weigh:

- "Top-level headings" is body_heading_tree's top level (the shallowest heading
  run). A rule whose body opens with a single `#` title and puts everything else
  under `##` (this repo's own rust.md shape) has one top-level part. Over the cap,
  that whole body is "a single section over the cap", so it attaches as the Read
  line, not in parts. That is the clause as written. If the intent is to split at
  the first level with more than one heading, that is a spec call
  (family spec-wording-observation), not a build one.
- Text before the first top-level heading rides with part 1, so the parts
  concatenate back to the body byte for byte (extract::body_top_level_parts).
- Every touched rule a call could not fit is owed, whole rules included, not
  only split ones. "What remains is still owed" reads over the whole call. A
  whole rule that did not fit therefore attaches on the next call, whatever
  that call touches. Before this change it waited for another touch.
- A compaction drops the agent's debt along with its held set. Attached parts
  do not survive a compaction, so the rule re-attaches from part 1 on its next
  touch. The clause is silent on this, and this follows the Held rule.
- The held-set file changed shape: each agent now has `{held, owed}`. A file in
  the old shape reads as empty. It is ephemeral, so the cost is at most one
  re-delivery.

Cost: a call that touches nothing and owes nothing still returns before the
rule walk.
