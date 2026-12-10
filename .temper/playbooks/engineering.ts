import { input, tool } from "@dtmd/temper";
import { direct, doc, invariantOf, orient, playbook, sectionOf, standard } from "@dtmd/temper/patterns";

/**
 * The engineering posture: how code enters this repository, as one playbook. Each invariant
 * is typed with its rule, why, tell and holder. A binding statement an invariant entails is a
 * directive in its standard, never a bullet in its why. Every topic is a standard, so the
 * playbook emits its rule alone, carrying the standards whole: the rule loads when a session
 * reads a file in the trees they govern, and it is the sweep's posture page.
 */

/** The tool a test or compiler holder runs: an invariant it holds draws its `check` edge here. */
export const cargo = tool({ system: "cargo" });

/**
 * flume, whose judge runs each build entry's test lines on the merge and the base. It is the
 * repository's own dependency (the root `pnpm-lock.yaml` pins it), never the program's.
 */
export const flume = tool({ package: "@dtmd/flume", bin: "flume", project: "." });

/** pnpm, which runs the SDK's gate (`pnpm --dir sdk test`): strict `tsc`, then `node --test`. */
export const pnpm = tool({ system: "pnpm" });

const serves = "root/requirement/engineering-standard";

const inv_oneJobOneHome = invariantOf({
  key: "one-job-one-home",
  title: "One job, one home",
  rule: "One job, one home: extend the existing surface before adding one.",
  why: "A job the tree already performs, performed again beside itself, is two homes to keep in step and the first place a defect hides.",
  tell: `two functions doing one job under different names; a count or list
in prose that a structure already knows ("seven families"); a value built by
hand beside its builder; a "keep in sync" or "mirror of" comment, which is
usually a downgrade's tell.`,
  held: { review: "the sweep's read." },
  serves,
});

const inv_librariesFirst = invariantOf({
  key: "libraries-first",
  title: "Libraries before hand-rolls",
  rule: "Libraries before hand-rolls.",
  why: "A hand-rolled reimplementation of a solved mechanic is the same residue class as a second home for one job.",
  tell: `a hand-rolled glob, walk, parse or diff where a sanctioned crate
carries the mechanic.`,
  held: { review: "review; the sanctioned set in CLAUDE.md." },
  serves,
});

const inv_sharedConcept = invariantOf({
  key: "shared-concept",
  title: "A shared concept is one type",
  rule: "A shared concept is one type.",
  why: `Every cross-feature defect the first consumer harvest surfaced was a consumer
iterating a **partial enumeration of a shared concept** after a producer widened
it: a parallel vec beside the canonical edge set, an XOR branch where template
layers are a union, a deletable class the ledger never learned. The treatment is
shape, so it lives here.`,
  tell: `a \`_\` arm over a shared enumeration; a parallel vec or struct
beside the canonical one; an entry that widens an enumeration without naming
its other consumers.`,
  held: {
    check: cargo,
    in: input(import.meta.url, "../../src/drift.rs"),
    says: "exhaustive matches (the compiler) where a match exists, and review elsewhere.",
  },
  serves,
});

const inv_derivedState = invariantOf({
  key: "derived-state",
  title: "Derived state is computed, never stored beside its source",
  rule: "Derived state is computed, never stored beside its source.",
  why: `Two copies of one truth is the shared-concept disease in miniature, and sync
is a bug class no compiler checks. The product already holds this bar for its own
artifacts (\`pipeline.md\`, "Emit": derived facts are computed, never authored
twice); the code holds it for itself.`,
  tell: `two fields updated together; a sync step; a cache with more than
one invalidation.`,
  held: { review: "review." },
  serves,
});

const inv_fixAtTheMechanism = invariantOf({
  key: "fix-at-the-mechanism",
  title: "The fix lands at the mechanism",
  rule: "The fix lands at the mechanism.",
  why: `A special case layered on shared infrastructure (a path carve-out in generic
code, a kind-name test inside a kind-generic judge, a flag threaded through to
exempt one caller) is the signature of a change pitched too shallow. The
discovery override precedent was not "also read this one gitignored path" but "a
committed kind's declared claim overrides discovery's presumptions, for exactly
its scope."`,
  tell: `a branch on one kind's name or one path literal inside code
generic over its type.`,
  held: { review: "review." },
  serves,
});

