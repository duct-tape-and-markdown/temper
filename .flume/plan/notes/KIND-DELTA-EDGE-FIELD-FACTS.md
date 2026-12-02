# KIND-DELTA-EDGE-FIELD-FACTS shipped as a type change only

The entry's note said the extension path never runs `refuseEnclosingSatisfiesOff`.
That was wrong on this tree: `extend()` ends in `defineKind`, which already ran the
refusal over the merged edge fields. The only gap was the type. `KindRelocation.edgeFields`
allowed only `{ field, to }`, so a literal declaring `many` or `enclosingSatisfies` failed
`tsc`'s excess-property check. A cast got past it, and the facts then flowed through
unchanged. The fix types each delta edge as `Pick<EdgeField, "to" | "many" | "enclosingSatisfies">`
over `field: keyof T & string`. `provided` stays off the delta because no entry asked for it.
If a relocated built-in needs runtime-provided names, that would be its own entry.
