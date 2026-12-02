import { blocks, input } from "@dtmd/temper";
import { contractOf, invariantOf, orient, playbook, standard } from "@dtmd/temper/patterns";

/**
 * The engineering posture: how code enters this repository, as one playbook. Each invariant
 * is typed with its rule, why, tell and holder; the rule's list is the contract derived from
 * them, so the summary cannot disagree with the topics. The rule loads when a session reads a
 * file in the trees they govern; each topic is a standard the skill routes to, and the
 * sweep's posture pages.
 */
const inv_oneJobOneHome = invariantOf({
  key: "one-job-one-home",
  rule: `One job, one home: extend the existing surface before adding one.`,
  title: `One job, one home`,
  why: `- A job the tree already performs is extended where it lives, never
  reimplemented beside itself. Before adding a function, module, or helper,
  search for the existing surface; the priority is delete or subsume, then
  extend the existing surface, then generalize a near-duplicate, then —
  last — add new.
- A new surface beside a near-duplicate names, in the commit body, the
  existing surface considered and why it did not fit.
- A second implementation of one job — two matchers, two normalizers, two
  encoders — is residue, fileable against this section whenever no pending
  entry consolidates it.
- A fact some data already carries is never spelled again by hand. A hand
  spelling beside its source is the same residue, and it folds into a
  derivation.
- Consolidation is a byproduct of the loop. Every neighborhood a change
  touches is swept against this page, and the residue found there is
  filed as a fold. A fold keeps the behavior its pinned tests hold, and it
  lands net-negative in the domain it folds.
- Test scaffolding is a surface too: shared fixtures and builders live in
  one home (\`tests/it/common\`), never copy-pasted per file.`,
  tell: `two functions doing one job under different names; a count or list
in prose that a structure already knows ("seven families"); a value built by
hand beside its builder; a "keep in sync" or "mirror of" comment, which is
usually a downgrade's tell.`,
  holder: { says: `the sweep's read, which is review.`, by: ["review"] },
});

const inv_librariesFirst = invariantOf({
  key: "libraries-first",
  rule: `Libraries before hand-rolls.`,
  title: `Libraries before hand-rolls`,
  why: `- Where a crate in the sanctioned set (CLAUDE.md, "Tech stack") carries the
  mechanic — directly or transitively — adopt it; a hand-rolled
  reimplementation of a solved mechanic is the same residue class.
  Expanding the sanctioned set is a human call, proposed through the inbox.
- The exception is pinned semantics: where the corpus fixes exact behavior
  (byte-fidelity round-trips, charset mechanics), the implementation
  follows the corpus, and a library is adopted only where its semantics
  match the pinned contract.`,
  tell: `a hand-rolled glob, walk, parse or diff where a sanctioned crate
carries the mechanic.`,
  holder: { says: `review; the sanctioned set in CLAUDE.md.`, by: ["review"] },
});

const inv_sharedConcept = invariantOf({
  key: "shared-concept",
  rule: `A shared concept is one type.`,
  title: `A shared concept is one type`,
  why: `Grounded in the field: every cross-feature defect the first consumer
harvest surfaced was a consumer iterating a **partial enumeration of a
shared concept** after a producer widened it — a parallel vec beside
the canonical edge set, an XOR branch where template layers are a
union, a deletable class the ledger never learned. The treatment is
shape, so it lives here:

- A new fact-shape enters a shared concept as a **variant of the one
  shared type, never a parallel structure**. The engine's shared
  enumerations — edges, members, template layers, lock rows, deletable
  things, discoverable paths — each have exactly one type, and a
  private partial copy of one is residue fileable against this section.
- Consumers of a shared enumeration hold **exhaustive matches**, so a
  new variant refuses to compile until every judge answers it — the
  \`Format\`/\`project_bytes\` precedent: the next variant answers the
  match by construction. A \`_\` arm over a shared concept is a seam
  defect waiting for its field report.
- An entry that widens a shared enumeration names that enumeration's
  **other consumers** in its own files[] — "who else reads this set?"
  is derivation's question, never the consumer's bug report.`,
  tell: `a \`_\` arm over a shared enumeration; a parallel vec or struct
beside the canonical one; an entry that widens an enumeration without naming
its other consumers.`,
  holder: { says: `exhaustive matches (the compiler) where a
match exists, and review elsewhere.`, by: [{ compiler: input(import.meta.url, "../../src/drift.rs") }, "review"] },
});

