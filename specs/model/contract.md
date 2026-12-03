# Contract — edge · clause · selection · well-formedness

Layer 2 of the model: declared relationships and checks across members. This
layer is the gate — representation without it is a dotfiles manager.

## edge

A typed, directed relationship between two members. One noun, declared at any
of three loci:

- a **field** — a reference carried as a typed property of the member that
  speaks it, at any grain. The kind declares the field's target as a
  non-empty **set of kinds**; resolution is by identity within the target
  kind. A one-element set resolves a bare name within its one kind; a
  multi-element set requires the kind-qualified address always — resolution
  depends on the written text, never the member population,
- an **import directive** — a reference the target format itself executes (a
  memory file's `@path` import), resolved by path; a file an import reaches
  carries the directives its format executes, whatever its kind, to the
  runtime's documented hop cap, while a file loaded by its own kind's channel
  carries directives only where its kind declares them; its path
  follows the documented grammar, a backslash-escaped space part of the path
  and trailing punctuation kept literal,
- a **satisfies entry** — an edge whose target is a requirement member.

A field-declared edge may also claim a **rendered position** in its member's
prose — the **mention**: a rendering claim, never a fourth locus; its target
may be a member or a leaf. One resolution path and one degree semantics hold
whatever an edge claims about rendering. A member's reference set is a
**derived view** — the union of the edges its fields and embedded members
declare, and its **containment** of each embedded member its body composes
(one field per admitted kind, derived) — never a second authored list.

Every edge resolves into one enumeration the gate and every read verb share,
so narration never disagrees with the verdict. Edges are declared, never
mined from prose. Path-resolved edges resolve against raw disk, never the
ignore-filtered discovery view: an extra file can only suppress a finding, a
pruned one can forge one (discovery is the opposite, `adoption.md`). A
target the runtime answers from outside the corpus is never dangling: a name
the provider documents as built in (a **provided** name) resolves, and any
other name the tree cannot show (user scope, a plugin) is undecidable here
and collapses to one coverage note naming the scopes temper does not read.
An edge carries no obligation of its own: the clauses that range over it
decide whether it counts; the shipped `mention-reachable` advisory judges
only declared edges, never derived containment. What an edge **means** is
its **intent**, never checked: an edge field's guidance (its field counsel,
"clause" below), stated once, or a satisfies entry's requirement prose.
Delivered at both ends with the requirements and their satisfiers, it lets
an agent growing the contract set reason over what is contracted.

## clause

One **predicate** plus the **severity** its author declared, with optional
**guidance** and **cite** — the atom of every authored check. The tool never
decides required-versus-advisory; the clause does, and the guidance channel is
how the gate teaches at the moment of failure.

**Guidance is not the clause's alone.** The same channel — advisory intent,
optionally cited — attaches directly to a **kind** or a **field**, carrying
no predicate: counsel teaching before anything can fail (invariant 8). A
corpus kind's counsel, its fields' with it, projects as a path-scoped rule
over the kind's locus (its admitting hosts', for an embedded kind), which
the runtime loads on a session's first touch of a member's document. A
shipped built-in the program only imports projects no rule, so no harness
receives counsel it never asked for, and a relocated one projects only the
counsel its relocation declares. `schema` hover and `explain` serve the human. It never gates: advice
hardened into a numeric rule is the linter temper sits downstream of
(invariant 5). An embedded kind's counsel is **the kind's fact, stated
once**: one counsel in every body that admits it (`representation.md`,
"nesting"), never restated per host.

The predicate vocabulary is **closed**: the enum in code is the authority,
an unknown one refuses at load, never skipped; adding one is a language
change, and the corpus does not enumerate it. No clause takes an
author-written pattern: a regular expression or a path query is hidden
mechanics behind a named predicate, and a field address spells name segments
and an element wildcard only, so a filter, a slice or recursive descent
refuses at admissibility. A platform's published JSON Schema is an oracle the
shipped clause coverage is diffed against, never a predicate the gate
evaluates, since one schema clause carries one severity and no per-rule
guidance. A size budget measures the rendered bytes an item contributes to
its projection, never its source, and counts lines or characters, never
tokens: a verdict that moves when a tokenizer changes is a gate that changes
its mind without a diff.

