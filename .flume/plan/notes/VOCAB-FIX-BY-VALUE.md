# VOCAB-FIX-BY-VALUE shipped

`withValueEdge` now takes one target or a list; `withResolvedValueEdges` writes a
single address for a single edge and a list for a `many` one, so `invariantOf({ fix:
procedureValue })` resolves through the same dangling/ambiguous refusals as `through`.
The string form stays (`.temper/playbooks/design.ts` uses `procedureAddress`).

Restamp check: `doc()` copies a procedure through `copiedValue`, which keeps the origin,
so a fix by value finds the restamped copy. Playbook topics compose through `doc()`.

Follow-up for the dogfood (outside build's fence): `.temper/playbooks/design.ts` can now
name its fix by value and drop `procedureAddress`; once nothing calls it, the export is
a retirement candidate (an export earns its consumer).
