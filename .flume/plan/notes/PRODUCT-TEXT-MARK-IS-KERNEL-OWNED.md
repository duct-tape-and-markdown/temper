# Product-text mark is a kernel WeakSet; copies carry it

Shipped as named: `kind.ts` holds a module-private `WeakSet` behind
`markProductText` / `isProductText`, never exported from `index.ts`, and
`Member.productText` is gone.

Observed: an identity mark dies on any `{ ...member }` copy, and
`withReference` (the routing rule's paths, `withCommandTool`) and
`settingsWithPermissions` in `needs.ts` both copy members before
`nestedMemberRows` runs. All three now copy through a new
`withFields(member, fields)` in `kind.ts`, which carries the mark. A
future member rewrite that spreads by hand drops the mark silently, and the
reference test under admission is the only thing that would catch it.
`withFields` is the home for such copies.

The admission exemption still trusts identity sets held per module
(`SYNTHESIZED_RULES`, `DECLARED_RULES`, now `PRODUCT_TEXT`), so there are
three WeakSets of the same shape. That may be fold residue, but each keys a
different job, so I filed nothing.