const inv_gauntlet = invariantOf({
  key: "gauntlet",
  title: "The gauntlet corpus",
  rule: "The gauntlet corpus holds every composition the model claims legal.",
  why: `Single-feature fixtures cannot find composition seams; the field harvests that
surfaced them came from a real corpus using feature *combinations*. Each addition
pays its composition cost once, at ship time, instead of in a consumer's repo
later.`,
  tell: "a composable surface shipped with single-feature fixtures only.",
  held: { check: cargo, in: input(import.meta.url, "../../tests/it/gauntlet.rs"), says: "the gauntlet's `check` and `emit` snapshots." },
  serves,
});

const inv_costScale = invariantOf({
  key: "cost-scale",
  title: "Cost scale is hoisted, and pinned by count",
  rule: "Cost scale is hoisted, and pinned by count: a run reads each input once, through one owner.",
  why: `Work that scales with the consumer's input (tree walks, file reads, glob
compilations) is hoisted by design: whole-input work computes once per run and is
shared, never recomputed per kind, member, or call site. The expectation is
enforced the only way this repository enforces expectations: decidably.`,
  tell: `a walk, read or glob compile inside a per-member or per-kind loop;
a wall-clock threshold in a test.`,
  held: { check: cargo, in: input(import.meta.url, "../../tests/it/check_cost.rs"), says: "count pins." },
  serves,
});

const inv_nonVacuous = invariantOf({
  key: "non-vacuous",
  title: "A green verdict is proven non-vacuous",
  rule: "A green verdict is proven non-vacuous.",
  why: `Three field incidents in one week were the same silence: a judge whose input set
collapsed to zero kept passing. Loud-or-nothing (intent.md, invariant 6) gets its
code-level enforcement here.`,
  tell: "a judge test with no populated-set assertion before its verdict.",
  held: { review: "vacuity pins, and review where one is missing." },
  serves,
});

const inv_readerReports = invariantOf({
  key: "reader-reports",
  title: "A reader refuses or reports what it consumes",
  rule: "A reader refuses or reports what it consumes.",
  why: `A value a reader consumes into no member, no field and no finding is a silent
drop, and a regenerate that writes the document back without it destroys the
author's bytes. Every consumed value lands somewhere a verdict can see: a member,
an opaque field, or a finding naming it.`,
  tell: `a key a reader marks consumed on a path that yields no member,
field or finding.`,
  held: { review: "a reader test per consumed key over a malformed value, and review where one is missing." },
  serves,
});

const std_entryTestsRedOnBase = invariantOf({
  key: "entry-tests-red-on-base",
  title: "A build entry's test lines fail on the base",
  rule: "Every `tests[]` line of a build entry names a test that passes on the merged tree and fails on the base.",
  tell: "a `tests[]` line the judge reports green on the base, or unnamed.",
  held: {
    check: flume,
    in: input(import.meta.url, "../../.flume/runner.mjs"),
    says: "flume's judge, through the runner that finds each line's test.",
  },
});

const inv_fixShipsItsTest = invariantOf({
  key: "fix-ships-its-test",
  title: "A fix ships the test that would have caught it",
  rule: "A fix ships the test that would have caught it.",
  why: `The cost section's "lands with its count-pin," generalized past performance: a
walk fix with its walk-count pin, a seam fix with its gauntlet cell, a false green
with its real assertion.`,
  tell: "a fix whose tests pass on the pre-fix tree.",
  held: {
    standards: [std_entryTestsRedOnBase],
    review: "the read of a fix landed by hand, which no judge runs.",
  },
  serves,
});

