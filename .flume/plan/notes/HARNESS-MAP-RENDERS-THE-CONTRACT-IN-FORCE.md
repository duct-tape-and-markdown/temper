# HARNESS-MAP-RENDERS-THE-CONTRACT-IN-FORCE

Shipped. Kind topics now mark counsel `Counsel (built-in|authored):` and render each
clause as `` `key` on `field` (severity, built-in|authored) `` with no guidance.

- The entry's premise was stale: the memberless bundle program already rendered the
  default clauses (with guidance) and the shipped counsel; what was missing was the
  provenance mark and the guidance strip. Built on that reading.
- Provenance is by value identity: `isShippedClause` (sdk/src/declarations.ts, beside
  `SHIPPED_KINDS`, now `isShippedKind`) reads every clause off the provider exports plus
  `dialDefaultContract`. A clause spread from a default contract stays built-in; one the
  program composes or re-severities (`{ ...c, severity }`) is authored. A relocated
  built-in's counsel reads authored (its facts are a new value) — consistent with the
  guidance-rule synthesis.
- Field counsel (`## Fields`) carries no mark; it shares the kind's provenance. If the
  spec wants each field marked, that is a follow-up.
- An unbound kind still says "The program binds no clauses over it — any default
  contract the kind ships is what holds it." The SDK has no kind→default-contract map,
  so it cannot list the contract in force there; whether the engine applies a default
  to an unbound built-in is the question to settle before rendering it.
- examples/base-harness re-emitted (8 kind topics + lock). The repo's own dogfood
  (.claude/skills/temper/) runs the published SDK and will move on its next bump.
