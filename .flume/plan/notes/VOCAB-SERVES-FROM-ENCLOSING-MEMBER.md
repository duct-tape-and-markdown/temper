# A node with no serves takes its nearest enclosing member's satisfies

Shipped. `withEnclosingIntent(host, value)` in `sdk/src/vocabulary.ts` is the one
home: a value whose kind draws a many `serves` edge to `requirement` and names none
takes the `satisfies` of its host, else the host's host, outward. Emit's
`resolveMemberLeaves` (render, placed edges, extents) and declarations'
`nestedMemberRow` both read through it, so the lock row carries the edges as the
node's own. `playbook.ts` needed no change: the pointer lives in the rule, so it
inherits the rule's satisfies through the same path.

Observed:
- A playbook with attachment clauses gives its topics the `playbook:<id>` area
  requirement in `satisfies`, so their nodes serve the area requirement, not the
  skill's. That is the spec's letter (nearest member satisfying anything); flag if
  plan reads it otherwise.
- `serves: []` composes no leaf, so it inherits rather than opting out.
- Dogfood: dry-run emit reports 39 unchanged members, but the lock is expected
  (not verified here) to gain serves leaves on nodes inside members that declare satisfies; the next harness re-emit
  carries them (`chore(harness):`).