const inv_derivedState = invariantOf({
  key: "derived-state",
  rule: `Derived state is computed, never stored beside its source.`,
  title: `Derived state is computed, never stored beside its source`,
  why: `A value computable from existing state enters the tree as a
computation, never a second stored field kept in sync by discipline —
two copies of one truth is the shared-concept disease in miniature,
and sync is a bug class no compiler checks. The product already holds
this bar for its own artifacts (\`pipeline.md\`, "Emit": derived facts
are computed, never authored twice); the code holds it for itself.
Caching a derivation is the sanctioned exception, taken for a measured
cost (per the cost section's measure-first bar), and a cache is one
home with one invalidation — never ad-hoc copies at call sites.`,
  tell: `two fields updated together; a sync step; a cache with more than
one invalidation.`,
  holder: { says: `review.`, by: ["review"] },
});

const inv_fixAtTheMechanism = invariantOf({
  key: "fix-at-the-mechanism",
  rule: `The fix lands at the mechanism.`,
  title: `The fix lands at the mechanism`,
  why: `A special case layered on shared infrastructure — a path carve-out in
generic code, a kind-name test inside a kind-generic judge, a flag
threaded through to exempt one caller — is the signature of a change
pitched too shallow. The preferred fix generalizes the mechanism until
the case stops being special: the discovery override precedent was not
"also read this one gitignored path" but "a committed kind's declared
claim overrides discovery's presumptions, for exactly its scope."

- A branch on a *specific instance* inside code that is otherwise
  generic over its type is residue fileable against this section.
- A divergence that genuinely is the right depth — a documented
  per-instance fact of the external format, like the hooks
  collection's deeper nesting — is declared and cited at the site,
  never left looking like an accident.`,
  tell: `a branch on one kind's name or one path literal inside code
generic over its type.`,
  holder: { says: `review.`, by: ["review"] },
});

const inv_gauntlet = invariantOf({
  key: "gauntlet",
  rule: `The gauntlet corpus holds every composition the model claims legal.`,
  title: `The gauntlet corpus`,
  why: `Single-feature fixtures cannot find composition seams; the field
harvests that surfaced them came from a real corpus using feature
*combinations*. One in-tree kitchen-sink fixture harness holds every
composition the model claims legal — composed bodies over templated
hosts, embedded edges with scopes on both endpoints, partially-declared
manifests, local members under ignore rules — with \`check\` and \`emit\`
snapshot-tested over it. A feature entry that adds a composable surface
extends the gauntlet where its feature meets the existing ones: each
addition pays its composition cost once, at ship time, instead of in a
consumer's repo later.`,
  tell: `a composable surface shipped with single-feature fixtures only.`,
  holder: { says: `the gauntlet's \`check\` and \`emit\` snapshots.`, by: [{ test: input(import.meta.url, "../../tests/it/gauntlet.rs") }] },
});

const inv_costScale = invariantOf({
  key: "cost-scale",
  rule: `Cost scale is hoisted, and pinned by count: a run reads each input once, through one owner.`,
  title: `Cost scale is hoisted, and pinned by count`,
  why: `Work that scales with the consumer's input — tree walks, file reads,
glob compilations — is hoisted by design: whole-input work computes
once per run and is shared, never recomputed per kind, member, or call
site. The expectation is enforced the only way this repository enforces
expectations — decidably:

- **A run reads each input once, through one owner.** A verb invocation
  holds one owner per input it judges (the tree's file index, a file's
  bytes, the parsed lock), and every judge, reporter and verb branch reads
  through that owner, never from disk. The owner fills an input on first
  use, so a verb pays only for what it reaches, and a run that writes
  reads its own writes back through it. The discovery index is built in
  one place behind the fences every discovery reader shares: the ignore
  rules, \`.git/\`, and a nested governed root. A kind that claims ignored
  documents reads them under its own locus, never by a whole-tree walk with
  the rules waived. A reader the contract holds to raw disk (a path-resolved
  edge) keeps raw disk, and reads only as far as the paths it resolves
  reach. Where an input has no owner yet, the work that first needs one
  builds it rather than adding another reader.
- **The pin is a count, never a clock.** A test asserts the work count
  per verb, taken at the owners rather than at one mechanism's counter,
  which a second mechanism walks past: one index per run, one pass over it
  serving every kind, one matcher per glob, no file opened twice —
  deterministic and machine-independent, where a wall-clock
  threshold is the gate that cries wolf. Timing stays a manual signal a
  human reads; the field's session experience is the true bar, and no
  corpus number stands in for it.
- **Diagnosis is measure-first.** When the field reports a cost, a
  generated fixture — synthetic input at consumer scale, built at test
  time, never committed — names where the cost concentrates before any
  cut; the numbers pick the cut, never the guess, and the fix lands
  with its count-pin.`,
  tell: `a walk, read or glob compile inside a per-member or per-kind loop;
a wall-clock threshold in a test.`,
  holder: { says: `count pins.`, by: [{ test: input(import.meta.url, "../../tests/it/check_cost.rs") }] },
});

