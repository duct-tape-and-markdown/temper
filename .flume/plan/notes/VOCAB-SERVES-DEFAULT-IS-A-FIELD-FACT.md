# VOCAB-SERVES-DEFAULT-IS-A-FIELD-FACT shipped

The enclosing-intent default is now `EdgeField.enclosingSatisfies?: true`. The
derivation is `withEnclosingSatisfies` in `sdk/src/kind.ts`, and emit and the
lock-row writer call it there. The vocabulary's `serves` declares it, and the
vocabulary no longer exports `withEnclosingIntent`.

Added beyond the entry: `kind()` refuses a field that declares the default
unless the field is `many` and its one target is the requirement kind. A
member's `satisfies` names requirements, possibly several, so any other field
shape could not hold what the default writes. That check keys on a new
`REQUIREMENT_KIND` constant in `member-address.ts` beside `TOOL_KIND`.
`ROOT_HOSTED_KINDS` now reads that constant instead of the literal string.

Not wired, possible debt: `KindRelocation.edgeFields` (extend/relocate deltas)
accepts only `field` and `to`. A subkind therefore cannot add a field that
declares the default, though the spec says any kind may declare it. Plan should
decide whether a delta should take `many` and `enclosingSatisfies`.

Rust side: the lock row writer serializes edge fields by explicit keys, so the
new declaration never reaches the wire. The built-in lock is unchanged
(builtin_lock_frozen is green), and the dogfood dry-run emit shows 39 members
unchanged.
