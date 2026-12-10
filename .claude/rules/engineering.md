---
# temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file.
paths: ["src/**","tests/**","benches/**","sdk/**","build.rs"]
---
# Engineering posture

How code enters this repository. Each section below is an invariant, with its
**tell** (the observable sign of a break at one place) and its **holder** (the
strongest thing that holds it today, on the ladder: a type, then a test or pin,
then a clause, then prose and review). A **misfit** is code the next holder up
would refuse. A **downgrade** is a fix that holds the property lower than before,
and is residue.

# One job, one home

One job, one home: extend the existing surface before adding one.

A job the tree already performs, performed again beside itself, is two homes to keep in step and the first place a defect hides.

**Tell:** two functions doing one job under different names; a count or list
in prose that a structure already knows ("seven families"); a value built by
hand beside its builder; a "keep in sync" or "mirror of" comment, which is
usually a downgrade's tell.

**Held by:** the sweep's read.

Before adding a function, module, or helper, search for the existing surface. The
priority is delete or subsume, then extend the existing surface, then generalize a
near-duplicate, then, last, add new.

A new surface beside a near-duplicate names, in the commit body, the existing surface considered and why it did not fit.

A second implementation of one job (two matchers, two normalizers, two encoders) is residue, fileable against this section whenever no pending entry consolidates it.

A fact some data already carries is never spelled again by hand. A hand spelling beside its source is the same residue, and it folds into a derivation.

Every neighborhood a change touches is swept against this page, and the residue
found there is filed as a fold. A fold keeps the behavior its pinned tests hold, and
it lands net-negative in the domain it folds.

Test scaffolding is a surface too: shared fixtures and builders live in one home (`tests/it/common`), never copy-pasted per file.

# Libraries before hand-rolls

Libraries before hand-rolls.

A hand-rolled reimplementation of a solved mechanic is the same residue class as a second home for one job.

**Tell:** a hand-rolled glob, walk, parse or diff where a sanctioned crate
carries the mechanic.

**Held by:** review; the sanctioned set in CLAUDE.md.

Where a crate in the sanctioned set (CLAUDE.md, "Tech stack") carries the mechanic,
directly or transitively, adopt it. Expanding the sanctioned set is a human call,
proposed through the inbox.

Where the corpus fixes exact behavior (byte-fidelity round-trips, charset
mechanics), the implementation follows the corpus, and a library is adopted only
where its semantics match the pinned contract.

# A shared concept is one type

A shared concept is one type.

Every cross-feature defect the first consumer harvest surfaced was a consumer
iterating a **partial enumeration of a shared concept** after a producer widened
it: a parallel vec beside the canonical edge set, an XOR branch where template
layers are a union, a deletable class the ledger never learned. The treatment is
shape, so it lives here.

**Tell:** a `_` arm over a shared enumeration; a parallel vec or struct
beside the canonical one; an entry that widens an enumeration without naming
its other consumers.

**Held by:** exhaustive matches (the compiler) where a match exists, and review elsewhere.

A new fact-shape enters a shared concept as a **variant of the one shared type,
never a parallel structure**. The engine's shared enumerations (edges, members,
template layers, lock rows, deletable things, discoverable paths) each have exactly
one type, and a private partial copy of one is residue fileable against this section.

Consumers of a shared enumeration hold **exhaustive matches**, so a new variant
refuses to compile until every judge answers it: the `Format`/`project_bytes`
precedent. A `_` arm over a shared concept is a seam defect waiting for its field
report.

An entry that widens a shared enumeration names that enumeration's **other
consumers** in its own files[]. "Who else reads this set?" is derivation's
question, never the consumer's bug report.

# Derived state is computed, never stored beside its source

Derived state is computed, never stored beside its source.

Two copies of one truth is the shared-concept disease in miniature, and sync
is a bug class no compiler checks. The product already holds this bar for its own
artifacts (`pipeline.md`, "Emit": derived facts are computed, never authored
twice); the code holds it for itself.

**Tell:** two fields updated together; a sync step; a cache with more than
one invalidation.

**Held by:** review.