const inv_nonVacuous = invariantOf({
  key: "non-vacuous",
  rule: `A green verdict is proven non-vacuous.`,
  title: `A green verdict is proven non-vacuous`,
  why: `Three field incidents in one week were the same silence: a judge whose
input set collapsed to zero kept passing — a test asserting over a
derivation that yielded nothing, a bound reachability clause ranging
over an emptied edge family, a coverage advisory classifying a registry
instead of the file it spoke about. Loud-or-nothing (intent.md,
invariant 6) gets its code-level enforcement here:

- **A vacuity pin rides every judge test**: the fixture asserts the
  judged set was populated — \`n > 0\` of the thing the test exists to
  judge — before asserting the verdict. A test that passes over zero of
  its subject is not a test, and is residue fileable against this
  section.
- A judge whose selection may be legitimately empty asserts the empty
  case **explicitly**, in its own test — vacuous-by-design is spelled,
  never inherited.`,
  tell: `a judge test with no populated-set assertion before its verdict.`,
  holder: { says: `vacuity pins, and review where one is missing.`, by: ["review"] },
});

const inv_readerReports = invariantOf({
  key: "reader-reports",
  rule: `A reader refuses or reports what it consumes.`,
  title: `A reader refuses or reports what it consumes`,
  why: `A reader that consumes a key owns what it read. A value it consumes into no
member, no field and no finding is a silent drop, and a regenerate that
writes the document back without it destroys the author's bytes. Every
consumed value lands somewhere a verdict can see: a member, an opaque field,
or a finding naming it.`,
  tell: `a key a reader marks consumed on a path that yields no member,
field or finding.`,
  holder: { says: `a reader test per consumed key over a malformed value, and
review where one is missing.`, by: ["review"] },
});

const inv_fixShipsItsTest = invariantOf({
  key: "fix-ships-its-test",
  rule: `A fix ships the test that would have caught it.`,
  title: `A fix ships the test that would have caught it`,
  why: `The cost section's "lands with its count-pin," generalized past
performance: every defect fix includes a test that **fails on the
pre-fix tree** — a walk fix with its walk-count pin, a seam fix with
its gauntlet cell, a false green with its real assertion. The entry's
tests[] names it and the commit body says what it pins. A fix whose
regression genuinely cannot be pinned decidably says so out loud in the
commit body — the named exception, never the default.`,
  tell: `a fix whose tests pass on the pre-fix tree.`,
  holder: { says: `the tests
judge (\`named lines\`).`, by: ["review"] },
});

const inv_seamGate = invariantOf({
  key: "seam-gate",
  rule: `A seam gate reads what the real writer wrote.`,
  title: `A seam gate reads what the real writer wrote`,
  why: `A gate whose claim is "the two sides of a seam agree" proves nothing
when both sides come from the same hand: comparing a writer's bytes
against its own prior bytes pins self-agreement, and driving the
reader over hand-authored counterpart rows re-authors the writer's
vocabulary by the tester's hand. Either way a one-sided respell ships
green — a shipped release paid for this when a wire label its writer
serialized in one spelling and its reader demanded in another passed
both a writer-vs-writer byte pin and a hand-rowed reader suite.

- **An agreement gate drives the real writer's output through the real
  reader** — the actual producer runs and the actual consumer decodes
  what it wrote, however much cheaper the hermetic fixture would be
  (\`tests/it/builtin_lock_frozen.rs\` is the shape: a live SDK emit,
  decoded by the engine reader).
- **The scope is agreement claims, only.** Refusal and shape tests
  keep their hand-authored input — a real writer cannot produce the
  malformed row a reader's refusal is tested on. A hand fixture is the
  tool for "the reader refuses X", never for "writer and reader
  agree".`,
  tell: `an agreement test fed hand-authored rows.`,
  holder: { says: `real-writer
seam tests (\`builtin_lock_frozen.rs\` is the shape).`, by: [{ test: input(import.meta.url, "../../tests/it/builtin_lock_frozen.rs") }] },
});

