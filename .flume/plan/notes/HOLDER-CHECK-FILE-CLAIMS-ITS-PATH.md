# HOLDER-CHECK-FILE-CLAIMS-ITS-PATH: holder files ride the path-claim carrier

Shipped. The SDK carries a check holder's `in` as `pathClaims` (InvariantNode,
TopicBody, Member, MemberInit), lowered to a new seam-inbound declaration family
`path_claims` (`ClaimRow { member, source_path }`, absolute like `InputRow`). Emit
resolves it through `drift::resolve_claims` → `resolve_path_claim` into the lock's
existing `[[declaration.claim]]` family, so check's gone-file finding and coverage's
roster claim needed no change (gate.rs untouched). A claim the same member also
declares as an input is dropped at emit, so a gone file reports once, through the
input; repeated claims collapse to one row.

Observed, not acted on:
- A hand-composed body still has to spread `node.pathClaims` onto its host member,
  as it spread `inputs` before; forgetting it silently drops the claim (no emit
  refusal for an absent file). `standard()`/`playbook()` carry it automatically. The
  spec says the holder file is "required and claimed by its path"; a mechanism that
  derives the claim from the composed node (as the tool's `file` leaf is) would close
  that gap. Worth an entry if the spec wants it held by type.
- The pin's fixture goes through `playbook()` so it reads the same on base and tip.
- Dogfood `.temper/lock.toml` still fingerprints the engineering playbook's holder
  files (e.g. `src/drift.rs` under `rule:engineering`, which is why every Bash call
  in this tick drew a `root.fresh` hook finding). Re-emit after merge drops those
  input rows for claim rows; that is the operator's.
- No builtin-lock row moved: no builtin invariant carries a check holder.
