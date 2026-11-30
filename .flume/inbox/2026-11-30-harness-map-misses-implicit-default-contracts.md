# The harness map renders a built-in kind's implicit default contract as empty

Found re-emitting the dogfood after HARNESS-MAP-RENDERS-THE-CONTRACT-IN-FORCE (5795ff51). `.claude/skills/harness-map/kind-rule.md` still reads "The kind declares no counsel." and "The program binds no clauses — any default contract the kind ships is what holds it." The dogfood uses the built-in `rule` kind and binds no `expect`, so the shipped default contract applies implicitly. The renderer marks provenance only on clauses the program's harness carries, so an implicit default renders as nothing. The bundled reference (`src/bundled_reference/kind-rule.md`) shows what is in force for the same kind: the shipped counsel and six clauses (`forbidden-keys`, `glob-valid`, two `when`, `mention-reachable`, `trigger-agrees`).

`specs/distribution.md`, "What ships", 3 (0093 amendment): "Its map renders the contract in force, built-in and authored and marked which." For a harness made of built-ins, the contract in force is mostly implicit defaults. Missing them fails the map's one design reader where the facts exist.

Acceptance:
- **new:** a harness listing a built-in kind with no `expect` renders that kind's shipped counsel as `Counsel (built-in):` and each shipped default clause as a pointer marked built-in, and the clause set matches what `check` applies to its members;
- **new:** a program that overrides or drops a default clause renders the override as authored and never lists the dropped clause;
- **kept:** clause pointers carry no guidance text.

Side finding: emit reaped the eleven files of the renamed `temper` reference and left `.claude/skills/temper/` as an empty directory. A reap that empties a member directory should remove it.