const inv_exportEarnsConsumer = invariantOf({
  key: "export-earns-consumer",
  rule: `An export earns its consumer.`,
  title: `An export earns its consumer`,
  why: `Public surface with no consumer is residue: an export born as
scaffolding outlives its scaffold and becomes API someone must
excavate later. Grep-verifiable, so the sweep holds it mechanically:

- An SDK root export, a \`pub\` item, a widened \`pub(crate)\` — each needs
  a caller outside its own module (a test counts), **or a re-export
  from the package's public entry point** (\`sdk/src/index.ts\`) — the
  entry point is itself the consuming edge for a symbol shipped as
  public API; a pre-adoption library's downstream callers are real even
  when none live in this repo yet. Zero-consumer surface is fileable
  against this section only when neither condition holds.
- A seam opened for a planned second consumer carries that consumer's
  name at the export site; when the plan dies, the export dies with it.`,
  tell: `a \`pub\` item or SDK export with no caller outside its module and
no public re-export.`,
  holder: { says: `the sweep's grep, a mechanical read.`, by: ["review"] },
});

const inv_narration = invariantOf({
  key: "narration",
  rule: `Narration is the ladder's bottom rung.`,
  title: `Narration is the ladder's bottom rung`,
  why: `Every check lives at the most deterministic layer that can express it —
a type, then a test or pin, then a clause, and only at the bottom,
prose. A doc comment is where intent lives **while nothing mechanical
can hold it yet**, and its adjacency is the point: it loads exactly
when an agent opens the code it governs, and it moves in the same diff
as that code (measured: remote narration rots in days, adjacent
narration held). Three grades:

- **Cited external facts stay at point of use, permanently** — the
  collaboration rule already requires the cite at the claim.
- **Intent commitments** no rung above can express — declared
  leniencies, deliberate directions, cross-boundary co-ownership —
  are the local spec, warranted as long as they stay inexpressible.
- **Promoted scaffolding shrinks.** When a property gains its pin,
  type, or clause, the prose that hand-held it shrinks to a pointer
  **in the promoting commit** — narration is a queue for the ladder,
  never an archive beside it. Prose asserting a property a test now
  pins, and behavioral paraphrase of code an agent reads directly,
  are residue fileable against this section.`,
  tell: `prose asserting what a pin already holds; a paraphrase of code an
agent reads directly; a doc claim the model retired.`,
  holder: { says: `review.`, by: ["review"] },
});

const inv_flatTree = invariantOf({
  key: "flat-tree",
  rule: `The tree stays flat.`,
  title: `The tree stays flat`,
  why: `\`src/\` is a flat module list and stays one. The evidence-backed modern
practice for this size class is flat-over-nested — "even comparatively
large lists are easier to understand at a glance than even small
trees," and tree structure deteriorates where flat lists cannot
(matklad, "Large Rust Workspaces", retrieved 2026-07-17). A split
lands as a new flat module; directories are not adopted ahead of a
genuine multi-crate need, which no part of the tree has.`,
  tell: `a directory under \`src/\`.`,
  holder: { says: `nothing yet.`, by: ["none"] },
});