const inv_seamGate = invariantOf({
  key: "seam-gate",
  title: "A seam gate reads what the real writer wrote",
  rule: "A seam gate reads what the real writer wrote.",
  why: `A gate whose claim is "the two sides of a seam agree" proves nothing when both
sides come from the same hand: a writer's bytes compared against its own prior
bytes pin self-agreement, and a reader driven over hand-authored rows re-authors
the writer's vocabulary by the tester's hand. A shipped release paid for this
when a wire label serialized in one spelling and read in another passed both.`,
  tell: "an agreement test fed hand-authored rows.",
  held: {
    check: cargo,
    in: input(import.meta.url, "../../tests/it/builtin_lock_frozen.rs"),
    says: "real-writer seam tests (`builtin_lock_frozen.rs` is the shape).",
  },
  serves,
});

const inv_exportEarnsConsumer = invariantOf({
  key: "export-earns-consumer",
  title: "An export earns its consumer",
  rule: "An export earns its consumer.",
  why: `Public surface with no consumer is residue: an export born as scaffolding
outlives its scaffold and becomes API someone must excavate later. It is
grep-verifiable, so the sweep holds it mechanically.`,
  tell: `a \`pub\` item or SDK export with no caller outside its module and
no public re-export.`,
  held: { review: "the sweep's grep, a mechanical read." },
  serves,
});

const inv_narration = invariantOf({
  key: "narration",
  title: "Narration is the ladder's bottom rung",
  rule: "Narration is the ladder's bottom rung.",
  why: `Every check lives at the most deterministic layer that can express it: a type,
then a test or pin, then a clause, and only at the bottom, prose. A doc comment is
where intent lives **while nothing mechanical can hold it yet**, and its adjacency
is the point: it loads exactly when an agent opens the code it governs, and it
moves in the same diff as that code (measured: remote narration rots in days,
adjacent narration held).`,
  tell: `prose asserting what a pin already holds; a paraphrase of code an
agent reads directly; a doc claim the model retired.`,
  held: { review: "review." },
  serves,
});

const inv_flatTree = invariantOf({
  key: "flat-tree",
  title: "The tree stays flat",
  rule: "The tree stays flat: `src/` is a flat module list, and a split lands as a new flat module.",
  why: `The evidence-backed modern practice for this size class is flat-over-nested:
"even comparatively large lists are easier to understand at a glance than even
small trees," and tree structure deteriorates where flat lists cannot (matklad,
"Large Rust Workspaces", retrieved 2026-07-17). Directories are not adopted ahead
of a genuine multi-crate need, which no part of the tree has.`,
  tell: "a module directory under `src/`: a `.rs` file below its top level. An asset a module embeds (`bundled_reference/`) splits no module.",
  held: { check: cargo, in: input(import.meta.url, "../../tests/it/flat_tree.rs"), says: "the flat-tree pin." },
  serves,
});

const inv_oneWayDependencies = invariantOf({
  key: "provider-face",
  title: "Dependencies run one way",
  rule: "Dependencies run one way: the patterns build on the provider face and the kernel, and the kernel never reaches a pattern.",
  why: `The engine every adopter runs is generic, and the default harness is an opinion
composed over it. In Rust the face is \`builtin\` and \`builtin_kind\`; in the SDK
it is \`builtins\` and \`claude-code\`, the patterns are \`patterns\`, \`playbook\`
and \`reference\`, and \`generated/\` is the machine-written ts-rs boundary. A
kernel that reaches a pattern makes temper's opinion part of the engine, so a fact
the kernel must lower or judge for a layer above it rides the member as data,
never as an import of that layer or a branch on one of its names.

The data is a mark the kernel owns, in the product-text mark's shape: the kernel
defines it and exports it to the patterns, never from a public entry point, and a
pattern puts it on its members, so no author can forge it. A mark may carry a pass
emit runs over the whole harness, or a role the lock records for check to read;
emit and check read the mark, never the pattern's name. install's lift and
\`bundle\` exist to produce and ship temper's default harness, so they sit with the
patterns and may name the reference. In the SDK the import half is decidable, so
a test over \`sdk/src\`'s import specifiers holds it.

Claude Code is the one provider, and this section does not hold the kernel
neutral of it. A provider fact the kernel spells once stays where it is; one
spelled twice is the residue "One job, one home" names, and folds into the face.
A kernel judge whose subject is one Claude Code kind or tool is right depth when
it reads that kind's identity from the face, whose constant carries the cite.
temper's own kinds (\`requirement\`, \`tool\`, \`dial\`) live where they are
declared. Moving a single spelling into the face for a provider that does not
exist serves no reader, and costs a sweep to find.`,
  tell: "a kernel module importing a pattern, or comparing against one pattern member's name.",
  held: {
    check: pnpm,
    in: input(import.meta.url, "../../sdk/test/import_direction.test.ts"),
    says: "the SDK's import-direction pin; review for the Rust tree and for pattern-member names.",
  },
  serves,
});

