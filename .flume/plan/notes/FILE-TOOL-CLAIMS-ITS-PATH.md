# FILE-TOOL-CLAIMS-ITS-PATH: the path-claim carrier HOLDER-CHECK-FILE-CLAIMS-ITS-PATH extends

Shipped as a mechanism. `drift::PathClaimRow { member, source_path }` rides a new
`[[declaration.claim]]` lock family (no hash). `resolve_path_claim` (emit refusal,
reusing `DanglingImport`) and `claimed_file_present` (one presence test shared by
emit and check) are the entry points. A holder file's claim should push rows
through `resolve_path_claim` into `SourceDeps::claims` and nothing else: check's
gone-file finding (`gone_path_claims_from_doc`, under the `fresh` door that guard
shares) and coverage's roster claim (gate.rs `claimed_files`) already read the family.

Observed: the gone-file finding rides `root.fresh` like the fingerprint families.
A gone file is not "stale" in the spec's sense, but no separate clause exists and the
entry named the source-dependency door. If a later spec gives presence its own
predicate, this is where the claim family moves.

The fixture typecheck splice (`tests/it/common::without_fixture_typecheck_rows`) now
strips the fixture tool's `claim` row in place of its old `input` row. The gauntlet
projection snapshot moved by exactly that row.

The dogfood `.temper/lock.toml` still carries `input` rows for its `{ file }` tools
until the next emit with this engine. Re-emit after the merge (CLAUDE.md, "Operating
the loop"), because the released engine's hooks keep fingerprinting them until a cut.
