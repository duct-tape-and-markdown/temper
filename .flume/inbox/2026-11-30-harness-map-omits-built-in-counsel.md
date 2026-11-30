# The harness map still omits a built-in kind's shipped counsel

After HARNESS-MAP-RENDERS-IMPLICIT-DEFAULT-CONTRACTS (9f4d2636), the dogfood's `kind-rule.md` lists the six built-in clauses but opens "The kind declares no counsel." The record that entry came from asked for the shipped counsel as `Counsel (built-in):` too. The bundled reference (`src/bundled_reference/kind-rule.md`) carries it: "a rule reaches context on one of two schedules…". The same holds for every built-in kind in the dogfood's map.

`specs/distribution.md`, "What ships", 3: the map renders the contract in force, built-in and authored, marked which.

Acceptance:
- **new:** a built-in kind with shipped counsel renders it under `Counsel (built-in):` in its topic, byte-identical to the counsel the bundled reference carries for that kind;
- **kept:** an authored kind's counsel renders as `Counsel (authored):`, and a kind with none says so plainly.
