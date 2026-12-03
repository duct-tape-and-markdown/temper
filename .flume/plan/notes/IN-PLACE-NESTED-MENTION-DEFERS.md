# IN-PLACE-NESTED-MENTION-DEFERS shipped

Shipped as the acceptance names it. The two tests[] lines are red on the base and green
with the fix. The pin is green on both.

Scope call, read from the spec's "beneath a document read at its locus": a nested or
leaf address defers only when one of its hosts is of a kind that declares a layout
(`content`), and every kind it names is declared. Two looser readings were tried, and
existing tests refused both:
- An `at`-locus outermost host is too wide. `memory` is `at`-locus, so a key missing
  from a composed CLAUDE body (vocabulary_consumers' tenet-15 refusal) would have
  deferred.
- An uncomposed `at` host is still too wide. emit.test's `rule:ghost/invariant/law-5`
  must keep refusing, because a rule has no layout and so nothing can nest in it.

The MentionScope now carries `declaredKinds` and `inPlaceKinds` beside
`deferrableKinds`. ResolveOptions carries the same two as optional sets.

The old SDK test "an unresolved nested-shaped address refuses at emit even under a
deferrable head kind" was retitled to what it now proves: an undeclared nested kind
refuses. Its old premise, that a nested address never defers, is the one the ruling
retired.
