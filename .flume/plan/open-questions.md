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

- `(multi-harness-projection)` — OPEN, strategic. Split 07-23 into two
  faces. The **read face** — `check` on a foreign environment's harness —
  is correctness downstream (`specs/intent.md`, "Positioning") and
  architecturally a pure data package: kinds are data
  (`specs/model/representation.md`, "Reach"), formats are shared engine
  code, kind rows carry `provider`. Its next probe is a falsification
  spike, not a feature (parked in `docs/ledger.md`): declare a
  `cursor-rule` custom kind in a testbed, point `check` at a real Cursor
  repo — zero `src/` changes proves the thesis; any engine change it
  forces is a custom-kind gap wanted found pre-0.1.0. First provider when
  demand shows: AGENTS.md (ruled 07-15: not a claude-code kind — Claude
  Code does not read it, docs retrieved 2026-07-15 — and the converging
  cross-tool surface). The **write face** — one member → N harnesses —
  stays parked under the 0035 evidence bar with its four open faces:
  per-harness capability mismatch, which harness is authoritative, lossy
  projection as verdict or error, and the counterpart-drift check (07-16
  war game, simulated: 2/8 personas rate it an adoption-blocker) —
  designed only against a real two-tool adopter, never speculatively.
  Watch condition: a portability tool (rulesync or kin) growing a checker
  re-times this fork. No dependents.

- `(lazy-grounds)` — OPEN, no live driver. Field demand (the field consumer, observed
  at 4cc3081): an eager read-only ground (`src`, `**/*.{cs,vb}`) materialized
  2250 members to resolve seven mention addresses (+45s). The wants: **lazy
  grounds** (on-demand address resolution — a stat per cited address, not a
  full materialization) and an optional content **needle** the gate asserts
  the resolved file still contains (the citation's meaning, where a content
  hash is alarm-fatigue and line numbers rot). Driver withdrawn in the same
  report (the consumer ruled their standards exemplar-free — no live-tree
  citations), so it waits under the 0035 evidence bar: lazy grounds change
  coverage/narration semantics (2250 members vs 7 resolved addresses is a
  model choice, not an optimization) — ratified against a real driver or it
  waits. Latent driver: a base-harness-style implemented-by mapping. The
  needle's design taste rides this record for that day. No dependents.

- `(external-commitment)` — OPEN, live driver (GH #29, human-ruled 09-03,
  PARK). No locus shape expresses "committed, not an emit target, still a
  roster member": every shape tried fails one of the three — a **file**
  locus's `local` commitment is read-side only and never enters the lock
  (drops "roster member" — no lock row to address or drift against); a bare
  `fields` (registration) locus has no file identity of its own to be
  "committed"; an **embedded** locus loads only through its host, so it
  can't stand as an independently-committed artifact. Proposed: a
  `commitment: "external"` class on the **file** locus (sibling to `local`,
  which 0032 ruled as a locus property, not a layer) — committed by the
  author, never written by `emit`, still takes a lock row, still
  addressable as an edge target, with drift defined as the file's bytes vs
  the lock's recorded hash (the same shape `local` denies itself by staying
  read-side-only). Needs a Decision before any entry: this is 0032's
  unresolved sibling case, session-argued, not inferred here. No
  dependents.
  **Field evidence 09-22** (a consumer's Classic ASP model on 0.0.18,
  observed): a read-only `source` kind over a committed code snapshot
  draws one `locus.undeclared-member` note per file (7 of 7). `local`
  would be a lie (the snapshot is committed), and a content fingerprint is
  reachable only by `include()`-ing the bytes into a projection
  (~209KB for five files). That is this fork's shape exactly. The
  fingerprint half may be better carried on the dependent pin
  (`docs/horizons.md`, `(declared-input)`). The roster-member half stays
  here.

