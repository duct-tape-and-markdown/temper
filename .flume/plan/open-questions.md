# Open questions

Product/architecture forks not yet settled. Each is keyed with a `(slug)` so a
pending entry can declare `dependsOnForks: ["slug"]` and be held until resolved.

**Lifecycle (the anti-accumulation rule, John 07-06): this file holds OPEN
forks only.** Resolution = encode the ruling (corpus Decision, or the resolving
commit body) and **delete the record** — git history is the archive; "kept as
the decision record" is retired as a category. Reconciliation evidence (DATUMs)
goes in the plan commit body, never appended here. Rationale: this file is
inlined whole into every plan prompt — every dead line is a per-tick context
tax.

## Open forks

- `(json-projection-format)` — OPEN. The JSON-manifest built-in kinds
  (settings, MCP, plugin/marketplace) need a generic JSON adapter (a peer to
  `src/frontmatter.rs`) reading nested-key fields into the generic extraction
  path; a kind's on-disk shape is its `format` (`specs/model/representation.md`,
  "kind"). The kernel now rules hooks/permissions/MCP servers are embedded
  members with kinds and default contracts (`specs/model/representation.md`,
  "Reach"), and `specs/builtins.md` names them forward work ("The named
  expansion") — so the adapter is unblocked engine work, but its shape and the
  `format`-fact spelling for a JSON kind are an open design fork needing John
  before it can be filed as a pending entry.

- `(agents-md-builtin-kind)` — OPEN (registered 2026-07-06). The engine's
  hand-written std-lib ships an `agents-md.memory` built-in kind (glob
  `**/AGENTS.md`), but the SDK module and the derived built-in lock export only
  the `CLAUDE.md` `memory` kind (`specs/builtins.md`, "The shipped kinds":
  memory is a `CLAUDE.md`-family file; `AGENTS.md` at root sources `CLAUDE.md` —
  `specs/distribution.md`, "The offering"). The spec-faithful default drops the
  engine's agents-md.memory to match the lock. Open: should temper ship an
  AGENTS.md built-in kind — and if so under a **distinct label** (never a
  provider-qualified `memory`; identity travels by import, not string —
  `specs/builtins.md`)? A feature addition, not a chain blocker.

- `(command-agent-kinds)` — OPEN (registered 2026-07-07, f4189c3/0011).
  `specs/builtins.md` "The named expansion" rules commands and agents are file
  members and ships their kinds + default contracts as **forward work**; the
  coverage bar says every documented capability "gets its registration value
  and, where it is an artifact, its kind." Direction ratified, shape
  under-specified. Today `.claude/commands` and `.claude/agents` exist only as
  `KNOWN_SURFACES` coverage placeholders (`src/coverage_note.rs`) — no modeled
  kind. Deriving them needs John on: the field schema each kind models (which
  frontmatter fields vs. opaque residue — external facts to cite from Claude
  Code's command/agent docs), the default-contract stance (which documented
  rules become clauses, at what severity, per the strictest-profile bar), and
  the **registration-value** model — command is "user-invoked", skill is a
  description trigger, rule unconditional; whether the engine grows a
  first-class registration attribute or keeps it bespoke per kind touches the
  `kind` noun (`specs/model/representation.md`). A feature addition mirroring
  `(agents-md-builtin-kind)`; also lands new SDK provider values + a re-derived
  built-in lock. Embedded peers (hook, MCP server) route via
  `(json-projection-format)`; this fork is the file-member half of the
  expansion.

- `(local-overrides)` — OPEN. The committed-plus-gitignored personal-override
  layer has no stated spelling in the assembly model (`specs/model/pipeline.md`,
  "The SDK" — the harness is one composed value). Candidates: a local harness
  module composed by convention, or an engine-side severity overlay. Blocks
  nothing until someone needs a personal override.

- `(eval-capability)` — OPEN, strategic, parked past launch. Harness evals: a
  requirement carries prose intent and a verifier edge
  (`specs/model/contract.md`, "requirement"), and the graph gives eval
  selection for free (impact → which evals re-run). If ever built: a verifier
  type and/or the behavioral remainder made concrete — probabilistic, NEVER a
  well-formedness check or the hard gate (`specs/intent.md`, invariant 2 / "The
  honest bound"). Do not let it near the launch wedge.

- `(multi-harness-projection)` — OPEN, strategic. One member projecting to N
  harnesses (`.claude/rules/` and `.cursor/rules/` from one document) —
  rulesync's portability as an architecture side effect (`specs/intent.md`,
  "Positioning"). The engine is corpus-generic (`specs/model/representation.md`,
  "Reach"), but the write face of foreign formats is open: per-harness
  capability mismatch, which harness is authoritative, whether a lossy
  projection is a verdict or an error. No dependents.

- `(genre-fence-format)` — OPEN (field report 3, 2026-07-07). The nested-member
  **write face** is unbuilt: `blocks()` rendering nested members into their
  host's body at emit, so an authored genre value (the the field consumer `directive`
  genre, one git revert away) projects into its host artifact. The **read** fold
  already exists — `kind_features` (`src/kind.rs`) folds ```genre.<kind> <key>`
  TOML from the host body into `Features::nested_members`, and the read verbs
  project over it (`src/read.rs`). Open fork: the emit render format, and whether
  an embedded nested member needs any lock representation beyond its host artifact
  (`specs/model/representation.md`, "nesting"/"locus": an embedded member
  serializes into its parent's artifact, and the read-back re-folds from those
  bytes — so a separate lock row may be redundant, which is exactly what field
  report 3's "serialize-to-lock middle" framing puts in question). Field report
  3's concrete claims are stale against HEAD (`graph.rs`'s nested-empty is
  test-helper code; `from_kind_fact_row` now has a production caller in the
  custom-kind gate loop, `src/main.rs`) — a fresh probe against HEAD scopes the
  real remainder before an entry encodes it.

## Kept on purpose — deliberate asymmetries (re-read every tick)

Every asymmetry below is a **choice with a condition**, not a fact. When its
condition arrives, it is the next break. If work touches one, surface it.

- **Default-contract auto-adoption** (a bare harness gets the built-in kinds
  checked with no assembly declaration) — kept for the zero-config front door;
  the engine embeds a built-in lock, the default contract in declaration shape,
  so a lockless harness is still fully gated (`specs/model/pipeline.md`, "The
  lock"). Data, not code.

- **Format implementations are engine code** (the generic frontmatter adapter)
  — kept because an external format's mechanics are temper's to implement once;
  the kind that selects them is data (`specs/model/representation.md`, "kind":
  a kind is data, its extractor composed from that data). Grows only by
  deliberate addition.

- **`kinds/` + `packages/` curated trees — RETIRED.** The engine retirement
  drained and the physical trees were deleted (`chore(harness)` 68f187d). One
  standing behavioral debt survives: `tests/session_start.rs` still writes
  `+++`-format `.temper/kinds/spec/KIND.md` + `.temper/packages/spec/PACKAGE.md`
  fixtures — live test code asserting stray old-format files are ignored — to
  be reconciled when the session-start path is next touched (accepted debt,
  verify in the next ship audit).

- **`.flume/` is ungoverned by temper** — the machine that builds temper is not
  yet under its gate; a candidate governed corpus once the custom-kind story
  proves end to end (`specs/model/representation.md`, "Reach").

- **`docs/` is candidate intent, not intent** — human territory,
  fence-excluded; plan never reads a horizon entry as intent.