A clause's **id**, its compiled label in the lock (`pipeline.md`, "The
lock"), is deterministic, human-legible, printed by every finding and by
`explain`, and never opaque to the author; a clause's own entry or row names
it `id`, and every other surface naming a clause keys it `clause`, so a dial
entry reads `[[clause]] id = …` and a finding carries `clause = …`; an
external report format keeps its own key for the id (SARIF's `ruleId`). The
shipped **dial** kind consumes it: a temper-owned, local-locus TOML document
(`.temper/dial.toml`) naming a clause by its id and declaring this machine's
read severity. The dial's schema is the envelope — severity is its only
verb, deletion is unspellable, a dialed clause still reports; dial semantics
and the block-mode bound live in `authoring.md`, "Layers".

A clause binds to a **selection** and evaluates at one of two grains:

- **each** — the predicate holds of every selected item,
- **whole** — the predicate holds of the selection as a set (cardinality,
  uniqueness, membership).

A uniqueness clause meeting a list-valued field reports a finding naming the
member and the field, at the clause's severity. It never passes and never
picks a reading of uniqueness over a list; an author who means a scalar
narrows with a type clause.

A clause may carry a **guard**: one predicate from the scalar-decidable set
over an addressable field, or over the member's load moment (at launch or on
demand), which is a registration fact, conditioning a body of ordinary
clauses. A load moment is when the member's own content enters context: an
invoked skill or agent loads on demand, its listing being the listing
budget's to judge, and a moment is read only from the kind's registration
channels, so a guard over a kind none of whose channels carries its content
into context, an empty registration included, refuses at load, never judging
silently. The body binds where the guard holds and is silent where it does
not, the guarded field's absence included (absence is `required`'s to
indict). Guard and body share one address binding: each element the guard's
path locates is judged independently, and a finding names the concrete
address it fired at. Guards do not nest. The guard is the language's one
conditioning construct: no predicate takes an argument that narrows which
members it judges, since that hides a guard inside the predicate.

Some predicates need whole-graph context — a degree bound, a reachability
test. That is cost, not a category: **reachability** and **drift** are
clauses in the root member's default contract, advisory by default —
severities the author declares, never the tool. Drift binds as separate
clauses, so a stale pin hardens without hardening the notes an undeclared
document draws, and it binds once, in the root's contract, never in a kind's
default, so a user-declared kind's drift is judged and no row reports twice.
Reachability is the runtime's load closure: a live registration channel, then
the import directives the runtime executes. A declared field edge never makes
a member reachable, so a member only a field points at still reports dead.
Reach over declared edges from roots the author names is a separate predicate
in no default contract, because demanding that every member be reached is the
declaration density invariant 1 forbids.

## selection

The set a contract binds to. Selectors are declared, decidable expressions:

- **by kind** — every member of a kind: the universal binding,
- **by opt-in** — the members whose satisfies edge targets a requirement:
  the existential binding,
- **by incidence** — the edges at a member, filtered by direction and a
  field set; a bound ranges over the union, an unfiltered one over every
  edge but containment and satisfies, relations the selections already
  judge, each counted only where a filter names it. A selection over the
  requirement kind judges like any kind's.

A selection picks members or edges; the set predicates are one algebra over
selections, and the quantifier is the clause's grain — no separate
universal/existential machinery. Selectors are atomic and do not compose:
narrowing is an each-grain clause over a selection, never a second
selector, and a member outside it is a finding, never a silent exclusion.

## requirement — a shipped kind, not a primitive

A requirement is a member of a built-in kind (embedded locus). Its template:

- **identity** — the name satisfies edges target,
- **prose** — the authored intent the requirement exists to carry; never
  interpreted,