const invariants = [
  inv_oneJobOneHome,
  inv_librariesFirst,
  inv_sharedConcept,
  inv_derivedState,
  inv_fixAtTheMechanism,
  inv_gauntlet,
  inv_costScale,
  inv_nonVacuous,
  inv_readerReports,
  inv_fixShipsItsTest,
  inv_seamGate,
  inv_exportEarnsConsumer,
  inv_narration,
  inv_flatTree,
  inv_oneWayDependencies,
] as const;

export const playbook_engineering = playbook({
  name: "engineering",
  description:
    "The engineering posture of this repository: each invariant code must hold, with its tell and its holder. Use before adding a function, module, helper, walk, read, cache, type, export, test or comment under src/, tests/ or sdk/, and when a sweep or review cites one of its sections.",
  trigger: { paths: ["src/**", "tests/**", "benches/**", "sdk/**", "build.rs"] },
  satisfies: { rule: ["engineering-standard"] },
  facts: doc(
    sectionOf(
      "Engineering posture",
      orient(
        "ladder",
        `How code enters this repository. Each section below is an invariant, with its
**tell** (the observable sign of a break at one place) and its **holder** (the
strongest thing that holds it today, on the ladder: a type, then a test or pin,
then a clause, then prose and review). A **misfit** is code the next holder up
would refuse. A **downgrade** is a fix that holds the property lower than before,
and is residue.`,
      ),
    ),
  ),
  topics: [
    {
      name: "one-job-one-home",
      when: "adding a function, module, helper or test fixture",
      prose: standard({
        invariants: [inv_oneJobOneHome],
        after: [
          direct("search-first", `Before adding a function, module, or helper, search for the existing surface. The
priority is delete or subsume, then extend the existing surface, then generalize a
near-duplicate, then, last, add new.`),
          direct("name-the-neighbor", "A new surface beside a near-duplicate names, in the commit body, the existing surface considered and why it did not fit."),
          direct("second-implementation", "A second implementation of one job (two matchers, two normalizers, two encoders) is residue, fileable against this section whenever no pending entry consolidates it."),
          direct("no-hand-spelling", "A fact some data already carries is never spelled again by hand. A hand spelling beside its source is the same residue, and it folds into a derivation."),
          direct("sweep-folds", `Every neighborhood a change touches is swept against this page, and the residue
found there is filed as a fold. A fold keeps the behavior its pinned tests hold, and
it lands net-negative in the domain it folds.`),
          direct("one-fixture-home", "Test scaffolding is a surface too: shared fixtures and builders live in one home (`tests/it/common`), never copy-pasted per file."),
        ],
      }),
    },
    {
      name: "libraries-first",
      when: "about to hand-roll a glob, walk, parse or diff",
      prose: standard({
        invariants: [inv_librariesFirst],
        after: [
          direct("adopt-the-crate", `Where a crate in the sanctioned set (CLAUDE.md, "Tech stack") carries the mechanic,
directly or transitively, adopt it. Expanding the sanctioned set is a human call,
proposed through the inbox.`),
          direct("pinned-semantics", `Where the corpus fixes exact behavior (byte-fidelity round-trips, charset
mechanics), the implementation follows the corpus, and a library is adopted only
where its semantics match the pinned contract.`),
        ],
      }),
    },
    {
      name: "shared-concept",
      when: "widening a shared enumeration or adding a parallel struct",
      prose: standard({
        invariants: [inv_sharedConcept],
        after: [
          direct("variant-not-parallel", `A new fact-shape enters a shared concept as a **variant of the one shared type,
never a parallel structure**. The engine's shared enumerations (edges, members,
template layers, lock rows, deletable things, discoverable paths) each have exactly
one type, and a private partial copy of one is residue fileable against this section.`),
          direct("exhaustive-matches", `Consumers of a shared enumeration hold **exhaustive matches**, so a new variant
refuses to compile until every judge answers it: the \`Format\`/\`project_bytes\`
precedent. A \`_\` arm over a shared concept is a seam defect waiting for its field
report.`),
          direct("name-other-consumers", `An entry that widens a shared enumeration names that enumeration's **other
consumers** in its own files[]. "Who else reads this set?" is derivation's
question, never the consumer's bug report.`),
        ],
      }),
    },
    {
      name: "derived-state",
      when: "storing a value another value already determines",
      prose: standard({
        invariants: [inv_derivedState],
        after: [
          direct("cache-is-one-home", `Caching a derivation is the sanctioned exception, taken for a measured cost (the
cost-scale topic's measure-first bar), and a cache is one home with one
invalidation, never ad-hoc copies at call sites.`),
        ],
      }),
    },
    {
      name: "fix-at-the-mechanism",
      when: "fixing a defect one kind or one path exposed",
      prose: standard({
        invariants: [inv_fixAtTheMechanism],
        after: [
          direct("generalize", "Generalize the mechanism until the case stops being special. A branch on a *specific instance* inside code that is otherwise generic over its type is residue fileable against this section."),
          direct("declare-divergence", `A divergence that genuinely is the right depth (a documented per-instance fact of
the external format, like the hooks collection's deeper nesting) is declared and
cited at the site, never left looking like an accident.`),
        ],
      }),
    },
    {
      name: "gauntlet",
      when: "shipping a surface that composes with existing ones",
      prose: standard({
        invariants: [inv_gauntlet],
        after: [
          direct("one-kitchen-sink", `One in-tree kitchen-sink fixture harness holds every composition the model claims
legal (composed bodies over templated hosts, embedded edges with scopes on both
endpoints, partially-declared manifests, local members under ignore rules), with
\`check\` and \`emit\` snapshot-tested over it.`),
          direct("extend-the-gauntlet", "A feature entry that adds a composable surface extends the gauntlet where its feature meets the existing ones."),
        ],
      }),
    },
    {
      name: "cost-scale",
      when: "adding a walk, a file read, a parse or a glob compile",
      prose: standard({
        invariants: [inv_costScale],
        after: [
          direct("one-owner", `**A run reads each input once, through one owner.** A verb invocation holds one
owner per input it judges (the tree's file index, a file's bytes, the parsed lock),
and every judge, reporter and verb branch reads through that owner, never from
disk. The owner fills an input on first use, so a verb pays only for what it
reaches, and a run that writes reads its own writes back through it.`),
          direct("one-index", `The discovery index is built in one place behind the fences every discovery
reader shares: the ignore rules, \`.git/\`, and a nested governed root. A kind that
claims ignored documents reads them under its own locus, never by a whole-tree walk
with the rules waived. A reader the contract holds to raw disk (a path-resolved
edge) keeps raw disk, and reads only as far as the paths it resolves reach. Where
an input has no owner yet, the work that first needs one builds it rather than
adding another reader.`),
          direct("count-not-clock", `**The pin is a count, never a clock.** A test asserts the work count per verb,
taken at the owners rather than at one mechanism's counter, which a second
mechanism walks past: one index per run, one pass over it serving every kind, one
matcher per glob, no file opened twice. A wall-clock threshold is the gate that
cries wolf; timing stays a manual signal a human reads.`),
          direct("measure-first", `**Diagnosis is measure-first.** When the field reports a cost, a generated
fixture (synthetic input at consumer scale, built at test time, never committed)
names where the cost concentrates before any cut; the numbers pick the cut, never
the guess, and the fix lands with its count-pin.`),
        ],
      }),
    },
    {
      name: "non-vacuous",
      when: "writing a test that asserts a verdict",
      prose: standard({
        invariants: [inv_nonVacuous],
        after: [
          direct("vacuity-pin", `**A vacuity pin rides every judge test**: the fixture asserts the judged set was
populated (\`n > 0\` of the thing the test exists to judge) before asserting the
verdict. A test that passes over zero of its subject is residue fileable against
this section.`),
          direct("empty-is-spelled", "A judge whose selection may be legitimately empty asserts the empty case **explicitly**, in its own test: vacuous-by-design is spelled, never inherited."),
        ],
      }),
    },
    { name: "reader-reports", when: "adding a reader that consumes a key", prose: standard({ invariants: [inv_readerReports] }) },
    {
      name: "fix-ships-its-test",
      when: "fixing a bug",
      prose: standard({
        invariants: [inv_fixShipsItsTest],
        after: [
          direct("fails-pre-fix", "Every defect fix includes a test that **fails on the pre-fix tree**. The entry's tests[] names it and the commit body says what it pins."),
          direct("named-exception", "A fix whose regression genuinely cannot be pinned decidably says so out loud in the commit body: the named exception, never the default."),
        ],
      }),
    },
    {
      name: "seam-gate",
      when: "testing agreement across the SDK and engine seam",
      prose: standard({
        invariants: [inv_seamGate],
        after: [
          direct("real-writer", `**An agreement gate drives the real writer's output through the real reader**:
the actual producer runs and the actual consumer decodes what it wrote, however
much cheaper the hermetic fixture would be (\`tests/it/builtin_lock_frozen.rs\` is
the shape: a live SDK emit, decoded by the engine reader).`),
          direct("agreement-only", `**The scope is agreement claims, only.** Refusal and shape tests keep their
hand-authored input: a real writer cannot produce the malformed row a reader's
refusal is tested on. A hand fixture is the tool for "the reader refuses X", never
for "writer and reader agree".`),
        ],
      }),
    },
    {
      name: "export-earns-consumer",
      when: "adding a pub item or an SDK export",
      prose: standard({
        invariants: [inv_exportEarnsConsumer],
        after: [
          direct("caller-or-entry-point", `An SDK root export, a \`pub\` item, a widened \`pub(crate)\`: each needs a caller
outside its own module (a test counts), **or a re-export from the package's public
entry point** (\`sdk/src/index.ts\`), since the entry point is itself the consuming
edge for a symbol shipped as public API. Zero-consumer surface is fileable against
this section only when neither condition holds.`),
          direct("planned-consumer", "A seam opened for a planned second consumer carries that consumer's name at the export site; when the plan dies, the export dies with it."),
        ],
      }),
    },
    {
      name: "narration",
      when: "writing a comment, a doc header or other prose",
      prose: standard({
        invariants: [inv_narration],
        after: [
          direct("cited-facts-stay", "**Cited external facts stay at point of use, permanently**: the collaboration rule already requires the cite at the claim."),
          orient("intent-commitments", `**Intent commitments** no rung above can express (declared leniencies, deliberate
directions, cross-boundary co-ownership) are the local spec, warranted as long as
they stay inexpressible.`),
          direct("promoted-shrinks", `**Promoted scaffolding shrinks.** When a property gains its pin, type, or clause,
the prose that hand-held it shrinks to a pointer **in the promoting commit**:
narration is a queue for the ladder, never an archive beside it. Prose asserting a
property a test now pins, and behavioral paraphrase of code an agent reads
directly, are cut by the entry that touches their file, never filed on their own:
a round of comment cuts costs more than the reading it saves. Era and incident
narration (a field report, a version, what used to hold) is the same: true, and
cut on contact. None of it is accepted debt, so a plan tick neither notes nor
counts it, and it never files as a family. A comment that says the code does what
it does not misleads the next reader, and is residue fileable against this section.`),
        ],
      }),
    },
    { name: "flat-tree", when: "adding a module or a directory under src/", prose: standard({ invariants: [inv_flatTree] }) },
    { name: "dependencies", when: "kernel code would import a pattern or name a pattern member", prose: standard({ invariants: [inv_oneWayDependencies] }) },
  ],
});

/** The engineering rule, which carries the area's standards and which other members cite. */
export const rule_engineering = playbook_engineering.rule;