Caching a derivation is the sanctioned exception, taken for a measured cost (the
cost-scale topic's measure-first bar), and a cache is one home with one
invalidation, never ad-hoc copies at call sites.

# The fix lands at the mechanism

The fix lands at the mechanism.

A special case layered on shared infrastructure (a path carve-out in generic
code, a kind-name test inside a kind-generic judge, a flag threaded through to
exempt one caller) is the signature of a change pitched too shallow. The
discovery override precedent was not "also read this one gitignored path" but "a
committed kind's declared claim overrides discovery's presumptions, for exactly
its scope."

**Tell:** a branch on one kind's name or one path literal inside code
generic over its type.

**Held by:** review.

Generalize the mechanism until the case stops being special. A branch on a *specific instance* inside code that is otherwise generic over its type is residue fileable against this section.

A divergence that genuinely is the right depth (a documented per-instance fact of
the external format, like the hooks collection's deeper nesting) is declared and
cited at the site, never left looking like an accident.

# The gauntlet corpus

The gauntlet corpus holds every composition the model claims legal.

Single-feature fixtures cannot find composition seams; the field harvests that
surfaced them came from a real corpus using feature *combinations*. Each addition
pays its composition cost once, at ship time, instead of in a consumer's repo
later.

**Tell:** a composable surface shipped with single-feature fixtures only.

**Held by:** the gauntlet's `check` and `emit` snapshots.

One in-tree kitchen-sink fixture harness holds every composition the model claims
legal (composed bodies over templated hosts, embedded edges with scopes on both
endpoints, partially-declared manifests, local members under ignore rules), with
`check` and `emit` snapshot-tested over it.

A feature entry that adds a composable surface extends the gauntlet where its feature meets the existing ones.

# Cost scale is hoisted, and pinned by count

Cost scale is hoisted, and pinned by count: a run reads each input once, through one owner.

Work that scales with the consumer's input (tree walks, file reads, glob
compilations) is hoisted by design: whole-input work computes once per run and is
shared, never recomputed per kind, member, or call site. The expectation is
enforced the only way this repository enforces expectations: decidably.

**Tell:** a walk, read or glob compile inside a per-member or per-kind loop;
a wall-clock threshold in a test.

**Held by:** count pins.

**A run reads each input once, through one owner.** A verb invocation holds one
owner per input it judges (the tree's file index, a file's bytes, the parsed lock),
and every judge, reporter and verb branch reads through that owner, never from
disk. The owner fills an input on first use, so a verb pays only for what it
reaches, and a run that writes reads its own writes back through it.

The discovery index is built in one place behind the fences every discovery
reader shares: the ignore rules, `.git/`, and a nested governed root. A kind that
claims ignored documents reads them under its own locus, never by a whole-tree walk
with the rules waived. A reader the contract holds to raw disk (a path-resolved
edge) keeps raw disk, and reads only as far as the paths it resolves reach. Where
an input has no owner yet, the work that first needs one builds it rather than
adding another reader.

**The pin is a count, never a clock.** A test asserts the work count per verb,
taken at the owners rather than at one mechanism's counter, which a second
mechanism walks past: one index per run, one pass over it serving every kind, one
matcher per glob, no file opened twice. A wall-clock threshold is the gate that
cries wolf; timing stays a manual signal a human reads.

**Diagnosis is measure-first.** When the field reports a cost, a generated
fixture (synthetic input at consumer scale, built at test time, never committed)
names where the cost concentrates before any cut; the numbers pick the cut, never
the guess, and the fix lands with its count-pin.

# A green verdict is proven non-vacuous

A green verdict is proven non-vacuous.

Three field incidents in one week were the same silence: a judge whose input set
collapsed to zero kept passing. Loud-or-nothing (intent.md, invariant 6) gets its
code-level enforcement here.

**Tell:** a judge test with no populated-set assertion before its verdict.

**Held by:** vacuity pins, and review where one is missing.

**A vacuity pin rides every judge test**: the fixture asserts the judged set was
populated (`n > 0` of the thing the test exists to judge) before asserting the
verdict. A test that passes over zero of its subject is residue fileable against
this section.

A judge whose selection may be legitimately empty asserts the empty case **explicitly**, in its own test: vacuous-by-design is spelled, never inherited.

# A reader refuses or reports what it consumes

A reader refuses or reports what it consumes.

A value a reader consumes into no member, no field and no finding is a silent
drop, and a regenerate that writes the document back without it destroys the
author's bytes. Every consumed value lands somewhere a verdict can see: a member,
an opaque field, or a finding naming it.

**Tell:** a key a reader marks consumed on a path that yields no member,
field or finding.

**Held by:** a reader test per consumed key over a malformed value, and review where one is missing.

# A fix ships the test that would have caught it

A fix ships the test that would have caught it.

The cost section's "lands with its count-pin," generalized past performance: a
walk fix with its walk-count pin, a seam fix with its gauntlet cell, a false green
with its real assertion.

**Tell:** a fix whose tests pass on the pre-fix tree.

**Held by:** the standard beneath it; the read of a fix landed by hand, which no judge runs.

Every defect fix includes a test that **fails on the pre-fix tree**. The entry's tests[] names it and the commit body says what it pins.

A fix whose regression genuinely cannot be pinned decidably says so out loud in the commit body: the named exception, never the default.

## A build entry's test lines fail on the base

Every `tests[]` line of a build entry names a test that passes on the merged tree and fails on the base.

**Tell:** a `tests[]` line the judge reports green on the base, or unnamed.

**Held by:** flume's judge, through the runner that finds each line's test.

# A seam gate reads what the real writer wrote

A seam gate reads what the real writer wrote.

A gate whose claim is "the two sides of a seam agree" proves nothing when both
sides come from the same hand: a writer's bytes compared against its own prior
bytes pin self-agreement, and a reader driven over hand-authored rows re-authors
the writer's vocabulary by the tester's hand. A shipped release paid for this
when a wire label serialized in one spelling and read in another passed both.

**Tell:** an agreement test fed hand-authored rows.

**Held by:** real-writer seam tests (`builtin_lock_frozen.rs` is the shape).

**An agreement gate drives the real writer's output through the real reader**:
the actual producer runs and the actual consumer decodes what it wrote, however
much cheaper the hermetic fixture would be (`tests/it/builtin_lock_frozen.rs` is
the shape: a live SDK emit, decoded by the engine reader).

**The scope is agreement claims, only.** Refusal and shape tests keep their
hand-authored input: a real writer cannot produce the malformed row a reader's
refusal is tested on. A hand fixture is the tool for "the reader refuses X", never
for "writer and reader agree".

# An export earns its consumer

An export earns its consumer.

Public surface with no consumer is residue: an export born as scaffolding
outlives its scaffold and becomes API someone must excavate later. It is
grep-verifiable, so the sweep holds it mechanically.

**Tell:** a `pub` item or SDK export with no caller outside its module and
no public re-export.

**Held by:** the sweep's grep, a mechanical read.

An SDK root export, a `pub` item, a widened `pub(crate)`: each needs a caller
outside its own module (a test counts), **or a re-export from the package's public
entry point** (`sdk/src/index.ts`), since the entry point is itself the consuming
edge for a symbol shipped as public API. Zero-consumer surface is fileable against
this section only when neither condition holds.

A seam opened for a planned second consumer carries that consumer's name at the export site; when the plan dies, the export dies with it.

# Narration is the ladder's bottom rung

Narration is the ladder's bottom rung.

Every check lives at the most deterministic layer that can express it: a type,
then a test or pin, then a clause, and only at the bottom, prose. A doc comment is
where intent lives **while nothing mechanical can hold it yet**, and its adjacency
is the point: it loads exactly when an agent opens the code it governs, and it
moves in the same diff as that code (measured: remote narration rots in days,
adjacent narration held).

**Tell:** prose asserting what a pin already holds; a paraphrase of code an
agent reads directly; a doc claim the model retired.

**Held by:** review.

**Cited external facts stay at point of use, permanently**: the collaboration rule already requires the cite at the claim.

**Intent commitments** no rung above can express (declared leniencies, deliberate
directions, cross-boundary co-ownership) are the local spec, warranted as long as
they stay inexpressible.

**Promoted scaffolding shrinks.** When a property gains its pin, type, or clause,
the prose that hand-held it shrinks to a pointer **in the promoting commit**:
narration is a queue for the ladder, never an archive beside it. Prose asserting a
property a test now pins, and behavioral paraphrase of code an agent reads
directly, are cut by the entry that touches their file, never filed on their own:
a round of comment cuts costs more than the reading it saves. Era and incident
narration (a field report, a version, what used to hold) is the same: true, and
cut on contact. None of it is accepted debt, so a plan tick neither notes nor
counts it, and it never files as a family. A comment that says the code does what
it does not misleads the next reader, and is residue fileable against this section.

# The tree stays flat

The tree stays flat: `src/` is a flat module list, and a split lands as a new flat module.

The evidence-backed modern practice for this size class is flat-over-nested:
"even comparatively large lists are easier to understand at a glance than even
small trees," and tree structure deteriorates where flat lists cannot (matklad,
"Large Rust Workspaces", retrieved 2026-07-17). Directories are not adopted ahead
of a genuine multi-crate need, which no part of the tree has.

