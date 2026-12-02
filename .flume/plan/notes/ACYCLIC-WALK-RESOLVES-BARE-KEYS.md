# ACYCLIC-WALK-RESOLVES-BARE-KEYS

Shipped. refuseAcyclicCycles takes a `nodeOf` reader. emit hands it the
member table (memberTable, which already holds nestedTargets and
bareFileChildTargets) through a new `nodeAddress`, so every spelling the
resolver accepts lands on its one node address. A key that names no single
node (dangling, or a bare key carried by several hosts) is left as it is and
leads nowhere, so the resolver still refuses it.

Ordering: nodeOf is read only in the walk, after every edge is drawn, and
emit builds the table lazily. If the table were built before the walk,
uniqueMap's "duplicate identity key" would fire before
withResolvedValueEdges' "composed in 2 places" refusal (vocabulary.test.ts
caught this). One ordering change remains: when a cycle and a duplicate
table key are both present, the duplicate refusal now comes first.