const inv_providerFace = invariantOf({
  key: "provider-face",
  rule: `The provider face is data.`,
  title: `The provider face is data`,
  why: `The product thesis as a dependency rule: the engine is generic, and
Claude Code is data it loads (\`builtin\`, \`builtin_kind\` — the shipped
kinds and their cited format facts). The model (\`kind\`, \`contract\`)
compiles without knowing Claude Code exists, and a documented provider
fact — a kind name, a locus, a payload schema — lives in the provider
face, never as a literal elsewhere: that is the knowledge-form of the
same dependency, invisible to the import graph. A second provider is a
new data set, never a new engine.

The SDK mirrors the seam: \`builtins\` + \`claude-code\` are the provider
face of the authoring layer, and \`generated/\` is the machine-written
ts-rs boundary between the two languages.`,
  tell: `a Claude Code fact spelled as a literal outside \`builtin\` or \`builtin_kind\`.`,
  holder: { says: `nothing yet.`, by: ["none"] },
});

const invariants = [inv_oneJobOneHome, inv_librariesFirst, inv_sharedConcept, inv_derivedState, inv_fixAtTheMechanism, inv_gauntlet, inv_costScale, inv_nonVacuous, inv_readerReports, inv_fixShipsItsTest, inv_seamGate, inv_exportEarnsConsumer, inv_narration, inv_flatTree, inv_providerFace];

export const playbook_engineering = playbook({
  name: "engineering",
  description:
    "The engineering posture of this repository: each invariant code must hold, with its tell and its holder. Use before adding a function, module, helper, walk, read, cache, type, export, test or comment under src/, tests/ or sdk/, and when a sweep or review cites one of its sections.",
  trigger: { paths: ["src/**", "tests/**", "benches/**", "sdk/**", "build.rs"] },
  satisfies: { rule: ["engineering-standard"] },
  facts: blocks(
    orient("title", "# Engineering posture"),
    orient(
      "ladder",
      `How code enters this repository. Each line below is an invariant, and the
engineering skill holds its full section: its **tell** (the observable sign of
a break at one place) and its **holder** (the strongest thing that holds it
today, on the ladder: a type, then a test or pin, then a clause, then prose and
review). A **misfit** is code the next holder up would refuse. A **downgrade**
is a fix that holds the property lower than before, and is residue.`,
    ),
    contractOf("posture", invariants),
  ),
  topics: [
    { name: "one-job-one-home", when: "adding a function, module, helper or test fixture", prose: standard({ invariants: [inv_oneJobOneHome] }) },
    { name: "libraries-first", when: "about to hand-roll a glob, walk, parse or diff", prose: standard({ invariants: [inv_librariesFirst] }) },
    { name: "shared-concept", when: "widening a shared enumeration or adding a parallel struct", prose: standard({ invariants: [inv_sharedConcept] }) },
    { name: "derived-state", when: "storing a value another value already determines", prose: standard({ invariants: [inv_derivedState] }) },
    { name: "fix-at-the-mechanism", when: "fixing a defect one kind or one path exposed", prose: standard({ invariants: [inv_fixAtTheMechanism] }) },
    { name: "gauntlet", when: "shipping a surface that composes with existing ones", prose: standard({ invariants: [inv_gauntlet] }) },
    { name: "cost-scale", when: "adding a walk, a file read, a parse or a glob compile", prose: standard({ invariants: [inv_costScale] }) },
    { name: "non-vacuous", when: "writing a test that asserts a verdict", prose: standard({ invariants: [inv_nonVacuous] }) },
    { name: "reader-reports", when: "adding a reader that consumes a key", prose: standard({ invariants: [inv_readerReports] }) },
    { name: "fix-ships-its-test", when: "fixing a bug", prose: standard({ invariants: [inv_fixShipsItsTest] }) },
    { name: "seam-gate", when: "testing agreement across the SDK and engine seam", prose: standard({ invariants: [inv_seamGate] }) },
    { name: "export-earns-consumer", when: "adding a pub item or an SDK export", prose: standard({ invariants: [inv_exportEarnsConsumer] }) },
    { name: "narration", when: "writing a comment, a doc header or other prose", prose: standard({ invariants: [inv_narration] }) },
    { name: "flat-tree", when: "adding a module or a directory under src/", prose: standard({ invariants: [inv_flatTree] }) },
    { name: "provider-face", when: "naming a Claude Code fact outside the provider face", prose: standard({ invariants: [inv_providerFace] }) },
  ],
});

/** The `one-job-one-home` topic, which other members cite. */
export const topic_oneJobOneHome = playbook_engineering.topics.find((topic) => topic.name === "one-job-one-home")!;