- `(hook-member-identity)` — OPEN, live driver (GH #32). The `hook` kind is
  fields-shape at `hooks.<Event>` with entry shape
  `group-array(hooks;matcher)` and registers on `event`, so a member's
  address is `hook:<Event>`. Claude Code allows N matcher groups per event
  (code.claude.com/docs/en/hooks, retrieved 2026-07-15) and this repo's own
  harness carries two on `PostToolUse`, so the 09-03 ruling "refuse a
  duplicate address at declaration" was built (e4ff7bc6) and failed the
  self-host test at afterMerge — it would reject every real harness. The
  defect stands: an edge to `hook:SessionStart` resolves through the
  `kind:name` map to whichever member composed last, silently. The fork is
  what discriminates hook members. Candidates: (a) identity = `event` +
  `matcher` — the group-array's own key, so two members on one (event,
  matcher) ARE one Claude Code group and collide honestly; a matcher-less
  hook keeps the bare event; the address grammar gains the discriminator
  segment. (b) an author-supplied name — but a fields-shape member has no
  side channel in `settings.json`, so the name could only be derived,
  never stored (rejected on that ground unless the lock carries it). (c)
  keep event-only identity and refuse only an *edge* whose target address
  is ambiguous (more than one member), leaving unaddressed duplicates
  legal. Session recommendation: (a), with (c)'s edge refusal as the
  interim if (a)'s grammar change is too wide for 0.0.16.
  **Sharpened 09-07** (post-ship audit of 9c5c7a71, measured on disk this
  tick): (c) is no longer a mechanism to build — it is a branch to widen.
  `graph::member_lookup` now answers a three-way `Membership` (`One`,
  `Ambiguous(carriers)`, `Missing`) and both reference families already
  raise the ambiguity as a finding naming every carrier — `resolved_edges`
  for declared edges, `route_mentions` for mentions — with `explain`
  refusing the same spelling. But it is scoped to a **bare nested key**
  several hosts carry; the equality branch above it still answers
  `find(|f| f.id == identity)`, so two top-level members sharing one
  identity resolve to whichever the scan reaches first, silently. This
  repo's own harness is that case at three: `.claude/settings.json`
  carries three `PostToolUse` groups, which is why `check` reports
  `hook (6)` over four distinct addresses. So the cost of leaving this
  unruled is now visible inside one function — resolution total for a
  nested key, first-wins for a top-level one, both cited to the same
  `representation.md` ("member") sentence. Dependents:
  HOOK-COLLECTION-ADDRESS-DUPLICATE-REFUSAL,
  INSTALL-LIFTS-A-REGISTRATION-MEMBER — the lift must name each hook group
  it converts, so the discriminator is that entry's precondition too.
  **SDK-synthesis evidence 09-28** (posture sweep at
  `sdk/src/declarations.ts`, measured on disk this tick): the duplicate
  address is not only hand-authored — the SDK **synthesizes** it.
  `TELEMETRY_EVENT_HOOKS` (`builtins.ts:1902`) maps `SkillInvoked →
  (PostToolUse, "Skill")` and `ToolUse → (PostToolUse, ".*")`, so
  `tapHookRows` (`declarations.ts:983`) correctly dedupes them apart as two
  Claude Code groups and then emits both as `RegistrationRow { kind: hook,
  key: event }` (`:1002`) — two rows at address `hook:PostToolUse`, by
  construction, off the provider face. No author discipline avoids that one,
  which is the strongest argument yet for (a) and retires (b)'s last hope (a
  derived name has nothing to derive from when the SDK is the author). The
  discriminator (a) wants already exists one function above the row that
  discards it: `buildTapHookDedupeKey(event, matcher)` (`:965`). That
  function is also residue — a third encoder of the composite-key job
  `member-address.ts` is the one home for — and folding it there is
  unspellable until identity is ruled, since `(event, matcher)` becomes a
  member address only under (a); the two spellings that already **are**
  member addresses fold without this ruling
  (PLACEMENT-KEY-FOLDS-ONTO-THE-ADDRESS-GRAMMAR). So the fork now owes a
  ruling to the SDK's write face as well as the engine's lookup.

