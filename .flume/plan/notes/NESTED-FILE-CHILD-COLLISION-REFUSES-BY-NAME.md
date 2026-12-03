# File-child collisions refuse by address and host

Shipped. `refuseCoincidentNested` (sdk/src/emit.ts) now first walks every
member carrying a `host` and refuses the second one whose address repeats,
naming the host, kind, name and address. It runs before `memberTable`, so the
bare `uniqueMap` "duplicate identity key" no longer surfaces for this case.
The embedded-value branch and its wording are unchanged. The two-host test
still emits.

Observed: the file-child and embedded-value checks keep separate seen-sets.
So a file child and an embedded value on one address (it would need one kind
that is both nested-file and embedded under one host, which the model may not
admit) would still reach `uniqueMap`'s bare error. I didn't chase it: it's
outside the entry, and I don't know whether such a host is constructible.
