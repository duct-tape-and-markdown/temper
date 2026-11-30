# Harness map renders implicit default contracts

Shipped. `shippedDefaultContract(name)` in `sdk/src/declarations.ts` pairs each
`<kind>` export with its `<kind>DefaultContract` export (plus `dial`), keyed by
kind name like the engine's `builtin_contract` fallback, so a relocated built-in
inherits its base's default there too. A test pins the pairing against the same
kind list `tests/it/builtin_lock_frozen.rs` binds.

Observed: the pairing relies on the `<kind>DefaultContract` naming convention.
A built-in exported without that sibling silently renders "ships it no default
contract" while the engine still applies its embedded one; the pin test catches
it only for kinds it lists. Deriving both the memberless program and the map
from one SDK-side table would close that.

The dogfood harness (`.claude/skills/harness-map/`) lags on the published SDK
and moves at the next release plus re-emit.