- a **verifier** — the typed delegate that judges the behavioral remainder,
  three shipped species: a **script** (a path-resolved reference to the
  test or CI job that executes the judgment), a **telemetry** declaration
  (named, documented harness events the emitted tap records, judged by
  reading the field record), or a **review** (the reader whose judgment
  holds it, named in prose: the author as it writes, a reviewer at the
  diff). The gate checks the declaration resolves and never runs, records
  into, or aggregates over it: no verifier's verdict enters `check`'s exit
  code. A requirement declaring none is **unheld**, and the read verbs and
  the emitted reference say so; making it a finding is a clause the author
  attaches, never a default (intent, invariant 1),
- **attached clauses** over its opt-in selection. "This must be filled" is
  the shipped default: a whole-grain cardinality clause (at least one
  satisfier) at required severity — overridable, so an advisory requirement
  is expressible. A requirement may declare its fill **edges**: it then
  counts every declared edge that reaches it, satisfies links and the edges
  embedded members draw to it alike, recognized by the requirement kind
  they target and never by a field's name. A requirement that nodes carry
  and no member fills (a principle a standard rests on) is then filled by
  what carries it. The default stays satisfiers only, because a node
  composed into a satisfying member inherits an edge to the same
  requirement, and counting it would inflate every satisfier's fill. Under
  `edges` that inheritance counts: the fill's max bound counts inherited
  edges too. `check` and `explain` read the one count. An `edges` fill
  changes what the fill clause counts, never a selection's members: a
  count clause the requirement attaches itself still bounds the members
  that opt in, since a selection holds members and an edge is none.

The requirement's prose and verifier are the model's declared boundary
with the undecidable: the two slots that stay human.

## well-formedness

The only fixed checks — preconditions of judging, never opinions:

- **admissibility** — the contract is coherent before it judges anything:
  predicates in the vocabulary, no vacuous clause, no unfillable selection,
  no dangling verifier. Every finding is an error.
- **acyclicity** — the import relation is well-founded; a cyclic graph makes
  evaluation itself ill-defined.
- **non-emptiness** — `check` judges at least one member: a root it resolves
  to no member fails as an error naming that root, since a verdict over
  nothing reads exactly as a clean pass. A path that does not exist is an
  input that does not exist: no root to judge, so `check` refuses it before
  judging, and says there was nothing to check.

If anyone could ever want to dial a check's severity, it is a clause.

## Read verbs

`explain` is the one read verb, and the harness's representation for the
agent about to change it (`distribution.md`, "What ships", 3): with no
target it lists the harness's requirements, patterns and kinds, each one
line naming what to ask next, kinds with members first and the memberless
ones sharing one line that names each `kind:<k>` target, and it ends with
each tap population's last-record age (pipeline.md, "Telemetry"); it
narrates a member opening with the source path that declares it, since what
to edit comes before why it holds, a requirement, a kind (its counsel and the clauses in
force over it, each marked built-in or authored, a relocated built-in
keeping its base counsel unless the relocation declares its own), a pattern
(the area and the members it produces), or a leaf; its impact strand reports the deterministic set of members that break
if one is removed, and its field strand reads the local telemetry record
joined to members through the same lock declarations the gate reads. The
field strand judges **load conformance**: the harness's half of a load
condition, never the agent's. A load condition is an implication, its
trigger the agent's doing and its load the harness's, so the strand
judges the load given the trigger and reports the trigger as coverage. A
member whose trigger the record never shows is unexercised, never failing.
A launch member is judged in every session whose record opens with a launch
load, the one session the record proves the tap was live for. A record
whose load the declared condition does not admit is the provider face's
load model disagreeing with the runtime, a finding about the face with the
fact it cites, never the author's. Whether an agent chose to invoke a
member (a skill's description) is the agent's behavior and stays with a
verifier. Every reading is a projection over the same resolved edges the
gate uses; it never gates, and its judgment never enters `check`.

**A finding is true for its reader.** A finding or a managed note states only
what holds in the mode it is read in (a represented harness, an
unrepresented one, an installed plugin), with a remedy that works there.
What a mode cannot decide collapses to one coverage note naming what would
decide it, never a per-member finding whose remedy cannot work.