- `(layout-title-heading-admission)` — OPEN, live driver (GH #45(b)). Does a
  layout admit a document title — a lone leading H1 whose own span is
  preamble — at all? 0019's three primitives (prose, field, collection) name
  none, yet the H1-title-over-H2-sections shape is markdown's universal one
  and this repo's own `specs/intent.md` carries it. `Layout::read` binds
  regions to the document's *shallowest* heading level
  (`extract::body_heading_tree`), so with no title primitive a title-bearing
  layout document has its title silently admitted into whatever region binds
  first (a field or collection), swallowing every later region.
  LAYOUT-LOUD-READ-SWALLOWED-REGION makes that swallow loud (a finding names
  the consumed heading) but does not decide whether the model should instead
  give a title its own preamble-like treatment — that is this fork's
  question, unresolved. No dependents.

- `(nested-member-rename-identity)` — OPEN, live driver (GH #51 rename half).
  A layout collection member with no explicit `key` that is retitled
  silently becomes a new member: emit writes the new slug, the old row
  vanishes, and nothing names the change until an edge to the old key fails
  `graph.route`. 0019's consequences promise "fingerprints report a rename
  as a move, loudly"; `representation.md` carries only "an explicit key
  survives retitling"; the engine has no move detection over `nested_member`
  rows. Corpus/code collision to settle in the model body: either a
  same-host, same-kind, same-leaves row whose key changed is reported as a
  move at emit (advisory), or the model states that identity without a key
  is the heading and a retitle is a delete + create. The composed half
  shares the silence — renaming an embedded value's key in the program emits
  nothing that names the change (cascade probe F9) — so whatever the model
  rules for a layout retitle should bind a composed rename identically, one
  identity story for nested rows, not two. No dependents.

- `(re-rooted-harness-disclosure)` — OPEN, live driver (GH note observed at
  a5101a9d, re-diagnosed on disk this tick). `check --harness <dir>` can gate
  `<dir>/..` and say nothing about it. `resolve_harness_path`
  (`main.rs:798`) answers `HarnessPath::Workspace { enclosing }` for any
  directory holding a file named `lock.toml`, and `harness_diagnostics`
  (`:841`) then discovers the corpus from the **parent** — deliberate, and
  documented: rooting a workspace at itself would read the lock from
  `<path>` while walking `<path>` for a corpus that lives beside it, so
  every declared requirement false-fires `requirement.unfilled`. The defect
  is not the derivation; it is that **nothing in the run names the root it
  resolved**. Measured this tick: `check --harness <tmpdir-with-a-bare-lock>`
  walked a 12.8k-entry `/tmp` and reported only `coverage.checked … harness:
  checked 0 members`, no announcement — which is why the field's 400s-per-spawn
  fanout stall (HOOK-COLLISION-FIXTURE-ROOTS-THE-RUN-AT-TMP) went undiagnosed.
  `adoption.md` "Install" carries the intent — "The verbs target one project's
  harness at an explicit path" — but `authoring.md` enumerates exactly what
  `check` announces ("every active local member, every dialed clause, and
  every joined lock"), and a re-rooted harness root is not on it, so the fix
  is a corpus change, not an inference. Three candidates. (a) Narrow the
  `Workspace` branch to a path literally named `.temper` — the `Root` branch
  already requires that name, so the two branches disagree on what a
  workspace is. **Rejected**: `emit --into <path>` (`main.rs:105`) takes an
  arbitrary directory, so a relocated workspace is a spelling temper already
  sanctions. (b) Disclose the re-root: when the resolved root differs from
  the path argument, `check` says so, as a fourth clause on `authoring.md`'s
  announcement enumeration — an input that judged the run beyond the path the
  author named. (c) Make `--harness` refuse a workspace spelling exactly as
  `install` already does (`main.rs:449` errors, naming the enclosing root).
  **Rejected**: it breaks `resolve_harness_path`'s own stated invariant, that
  a workspace and the harness root it governs always name the same harness,
  by making one flag disagree with the positional. Session recommendation:
  **(b)** — it changes no verdict and costs no capability, it is the only
  candidate that survives both objections, and it is the one change that
  would have turned this incident into a one-line answer. The objection (b)
  must answer: on the common path the resolved root and the argument agree,
  so the line must fire only on divergence or it is noise on every run. No
  dependents — the fixture entry shipped without it (76e29dc1, verified on
  disk this tick: its lock moved under `.temper/` and the case now pins
  `rule (0)` to prove which root the run walked). The gap the fixture's own
  diagnosis exposed is untouched: nothing in that run names the root.

- `(embedded-edge-dangling-judgment)` — OPEN, candidate not yet ruled
  (cascade-integrations, GH #52, 09-06). SDK-MEMBER-TABLE-NESTED-EDGE-TARGET
  fixes an embedded value's edge field resolving another host's embedded
  value, but leaves open how a *dangling* embedded edge target should be
  judged, and by which verb. Candidate split by the citing field's grain: a
  top-level member's edge field lowers to an assembly `edge` row judged at
  `check` under `graph.route` (an error, not advisory); an embedded value's
  edge resolves at `emit` instead. Finer candidate: `edgeTargetFacts`
  returns a dangling marker rather than throwing; `recordingView` already
  observes whether a render hook selected `v.targets.<field>` — selected
  and dangling refuses (pipeline.md "Refusing" already holds this),
  unselected rides the row and `check` fires `graph.route` instead. Not
  lazy resolution: 0049 says every address is resolvable, and a lazy path
  would let a hook that reads `v.targets` render a fabricated reference
  (0048). No dependents yet — no entry currently needs this ruled.

- `(builtin-relocation-unnamed)` — OPEN, live driver (post-ship audit of
  77581333, this tick). The evergreen corpus never names **relocation** — a
  corpus kind reusing a built-in's name under its own facts. `rg relocat
  specs/` returns one hit, in `specs/decisions/0016`, outside the read path.
  Three layers nevertheless judge the same-name case today, by three
  different rules: `compose.rs`'s `row_relocates_builtin` (:1105) decides
  *structurally* (format/unit_shape/registration agree) and its overlay
  carries the row's `governs` **always** (:441), so relocation there MEANS a
  locus change; `kind.ts`'s `relocate` (:512) decides by *provenance* (the
  `facts.relocates` marker) and rides the locus through unchanged; and
  `declarations.ts`'s `kindsInPlay.admit` (:380) decides by *string*,
  first-wins, discarding the second silently. `builtins.md`'s opening reads
  against the whole population — "Kind identity travels by import, never by
  string: two providers are two modules, so collision is impossible and no
  name-qualification scheme exists" — which is true of two providers and
  silent on one corpus redeclaring one provider's name, the case all three
  layers actually handle. What is missing is one corpus sentence: may an
  adopting corpus redeclare a built-in's name under its own locus, and what
  is that called. Session recommendation: sanction it in
  `representation.md` "kind" beside "ownership, not privilege" — the ability
  is already implied there (a kind is data; the author owns its facts) —
  and let provenance be the single authoring answer while the structural
  test stays the row-side one (`row_relocates_builtin`'s doc already
  reconciles the two). The objection it must answer is builtins.md's own: if
  one corpus may reuse a name, the lock is a string-keyed medium and the
  qualification question returns the moment a second provider ships
  (`(multi-harness-projection)`'s read face puts `provider` on kind rows).
  No dependents — RELOCATE-CANNOT-MOVE-A-BUILTINS-LOCUS and
  KINDS-IN-PLAY-NAME-COLLISION-REFUSAL both ship under the implied ability;
  this fork asks the corpus to name it.

- `(build-version-identity)` — OPEN, live driver (cascade-integrations,
  observed at ae74bf49, cites re-derived at ea7625e3). A source build and
  the published binary are indistinguishable: `main.rs:46` declares
  `#[command(name = "temper", version, …)]`, so clap prints
  `CARGO_PKG_VERSION` — `Cargo.toml:3`, `0.0.20` since the 0.0.20 release
  (16e96b16) — for every build between tags, and an adopter probing an
  unreleased engine under pnpm scripts reads back the released string. The report's second half is **not** a defect:
  `sdk/bin/temper.js` resolving the platform `optionalDependencies` package
  whatever PATH says is exactly `distribution.md` "What ships — three
  channels" channel 2 ("pinned by the SDK at an exact version"); identity
  travels by pin there, deliberately, and no PATH may override it. What the
  corpus is silent on is what a build says about *itself*: `distribution.md`
  speaks to the pin and to CI's `emit --frozen` byte-compare, never to build
  provenance, and no other section does. The ruling is load-bearing because
  the version is not display text — `src/lib.rs:18`'s `VERSION` is written
  into two artifacts: the bundled plugin manifest's `version` field
  (`bundle.rs:248`, asserted at `:416`) and the SARIF driver version
  (`reporter.rs:268`). Three candidates. (a) a `build.rs` `git describe`
  suffix (`0.0.18-dev+<sha>`) — the one an adopter reads back, but it makes
  the version a *build-environment* fact, so a tarball build and a git build
  of one tree disagree, and channel 3's bundle stops being reproducible from
  the tag. (b) the shim honours an explicit override (an env var naming a
  binary) — closes the pnpm-script half, moves no artifact byte, and says
  nothing in the output. (c) build provenance on `--version`'s long output
  only, leaving `VERSION` untouched, so both emitted artifacts stay
  tag-identical and the adopter still reads the sha. Session
  recommendation: **(c)**, with (b) as the pnpm-script half and (a)
  rejected — overloading a constant that two artifacts embed trades a
  diagnosis for the reproducibility the offering's byte-compare rests on.
  The objection (c) must answer: a second version surface is a second place
  to be wrong ("One job, one home"), and a script reads the short form. No
  dependents.
  **Adopter driver 09-25** (harness audit at 227b3bbb, reproduced here the
  same day): an emitted hook command runs whatever `temper` PATH answers
  with, so the adopter's hooks ran a cargo-installed 0.0.15 against a
  0.0.18 pin and wrote all 834 tap records at version 1 with nothing
  flagging it; this repo ran 0.0.18 from `~/.cargo/bin` against the
  published 0.0.20. Resolving the pinned binary out of `node_modules`
  is unavailable — it breaks the stranger gate (`distribution.md`: the
  binary alone, no Node) — so the lever is `check` reporting when the
  running engine differs from the one the program pins, which is (c)'s
  build-provenance surface pointed at the adopter rather than the
  terminal. This is the first driver this fork has had that costs
  something measurable.

- `(directive-relation-scope)` — OPEN, live driver (inbox note observed at
  4b25d0f3, re-verified on disk this tick). `contract.md` "edge" states the
  import-directive locus generically — "a reference the target format itself
  executes (a memory file's `@path` import), resolved by path" — but the
  engine binds it to one kind: `Primitive::Directives` is constructed at
  exactly one site, `builtin_kind.rs:322` (`memory`), no `KindFactRow` path
  spells it (compose's primitive lowering carries no `directives` case, the
  SDK exports none), so an `@`-line in any other kind's body is extracted by
  nobody. Claude Code: "CLAUDE.md files can import additional files using
  `@path/to/import` syntax … Imported files can recursively import other
  files, with a maximum depth of four hops"
  (code.claude.com/docs/en/memory, retrieved 2026-09-22). The docs are
  **silent** on an `@`-line in a rule loaded *as a rule*, and that asymmetry
  is what makes this a model question rather than a bug: a file reached
  *through* an import has its own `@`-lines expanded whatever its kind, so
  `CLAUDE.md → @.claude/rules/r.md → @CLAUDE.md` is a ring the runtime walks
  and temper cannot see. `graph::acyclic` is scoped to the import relation
  (`graph.rs:245`) and shipped on the reachable memory ↔ memory half
  (09ad535a); both it and `reachable` miss the middle hop. The question the
  corpus must answer: is the directive relation **kind-scoped** (only a kind
  declaring a directive primitive carries executed references) or
  **target-scoped** (any file an import reaches carries them, whatever kind
  governs it, to the documented four-hop cap)? Candidates: (a) keep it
  kind-scoped and give the SDK a `directives` primitive an author may compose
  onto any kind, so the ring above becomes expressible by declaring it on
  `rule`; (b) follow the target — a directive edge's target is re-extracted
  for `@`-lines whatever kind governs it, matching the runtime, but an import
  target need not be a member at all, so the relation grows nodes outside the
  roster; (c) rule the middle hop out of scope, since it is undocumented for
  a rule loaded as a rule, and model only what the docs state. Session
  recommendation: **(a)** — `representation.md` "kind" already says a kind is
  data and its extractor is composed from that data, so kind-scoping is the
  standing model and the gap is an SDK one, while (b) puts non-members in the
  graph and (c) leaves a known ring unmodellable. The objection (a) must
  answer: the runtime expands the middle hop whether or not the author
  declared it, so a harness declaring nothing still carries a ring temper
  reports green — the mechanism is right and the *default* is wrong. No
  dependents; nothing is built on it until it is ruled.

- `(unmodeled-surface-registry)` — OPEN, live driver (refactor capture
  `build-unmodeled-surface-dormant`, filed at 2dba7c0c, re-verified on disk
  this tick). `coverage.unmodeled-surface` can no longer fire.
  `coverage_note::check` has exactly one production call site
  (`gate.rs:660`), handed `builtin_kind::definitions()` — the full built-in
  set, never a scope-filtered one, and never the `overlaid_builtin_kinds`
  sitting beside it — and both `KNOWN_SURFACES` rows are governed whole
  under it: `.claude/settings.json` by 0050's `settings` container
  (`builtin_kind.rs:552`), `.mcp.json` by `mcp-server`, whose collection
  spans the whole manifest (`coverage_note.rs:291`). So `whole` is true on
  every real invocation and `segment_coverage` answers `Full` every time.
  Measured at cefac0f0: a tmp harness carrying
  `.claude/settings.json = {permissions, env}` and
  `.mcp.json = {mcpServers, somethingElse}` — four present keys no segment
  kind governs — reported `coverage.checked` alone, zero findings. Both
  branches behind the verdict (`coverage_note.rs:146`, `:161`), the
  `segments`/`Segment` model (`builtin_kind.rs:51`) and
  `manifest_top_level_keys` (`:334`) exist only to decide something nothing
  reaches, and three fixtures withhold a built-in from scope to observe it
  (`tests/it/coverage_note.rs:93`, `:386`, `tests/it/check_cost.rs:413`) — two of
  them saying exactly that in their own comments, and a fourth asserts the
  rule's *absence* over the always-empty vec (`tests/it/hook_kind.rs:428`, an
  `.all()` no ruling can currently falsify). That is the vacuity class
  `engineering.md` "A green verdict is proven non-vacuous" names. The
  capture's subtraction list is narrowed by the re-verify: `with_locked_kinds`
  **survives** — its `governing_kinds` also feeds the
  `coverage.unclaimed-entry` strand (`coverage_note.rs:176`), where a locked
  custom kind's `governs` still suppresses a `.claude/` stray.
  What the corpus does not settle is what the advisory is *for* now.
  `builtins.md` "The coverage bar" speaks only to the vocabulary growing by
  documented capability; the one body sentence naming the posture — the
  supporting-doc bullet's "supporting files of other types remain unmodeled
  and are named as such, the `settings.json` partial-governance posture" —
  cites a precedent 0050 retired. Candidates. (a) **Retire it**: the rule,
  the `segments` column, `Segment`, `manifest_top_level_keys` and both
  branches go, `KNOWN_SURFACES` shrinks to the unclaimed-entry exclusion
  list, and the supporting-doc sentence needs a new precedent. (b) **Keep it
  and fix its classification**, which makes it non-vacuous on the registry it
  already has: `.mcp.json` has no container member at all — no kind
  fingerprints that file — so its `somethingElse` reaches no row, no
  projection input and no finding, where settings.json's residue is at least
  carried by 0050's container. Give `.mcp.json` a segment model (`mcpServers`
  its one governed segment, every other present key residue) and the measured
  case becomes a named gap, with no new external fact. (c) **Keep it and grow
  the registry** with a documented `.claude/` surface no built-in governs —
  needs a cited external fact this tick does not have, and "the vocabulary
  grows by documented capability" points the other way: a documented surface
  temper can model earns a *kind*, not a permanent advisory. Session
  recommendation: **(b)** — it is the only candidate that closes a measured
  silence rather than ratifying one, and it costs no capability. The
  objection (b) must answer: if the Claude Code docs schematize `.mcp.json`
  as exactly `{mcpServers}`, a key beside it is malformed input rather than a
  coverage gap, and (a) wins — that citation is the ruling's first input. No
  entry filed: the three rulings produce incompatible entries (delete the
  rule / re-segment `.mcp.json` / add a registry row) with no common
  shippable core. No dependents.

- `(empty-contract-unspellable)` — OPEN, no adopter driver (refactor capture
  `build-root-default-contract-fence`, filed at ca48168a; generalized on disk
  this tick). An authored **empty** clause array is unspellable: rows-or-default
  reads "no rows for this owner" as "the author declared nothing" and reinstates
  the embedded default, so `expect(kind, [])` and a root `contract: []` both
  compose the full built-in contract. One branch, written twice —
  `compose::builtin_contract` (`compose.rs:1424`) per kind and
  `compose::root_contract` (`:251`) for the root. `builtins.md` "Default
  contracts" promises the opposite: "overriding is array surgery in the language
  the author already writes — no layering rules, no precedence table", and "the
  built-ins are first-party instances of it, never a privileged form". The empty
  array is the one surgery the mechanism reverses, and the reversal is the
  privileged form that sentence disavows. The collision is sharper than a missing
  feature: the branch's own stated rationale is **forward compatibility** — "a
  lock committed before the root contract shipped still gets the shipped default
  rather than silence" (`compose.rs:246`) — and the lock, being row-shaped, gives
  "this lock predates the default" and "this author declared none" a single
  encoding. Candidates. (a) Give the lock an explicit discriminator (a
  contract-declared marker per kind row, and a root one), so absence stays the
  old-lock case and the empty array reaches the engine as itself. (b) Rule it
  intended and say so in one `builtins.md` sentence: a default contract is a
  **floor**, so the empty array is not an override but a no-op — no code, no
  column. (c) A sentinel `none()` clause — **rejected**: a predicate meaning "no
  predicates" is exactly the precedence table the section refuses. Session
  recommendation: **(a)** — the two questions the branch collapses are genuinely
  different, and (b) makes the corpus's own "never a privileged form" false for
  the one array surgery an author is most likely to try. The objection (a) must
  answer: no adopter has asked for the empty contract, so the 0035 evidence bar
  routes it to (b) until one does — and a new lock column is a migration plus a
  fourth thing every writer must set. No entry filed, no dependents:
  ROOT-DEFAULT-CONTRACT-SHIPS ships under today's rule either way.

- `(represented-harness-gate-upgrade)` — OPEN, live driver (842884f4's own
  stated deferral, measured on disk this tick). Since that commit temper's
  gate rides the program: `scaffold` mints one `hook` member per `GATE_HOOKS`
  row (`install.rs:204`) and `emit` is `.claude/settings.json`'s one writer.
  But `run_represented` (`:530`) lifts only when `harness.ts` is absent —
  `let scaffolded = if already_scaffolded { 0 } else { scaffold(…) }`
  (`:556`) — so a harness represented before that change, or one whose author
  deleted a gate hook module, has no member at those events. `gate_outcome`
  (`:747`) then answers `Conflicted` and `gate_installed` names it, forever:
  re-running install re-wires nothing. `adoption.md` "Install" promises
  "Re-running install converges, placements following the lock's current
  contents", and on the represented path a gate hook is no longer a placement
  install performs but a **member the lock carries**, so the sentence's
  subject no longer covers the case — that silence is the fork. Three
  candidates. (a) Install re-lifts: it mints the missing modules and appends
  their import + composition to `harness.ts`. Install is the one verb that
  writes program sources, so this breaks no emit fence — but it means editing
  a TypeScript file the author has since restructured, machinery temper does
  not have and would carry permanently. (b) **Report-only**: `Conflicted`
  grows a remedy — the module path to add and the one import line — and
  install writes nothing. (c) Install writes the missing
  `.temper/hooks/<Event>.ts` modules but never touches `harness.ts`, leaving
  the author one line to add; **rejected** — an unimported module in a
  represented program is exactly the unreached member `reached-from`
  (62d9ac0c) was built to indict, so the remedy would author the defect.
  Session recommendation: **(b)**, and the decisive argument is not the
  migration but the standing case: an author who deliberately deletes a gate
  hook — dropping the PostToolUse edge on a harness whose shell writes never
  touch a projection, say — must not have install silently re-add it on the
  next run. `Conflicted` on a removed member is the *correct* verdict; what is
  missing is only that it says nothing about what to do. The objection (b)
  must answer: a one-time migration for harnesses adopted before 842884f4 is
  then hand-work temper narrates but never performs, and adoption.md's
  "installs the tool whole" reads as a first-run-only promise. No entry
  filed: (a) and (b) produce incompatible entries (TS-editing machinery vs a
  report string) with no common shippable core, and plan does not pick among
  them. No dependents.
  **Premise widened 09-25** (this repo, re-measured on disk this tick): the
  silence is not `Conflicted`'s alone, and the rotted copy is not the
  hand-mirror's alone either. A member that *claims* the event but runs a stale
  spelling of temper's own command answers `SupersededByMember`, which
  `gate_installed` skips outright (`install.rs:668`) — right for an author
  running their own command, wrong for a copy that rotted. **Every** represented
  harness holds such a copy: `scaffold` writes the command in as a *literal*
  (`gate_hook_fields`, `:2061`), so the day `GUARD_COMMAND` or
  `SESSION_START_COMMAND` changes, an install-scaffolded member is exactly as
  stale as a hand-mirrored one and reports the same nothing. This repo reached
  that state by hand after 5820ad7b — its `PostToolUse` member ran the retired
  `temper check . --reporter session-start`, Claude Code rejected the row on
  every fire, `check` said nothing (friction drained at eea2e134) — and the
  scaffolded path reaches it on the next command change. So (b)'s report must
  cover both outcomes, and a fourth candidate joins. (d) **Remove the copy**:
  the SDK exports the gate commands, so a `hook` member imports rather than
  spells them — the shape the tap hooks already have, where `TAP_COMMAND` is the
  SDK's and no author writes it, and the pin makes that coherent (the SDK pins
  the binary at an exact version, `distribution.md` channel 2). The objection (d)
  must answer is already written into the code it would change: "the commands
  stay this module's constants — there is no SDK twin for them to drift against"
  (`install.rs:2019`). A twin is a second home for one string, and the gate
  holding the existing TS↔Rust family (`tests/it/seam_bindings_current.rs`)
  byte-compares generated *types*, never constants — so (d) ships a new seam or
  it ships the drift it set out to remove. Declined as its own shape: a registry
  of *retired* command spellings `check` greps for, which catches the class only
  one release late and leaves a graveyard of strings in the engine. The
  hand-mirror in this repo stays the dogfood's to absorb whichever way this
  rules.

- `(cross-source-edge-correlation)` — OPEN, live driver (GH #59). No
  predicate relates a property of one edge's source to a property of
  another edge's source when both edges meet at one member. The shape is
  `writer --writes--> target <--presents-- presenter --gatedBy-->
  condition`, and the defect it would catch is a gated presenter whose
  target has an ungated writer. Today's vocabulary misses it by
  construction: `degree` counts edges at one member, `membership` tests one
  field against a fixed set, and `reached-from` (0.0.19) follows
  reachability, never a correlation between two sources. The ruling is a
  `contract.md` "clause" addition with no spec section behind it, so it is
  human-authored, not derivable. The objection it must answer: a general
  path predicate is a query language, and the kernel grows one only when a
  narrower shape cannot cover the demand — for example "every sibling
  source into X over field F carries the edge G that the source over field
  H carries", which stays decidable and bounded. No dependents.

- `(command-reference-edge)` — OPEN, live driver (GH #35). A `/name` token
  in a skill's or supporting doc's prose cannot be told apart from a quoted
  user command or a foreign plugin's, which is why mention-routing it was
  declined 09-03 as a bug. What stays open is the opt-in: a typed edge
  field from a skill or supporting doc to a `command` member, resolved by
  the gate like any declared edge — the author states the reference rather
  than the extractor guessing it. Unruled: what the edge is called, and
  whether it may target a command the harness does not own (a plugin's).
  That second half is `(external-commitment)`'s own question — an
  addressable roster member committed elsewhere — so the two ruled apart
  would contradict each other. No dependents.

- `(surface-carriage-clause)` — OPEN, live driver (adopter harness audit,
  observed at 227b3bbb). A required `degree({incoming: {min: 1}})` passed
  for a standard because one path-scoped rule pointed at it, while the
  standard's content still reached no reader of that surface: degree counts
  an edge, never delivery. Candidate clause: a part tagged with a surface
  glob must be carried by some member whose channel fires on that glob —
  decidable, and sitting beside `reached-from` and `mention-reachable`
  rather than extending either. After 0061 a path channel fires on file
  tools only (`builtins.md`), so the clause's own wording must name which
  channels count as firing, or it silently re-asserts the reach 0061 just
  narrowed. No dependents.

- `(task-independent-fact-part)` — OPEN, live driver (adopter harness
  audit, observed at 227b3bbb). The kinds have nowhere for a
  task-independent fact — something a reader, reviewer or modeller must
  hold whatever they are doing — so in the field those facts land inside
  skills, whose trigger is writing, and a reader never meets them. The
  adopter proposes a **fact part**: a statement, what a reader must not
  conclude from it, and the surfaces it applies to, carried by a rule
  covering those surfaces. Unruled: whether that is a kind, a part shape on
  `rule`, or nothing temper owns — the spine rule (`intent.md`) keeps taste
  out of the tool, and "a fact a reader must know" is one step from
  content, which is the line the ruling has to draw. Sibling of
  `(surface-carriage-clause)`, from the same audit: a fact part with no
  carriage clause carries the same silence that fork names. No dependents.

- `(directive-backing-set-scope)` — OPEN, live driver (posture sweep at
  `src/compose.rs`, measured on disk this tick). What set answers "is this
  path a repository file" is unstated intent: `rg 'repo file|backed' specs/`
  returns one unrelated hit, yet the answer decides findings. Two consumers
  read it — `graph::classify_directives` (`graph.rs:1524`), where a resolved
  `@import` target absent from the set fires `graph.directive-unbacked`, and
  `dead_registration` (`:1377`), where a `paths-match` channel dies if no
  file in the set matches its glob. Today's answer is `compose::repo_file_set`
  (`compose.rs:1357`): a **second** whole-tree walk, on a second crate
  (`walkdir::WalkDir`, beside `import::discoverable_paths`'s `ignore`
  `WalkBuilder`), un-memoized, unfenced, and paid unconditionally on the
  floor. Measured in this worktree: 1409 files walked, of which 995 (71%) are
  gitignored build output under `target/`; a normal clone adds `.git/` and
  `node_modules/`, neither fenced. The raw semantics is deliberate — the site
  says "over-collected so an extra file can only suppress a finding, never
  forge one", and a unit test pins that a gitignored target counts as backed —
  but `Discovery`'s `local_governs = true` flavor already waives **both**
  presumptions (gitignore and `.temper/`) and is cached per run, so the two
  walkers differ only by the two fences `discoverable_paths`'s own narration
  declares hold "for every walk": `.git/`, and a nested governed root.
  Candidates. (a) Fold onto the cached local flavor — one walker, one home,
  memoized, already counted; the set loses `.git/` and sub-corpus files, so an
  `@import` into either becomes an unbacked-pointer finding and a glob
  matching only there dies. (b) Keep the raw walk and state in the corpus that
  the backing set is raw disk — then `discoverable_paths`'s "every walk" is
  wrong and must be re-scoped, and the unconditional unfenced walk stands at
  every session-open `check`. (c) Split by consumer grain: the directive half
  needs only k membership tests (`repo.contains` over the handful of cited
  targets), and the whole-set half is reached only where a root `reachable`
  clause binds (`live_members_count`'s doc: "at zero where no root `reachable`
  clause binds"), so the floor's whole-tree walk buys nothing for a harness
  declaring none. Session recommendation: **(c)**, then (a) for the surviving
  whole-set half — (c) removes an unconditional tree-scale cost for every
  adopter and is finding-neutral for a regular-file target, though a
  directory or symlink target differs (the walk keeps `is_file()` entries
  only, where `Path::is_file()` follows a symlink) and must be spelled. The
  objection (c) must answer: `(lazy-grounds)` already parks "resolve an
  address by stat rather than materialize a set" under the 0035 evidence bar,
  so ruling (c) here rules half of that fork's mechanism with no field driver
  — the two are ruled together or (c) waits. No dependents: the count pin
  shipped (c4a99757), so the walk's invocation count is now pinned at 1 per
  run — every candidate here moves that pinned number ((c) takes it to 0 where
  no root `reachable` clause binds), and the pin is what makes the move
  visible.

## Kept on purpose — deliberate asymmetries (re-read every tick)

Every asymmetry below is a **choice with a condition**, not a fact. When its
condition arrives, it is the next break. If work touches one, surface it.

- **A pack is a skill — no skill-package kind** (human-ruled 07-15, 39a4833;
  reaffirmed by 0025's Rejected list, 82c816e: "a separate skill-package or
  nesting kind for supporting docs — the built-in already owns the shape; a
  parallel kind would be the duplicate-surface disease"). The condition is a
  consumer who *cannot* express a pack with the built-in `skill` plus its
  nested reference documents. The 07-16 datum that looked like demand — the
  the field consumer `supportingDocs()` factory, minting one nested-root kind per
  skill directory — is **routed, not pending**: it was ergonomics standing in
  for a template fact the spec already declares and the SDK lacks.
  TEMPLATE-FILE-CHILD-FACT shipped that fact (794678f), 0027 (abe5d5d)
  resolved `(nested-file-child)`, and SKILL-NESTED-REFERENCE-DOCS **landed**
  (a7a8cc1): `skill` templates one file-child layer at its directory's
  markdown and `supporting-doc` is that layer's kind, verified on disk. So
  the factory now deletes against `skill` + `supporting-doc`, and this
  record's condition — a consumer who *cannot* express a pack with the two —
  is what a future pack argument must clear.

- **Default-contract auto-adoption** (a bare harness gets the built-in kinds
  checked with no assembly declaration) — kept for the zero-config front door;
  the engine embeds a built-in lock, the default contract in declaration shape,
  so a lockless harness is still fully gated (`specs/model/pipeline.md`, "The
  lock"). Data, not code.

- **Format implementations are engine code** (the frontmatter adapter, the
  `json-document` reader beside it since 3ed8d2b, and `toml-document` since
  09ef5ea) — kept because an external format's mechanics are temper's to
  implement once; the kind that selects them is data
  (`specs/model/representation.md`, "kind": a kind is data, its extractor
  composed from that data). Grows only by deliberate addition, and each of
  the inventory's two additions was exactly that. The third entry sharpened
  the record rather than straining it: `toml-document` is a **read face with
  no write twin**, so `project_bytes` now returns `Option<String>` over an
  exhaustive `Format` match — a format that cannot be written refuses at the
  writer rather than inheriting a fall-through. The next format answers that
  match by construction, which is what keeps "deliberate" mechanical here.

- **Stale cites: intra-doc links are gated, prose rides.** A doc-comment
  cross-reference that drifts is temper's own no-drift thesis turned inward.
  Broken intra-doc links are **gated for public and private items alike**:
  crate-level `#![deny(rustdoc::broken_intra_doc_links)]` plus
  `cargo doc --no-deps --document-private-items --quiet` at afterMerge
  (`.flume/chain.ts`'s `docGate` — re-verified on disk 2026-08-26, this tick:
  24b22045 added the flag and fixed the 8 sites it surfaced, draining
  `.flume/friction/plan-private-item-doc-link-gate.md`). The
  `rustdoc::private_intra_doc_links` lint (a public doc linking to a private
  item) stays advisory, unchanged. **Its scale, measured 2026-09-28 (this
  tick, both sides run on disk): 98 before `cc6eb974`, 103 after** — the
  record has carried no number until now, and the choice reads differently at
  103 than at the single digits a reader would assume. The growth is
  *structural*, not drift: narrowing an unearned `pub` (`engineering.md`, "An
  export earns its consumer") mints one warning per public doc that linked the
  name, so the visibility campaign and this asymmetry are coupled — every
  future narrow adds to the count, and `cc6eb974`'s own body mis-stated the
  baseline as seven. The gate is unaffected (advisory, `exit 0`) and the
  links stay navigable, which is the choice; what is new is that its cost
  grows monotonically with work the queue actively wants done. The condition
  for the next break: a reader who cannot find a real broken link among the
  advisory ones, or a decision to spell these links `crate::…`-qualified at
  the narrow rather than leave them. Prose staleness no linter can check — a
  "sole consumer" claim, a line-number pointer, a stale invariant paragraph —
  **rides** the next entry that opens the file and discharges when that entry
  names it (never a standalone entry), and is tracked **nowhere**: the
  per-instance ledger was itself the per-tick context tax this rule exists to
  avoid. The 2026-07-23 sweep cleared the standing backlog (23 links, 13 prose
  cites) and set the public-item gate; 24b22045 closed the private-item gap;
  git history holds the rest.

- **`.flume/` is ungoverned by temper** — the machine that builds temper is not
  yet under its gate; a candidate governed corpus once the custom-kind story
  proves end to end (`specs/model/representation.md`, "Reach"). Narrowed
  2026-07-09: the existence half of `.flume/prompts/{plan,build}.md`'s two
  `.claude/` pointers (`pending-entry` rule, `capture-friction` skill) is now
  graph-tracked — `harness.ts` declares both as `required` assembly
  requirements, each member `satisfies`-links to its own (a real
  `requires`/`satisfies` edge needs no `.flume/`-side kind; `emit`/`check`
  now refuse if either loses its satisfier). What remains genuinely
  ungoverned: the prompts' prose *spells the identifier* outside any gate —
  a member rename moves the graph edge with it but leaves the prompt's text
  stale-but-harmless (neither trigger mechanism reads the prose).
  **Re-armed 2026-07-18** (was: kept as cosmetic): the operating layer
  grew past the narrowing's premise — the amendments channel (0044), the
  protocol's slit enumeration, and the sweep-frontier mechanics now span
  prompts, rules, and READMEs as hand-synchronized restatements, the
  drift class temper gates. Organizing it under the dogfood is the
  ledgered next-session focus (interactive-session work, not a pending
  entry — the flume harness is outside build's fence).

- **`docs/` is candidate intent, not intent** — human territory,
  fence-excluded; plan never reads a horizon entry as intent.
