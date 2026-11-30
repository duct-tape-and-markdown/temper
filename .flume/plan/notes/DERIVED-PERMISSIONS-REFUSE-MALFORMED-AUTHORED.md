# DERIVED-PERMISSIONS-REFUSE-MALFORMED-AUTHORED shipped

withDerivedPermissions (sdk/src/needs.ts) now throws, naming the settings
member and the key, when the derived lists would join into an authored
`permissions` that is not an object or an `allow`/`ask` that is not an array.
Absent values still join as empty; well-formed lists join as before.

Observed: the refusal fires only when needs derive a non-empty list. A
malformed `permissions` on a harness with no needs passes emit untouched and
is left to the settings contract's `type("permissions", ["map"])` clause at
check time, which is consistent because emit then consumes nothing. Element
types inside an authored `allow`/`ask` (non-string entries) are still not
checked here; the contract owns that too.