**Tell:** a module directory under `src/`: a `.rs` file below its top level. An asset a module embeds (`bundled_reference/`) splits no module.

**Held by:** the flat-tree pin.

# Dependencies run one way

Dependencies run one way: the patterns build on the provider face and the kernel, and the kernel never reaches a pattern.

The engine every adopter runs is generic, and the default harness is an opinion
composed over it. In Rust the face is `builtin` and `builtin_kind`; in the SDK
it is `builtins` and `claude-code`, the patterns are `patterns`, `playbook`
and `reference`, and `generated/` is the machine-written ts-rs boundary. A
kernel that reaches a pattern makes temper's opinion part of the engine, so a fact
the kernel must lower or judge for a layer above it rides the member as data,
never as an import of that layer or a branch on one of its names.

The data is a mark the kernel owns, in the product-text mark's shape: the kernel
defines it and exports it to the patterns, never from a public entry point, and a
pattern puts it on its members, so no author can forge it. A mark may carry a pass
emit runs over the whole harness, or a role the lock records for check to read;
emit and check read the mark, never the pattern's name. install's lift and
`bundle` exist to produce and ship temper's default harness, so they sit with the
patterns and may name the reference. In the SDK the import half is decidable, so
a test over `sdk/src`'s import specifiers holds it.

Claude Code is the one provider, and this section does not hold the kernel
neutral of it. A provider fact the kernel spells once stays where it is; one
spelled twice is the residue "One job, one home" names, and folds into the face.
A kernel judge whose subject is one Claude Code kind or tool is right depth when
it reads that kind's identity from the face, whose constant carries the cite.
temper's own kinds (`requirement`, `tool`, `dial`) live where they are
declared. Moving a single spelling into the face for a provider that does not
exist serves no reader, and costs a sweep to find.

**Tell:** a kernel module importing a pattern, or comparing against one pattern member's name.

**Held by:** the SDK's import-direction pin; review for the Rust tree and for pattern-member names.
