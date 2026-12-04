# Distribution — what ships, where it gates

Distribution places the one gate at every moment a harness is authored,
changed, or used; the offering places it in front of a stranger. One subject:
what ships, to whom, under what terms. Every placement runs the same compiled
program, riding the lock or embedded in the engine — none can drift.

## What ships — three channels

1. **The SDK** — one npm package, **`@dtmd/temper`** (published 2026-07-05;
   `@dtmd` is the project's own scope). The kernel nouns export from the
   root; the first-party provider face — built-in kinds and default
   contracts as exported values — from the `claude-code` subpath: adoption
   is an import, overriding is a spread. Identity travels by import, so the
   channel *is* the registry; there is no second one. Importing a kind or
   default contract is code execution at authoring time — devDependency-tier
   trust, bounded by CI's `emit --frozen` byte-compare. One package, one
   publish: core and provider cannot drift; the engine pin is declared once.
   The `patterns` subpath ships temper's default harness as **shapes the
   consumer hydrates**: typed constructors in which temper supplies the
   structure, wiring, edges, rendering and default contract, and the
   consumer supplies the content (names, prose, paths, and its own field
   vocabulary through a type parameter). A required parameter is where the
   consumer's content lives and has no default; an optional one is
   mechanics, with a sensible default. The shapes are the mechanics of using temper well (the gate
   hooks, the typecheck, the emitted harness reference, whose description
   the consumer may hydrate)
   and the **playbook**, the central pattern: one area of guidance emitted
   across the surfaces Claude Code loads for it, a path-bound rule holding
   the area's standing facts as typed blocks and its standards whole, and a
   skill whose `SKILL.md` routes to one topic file per procedure, every
   reference between them typed. A **standard** is its invariant nodes and
   the directives they entail, and it renders in the rule: it binds whenever
   the area is touched, and the rule is what Claude Code loads on that
   touch, while a skill topic reaches context only when an agent chooses to
   open it. A **procedure**, one procedure node, stays a skill topic, since
   an agent chooses when to run it. A path-triggered rule costs its
   standards once per session that touches the area and nothing at launch;
   a rule with no path trigger loads at launch, its standards with it. The
   rule hosts its standards' nodes, so their keys share one key space with
   the facts and every other standard: a key is what the author wrote and
   its address is the rule's, never rewritten under a standard, and two that
   collide refuse at compose, naming both topics. Each part
   takes the form its input takes: typed facts type the rule's pointer and
   the skill's router, whose line per topic links from the resolved topic,
   and a plain part stays prose. A standard is declared as one of the playbook's
   topics wherever it renders, never through a second factory, since one
   area has one way to be declared. Its axes are its
   trigger (paths, a nested location, or none), its invocation (model and
   user, user only, model only), its topics and its enforcement
   attachments. An attachment holds what must always be true, never a prose MUST: a
   clause; a guard hook that points an edit on the area's paths at its rule,
   or refuses it naming the rule, running temper's own `guard`, which reads
   the edit's path against the area the lock records; a fence of `ask`
   permissions over paths that need an owner present; an allowlisted task
   script whose allow rule is derived from the command as it is invoked; or a
   **precondition**, one per area, opt-in: the area's file tools refuse
   until the playbook's skill is in this context (invoked, typed, or preloaded,
   in this session and agent since the last compaction), through a guard that
   fails closed. It is a context gate, never a security boundary, and `check`
   refuses one the agent could never satisfy. It gates only the agent's tool
   calls, never temper's CLI, so a person at a terminal is never refused. It
   refuses instead of injecting the skill's content, because no hook output
   invokes a skill and a `PreToolUse` hook's added context arrives after the
   call. Its evidence is the content's presence in context, never that the
   guidance was followed; a fork inherits its parent's evidence, and a tap
   that is not recording is a refusal of its own naming the tap, never a
   claim that the skill was not invoked. A pattern is one area with one
   intent: a shape without an area and an intent is a kind or a clause,
   never a pattern of its own.
   The playbook derives what a hand-authored harness gets wrong: a user-only
   playbook's rule says to ask the user to run it, and its skill keeps its
   own required description, because a path rule loads only on a read, never
   before a file is touched and never on a search hit. A path-triggered
   playbook's skill stays listed by default, so a question asked before any
   file is read can find it; listing it only once its area is read is the
   trigger's option, which spends no listing budget until then, and which a
   skill needed before code is read never takes: a shell read never lists it
   (invocation 0/8 against 7/12 listed, the skill-invocation eval, 2.1.335,
   2026-12-03). A skill's description is the only text an agent reads
   before it chooses to invoke the skill, and its form moves that choice:
   an imperative naming the moment and saying to invoke first, before
   reading or editing, took invocation under a real build-tick prompt from
   11/20 to 16/16, always as the first call, where a third-person "Use
   when …" waited (the same eval). So every description temper writes is
   invoke-first and as narrow as its moment, naming the step that needs the
   skill, so a procedure bound to one step never fires on every change. The
   platform's advice to write descriptions in the third person is set aside
   on that evidence. A consumer's description is its own, and no clause
   refuses the third-person form: what the form moves is a rate a verifier
   reads, never a property a gate decides. Its router
   wording is a default renderer the consumer replaces, never fixed
   phrasing, and the default is true of every topic it names: the rule's
   pointer names the forms its skill's topics take (procedures, and a
   plain-prose topic only as a topic), read from the topics themselves, and
   a playbook whose every topic is a standard emits no skill and no
   pointer. A pattern emits members, and members fill requirements, so a
   pattern takes `satisfies` keyed by the surface it emits (a playbook's
   rule or skill, a gate hook by its event) and passes each to that member,
   never a flat list binding every surface. `defaultPatterns()` composes
   every shape with its defaults. The patterns are constructors the consumer
   calls, never fixed members it prunes: a consumer wanting fewer shapes
   composes the ones it wants, because an omit list is a second override
   mechanism and fixed members collide under one kind per name. Customization is typed options, with
   `extend()` the escape hatch, and the patterns carry no content: no memory
   content, no conventions, telemetry opt-in. Their opinion is their
   shape: what a piece of information must carry, the edges it may draw,
   and which surface admits it. That opinion binds only through admission
   and contracts the consumer composes, dials or replaces, so the engine
   still judges nothing the author did not declare (`intent.md`, "The
   spine rule"). The patterns also ship a
   **block vocabulary**: embedded kinds, each a node representing one piece
   of information, with its leaves, its edges, its render and the contracts
   its edges allow. Each field is one the gate judges, an edge it resolves,
   or words the session reads; a field nobody acts on does not ship. A fact the vocabulary does not
   carry, such as a consumer's classification of its areas, is a kind the
   consumer declares and admits beside the vocabulary: admissions over one
   host combine, and the consumer's contracts judge its leaves. Who may
   amend a standard is the consumer's rule (`model/representation.md`,
   "kind"). A check over a node's words is the consumer's own program
   code, refusing at compose, because the predicate vocabulary is closed
   to author-written patterns (`model/contract.md`, "clause"). A
   **section** heads the nodes beneath it at the level its depth gives it,
   so headings nest by position and no node's words open one. An
   **orientation** states; a **directive** instructs, and only a directive
   carries imperative force. A **route** draws an edge to the topic it
   links. A **procedure** carries what done means, its steps ordered by
   position (each with an optional why) and the check that confirms it. An
   **invariant** carries its rule, why it holds, the tell a violation
   shows, and its holder: a **check**, a review, an explicit none, or the
   **standards** it is held through. A
   check is an edge to the tool that executes the judgment plus the file
   that carries it, required and claimed by its path: emit refuses a
   holder file that is not there, and `check` reports one that has since
   gone. Its bytes are fingerprinted nowhere, because a check's file is
   code the project edits and its own gates hold, and a fingerprint there
   goes stale on every edit that leaves the check in place. Where the
   file's content is itself the claim, as a lint rule or a configuration
   the invariant rests on is, the member declares it as its input
   (`model/authoring.md`), and an edit that weakens it reports. The edge
   reaches the runner and the file rides as a path, since a file is no
   member an edge can target; a contract can ask which invariants a tool
   holds, never which a given file holds. An invariant read off a spec document's layout
   declares no input, so its check edge names the runner and its words
   name the test. An
   invariant held through its standards draws a many edge to each. A
   standard is an invariant at a lower altitude, the same node type with
   its own holder, so a principle no check can reach is held where the
   project checks what lies beneath it (a type, a test, a lint rule, a
   structure check), and review stays only as the remainder its holder
   names after them. A standard is composed a heading beneath the
   principle it holds, and the edge names it by the node itself. The
   standards field declares its edges acyclic (`model/representation.md`,
   "kind"), so a principle whose standards lead back to it refuses at
   emit, since nothing would hold the cycle. Each standard is judged as the invariant
   it is, so an unheld standard reports where it stands, never on the
   principle above it. Its
   **fix** edge names the procedure that restores it, the edge a loop reads
   as a violation that is its to repair. One invariant type serves a
   playbook's rule and a spec document's layout, so a product invariant
   and a harness invariant are one node in two hosts. A **fact** carries an
   external claim, what it means and its source, refused blank: a cited
   document or probe, or an explicit **unverified** marker naming what is
   missing. Unverified is typed, never a word the gate matches in the
   source's text. A
   **summary** is derived from the invariants or facts it rolls up, each
   line from its node's own fields (an invariant's title and rule, a
   fact's claim), so a node carries what a summary reads and no wrapper
   keeps it beside the node. Any
   node may draw **serves**, a many edge to each requirement whose intent
   it carries (one rule often rests on several); serving is not satisfying, so a node traces intent without
   counting toward a requirement's fill. The serves field declares the
   enclosing-intent default (`model/representation.md`, "kind"), so a node
   that draws no serves edge serves what the nearest member enclosing it
   satisfies: the member it is
   composed into, or, where that one satisfies nothing, the member nesting
   it (a skill's topic takes its skill's). The edges are written to the
   lock as the node's own, so the gate judges only edges the lock carries,
   and the intent trace reports only a node whose enclosing members
   declare no intent either. A citation is a mention inside a
   leaf, never a node of its own, so its text renders from its target and
   counts as the edge it is. A node renders the same in every host. A
   labeled leaf (an invariant's tell, its holder, its fix) renders as a
   paragraph of its own, so two leaves never read as one sentence.
   The vocabulary's **admission** states temper's opinion of where each
   node belongs: what loads unprompted orients and points, what loads on
   the touch it governs binds, and what loads on demand teaches. Memory
   admits sections, orientations and directives; a rule adds a summary and
   the invariants of its standards; a skill adds routes and a procedure; a
   topic holds facts and a procedure. Each node has one addressable home a
   fix edge or a summary reaches, an invariant's being its rule. A node placed against it refuses at
   emit. The shipped contracts, which an author binds as it binds the
   admission (`model/contract.md`), use the edges within invariant 1's
   bound (`intent.md`): an invariant held by nothing is an advisory finding,
   and so is a fact whose source is unverified; a
   fix edge reaches a procedure by its declared target, and a dangling one
   refuses at emit; a topic nothing reaches is the `supporting-doc` kind's
   own default. The intent trace, every invariant and directive drawing a
   serves edge, ships unbound. So does the review remainder, every
   invariant held by review alone, reported for an author pushing its
   holders lower: a review holder is a declared floor, and a default
   finding on each would fire on every honest review. A node type ships with its first consumer,
   temper's own harness.
   The vocabulary is shape, never content: a node carries the consumer's
   words, and a consumer that wants other types or another admission
   declares its own and admits those instead. An upgrade improves the shapes
   while the content stays the consumer's, as arguments in its own program.
   The shipped example hydrates the shapes with a worked customization, so
   the structure stays readable beside the import.
2. **The engine binary** — pinned by the SDK at an exact version
   (per-platform `optionalDependencies`), also acquirable standalone. It
   embeds a **built-in lock**: the first-party module's own emit — the same
   declaration rows an adopted harness commits — never hand-transcribed; CI
   re-derives it from the module and byte-compares. The normative property
   is **no-runtime checking**: every verdict comes from committed artifacts
   plus the lock, offline, and never from running the program; the engine
   itself needs no language runtime, so the bare binary gates alone (the
   stranger gate below). A package-installed gate hook reaches the engine
   through its package's launcher, the anchored `.bin` (`model/authoring.md`,
   "The SDK"): the launcher resolves the platform binary and fails loud
   when it is missing, and its start is a cost the gate accepts. The
   implementation language (Rust today) is non-normative. Its version string is the release
   tag's, identical in every build of that tag and in every artifact it
   stamps; build provenance rides the long `--version` form alone. The SDK's
   pin is the engine's one identity source: no environment variable names a
   different binary, since a second identity source is a second place to be
   wrong.
3. **The plugin** — a bundle produced by `temper bundle`, publishable with a
   `marketplace.json`: the **skill** plus the **`SessionStart` hook**. The
   skill teaches mechanics — when to `install` / `emit` / `check`, how to
   read a finding, when to challenge the contract versus fix the member, and
   the kernel nouns, because an agent cannot operate a verdict spoken in
   words it does not hold. It never teaches taste: opinions live in default
   contracts, per the spine rule. It is product text, the same in every
   harness, and the bundle carries the same text. The CLI is the
   representation of a harness: `explain` answers what is contracted, live,
   from the current program, and the skill teaches the agent to ask it. No
   committed member renders the harness's kinds, requirements or patterns,
   because a rendered copy is a second home that goes stale between an edit
   and an emit. The skill's body runs no command when it is invoked, because
   a failed command aborts the invocation; the agent runs `explain` itself.
   temper serves no MCP server: the routing rule, the allow rule and the tap
   already carry every job one would do, and a resident process adds
   approval friction to every session.
   Its `SKILL.md` carries the method: find what is contracted near the
   change (`temper explain`, then the kind, requirement, pattern or member
   it names); then satisfy an existing requirement, extend its owner, amend
   its intent, and only then add one, its prose written first; declare
   intent before structure; read a finding as feedback on the contract, so
   a softened clause is a contract change the diff says out loud. It names
   the anti-patterns (editing a projection, a silent second owner, an edge
   read as a foreign key, one fact spelled twice), and says guidance is
   advisory and new members are expected. Its one design reader is the
   agent about to change the harness. It ships as a playbook: a path-bound
   rule over the harness's sources and projections, which a file tool fires
   where a description match may not (code.claude.com/docs/en/skills, "Skill
   descriptions are cut short", retrieved 2026-11-30), routes to it, and
   every finding points to it. The skill says to run temper the way the
   routing rule names it. The rule, already rendered per harness, names the
   harness's own temper command, the tool member its gate hooks run.
   A harness that declares a settings member also allows that command's
   `explain` as a read-only command, so a query never prompts. Emit refuses
   when the gate hooks run different tool members. A harness without a
   settings member gets no allow, and a query prompts.

**The stranger gate:** a bare `temper check` — the binary alone, judging
against its built-in lock — gates any harness with no Node, no SDK, no
toolchain; the plugin a stranger installs is the one that gates this repo
(`intent.md`, self-hosting).

## The placements and their enforcement modes

- **Keystroke** — represented, the toolchain is the wall: the SDK's types
  deliver the decidable contract as compile-time validation, TSDoc guidance
  as hover. Unrepresented, `temper schema` generates a JSON Schema from the
  compiled clauses, wired via the `yaml-language-server` modeline `install`
  places, which points at the schema the SDK package (`@dtmd/temper`) ships
  for its own version (a version-pinned CDN URL), so nothing beyond the
  modeline is written to the tree. Validation is the decidable predicates
  only; guidance is advisory — taste cannot squiggle.
- **Session start** — **advisory**. The hook is the engine running `check`
  with the session-start reporter: on failure it emits the verdict as
  `additionalContext` (capped to Claude Code's 10k limit) with an instruction
  to notify the user and get approval before continuing. It surfaces and
  asks; it never blocks — a hard block on a live session is hostile, and a
  hostile gate gets disabled — and never silently passes. A blocking
  finding arrives whole. An advisory arrives as one line per clause, naming
  the clause, its count, and the `temper check` that lists each finding,
  because this context lands in every session and tick: its weight follows
  the contract's clauses, never the tree's findings, so a contract that
  adds advisories costs each session one line, not one per member. An
  advisory a dial raises to required arrives whole.
- **CI** — **hard gate**, a documented two-line user-authored job (never an
  install-managed workflow file): run `temper check`; where the harness is
  SDK-emitted, re-run `emit --frozen` and byte-compare — the check that makes
  byte-reproducibility mechanical. SARIF is CI's reporter.
- **The author's terminal** — **hard**; the author runs `temper check`.
- **Per tool call** — the guard is `temper guard`, at both edges of a tool
  call; it follows the author's declared enforcement mode, three values split
  by where the finding goes: **block** denies the call; **warn** allows it
  and surfaces the finding in-band, into the live context; **note** allows
  it and records the finding out-of-band only — the next report, never the
  session. Default: warn. Before a file-writing tool (`PreToolUse`) the guard
  judges the pending write. After a shell tool (`PostToolUse`), whose writes
  no payload names, it judges what it binds against the tree the call left.
  There **block** stops nothing: the tool has already run, and Claude Code
  shows a `PostToolUse` hook's exit 2, or its `decision: "block"`, beside
  the call's result, never in place of it (code.claude.com/docs/en/hooks,
  "Exit code 2 behavior per event" and "PostToolUse decision control",
  retrieved 2026-12-03, Claude Code 2.1.336). After a shell tool, block is
  the finding framed as an error and named with its restore, so a project
  that wants work stopped while a finding stands holds it before the write,
  at `PreToolUse`. A pass prints nothing. A finding the guard has put in a
  session's context is not put there again while it stands. After a shell
  tool the guard judges the whole tree, so a finding standing before the
  call would otherwise return on every call that leaves it standing,
  though no such call raised it. A finding is known by its clause, member
  and path; it speaks again when it clears and returns, or once the
  context compacts, keyed by session and agent and kept as the delivery
  keeps what an agent holds (**Per shell touch**, below). So after a shell
  tool, **warn** and **block** surface a finding once and **note** records
  as before. Before a file-writing tool the guard judges the pending write,
  and a refusal there is that call's verdict: block refuses every write it
  judges failing, each time with its reason, because a call refused
  without one leaves the agent nothing to correct. A standing finding
  stays the session-start report's and `check`'s to carry. Whether the
  reader can act on it is the reader's to judge: the guard knows nothing
  of a session's fence, and a remedy it cannot follow costs one mention,
  not one per call. What
  the guard binds is the contract's call, and the mode decides only what
  happens: a write of a document the program never declared, at a governed
  locus, binds only where a `locus-declared` clause is bound. The guard is
  `check` at a narrower trigger, never a second reader: it judges with
  `check`'s judges over `check`'s member enumeration, so every finding it
  raises is one `check` would raise on the tree it judges, and a clause it
  binds it judges whole.
- **Per shell touch** — the delivery is `temper deliver`, after a `Bash` or
  `Grep` call (`PostToolUse`). Claude Code loads a path-scoped rule only when
  a file tool, or a plain single-file shell read, opens a matching file; a
  pipe, a redirect, `cd &&`, a recursive search and every shell write load
  nothing (anthropics/claude-code#95083, measured on 2.1.296; the
  harness-reach eval, 2.1.335). An agent acts on a rule whose text reaches it
  and acts as if none existed when it does not (the same eval), so reach is
  the miss. The delivery attaches, as `additionalContext`, each path-scoped
  rule the call touched that the agent's context does not hold (`PostToolUse`
  `additionalContext` reaches the model in `-p`, bypass and default mode,
  probed on 2.1.335, 2026-12-03). It never blocks and never judges: a delivery
  that fails attaches nothing, and the call's result stands. A rule it
  delivers can still load natively when a later `Read` matches it, because
  Claude Code's own trigger does not consult the held set, so the agent then
  holds two copies. That duplicate is the accepted price of reach: whether a
  later `Read` will come is unknown when a touch is judged, and withholding
  delivery on a shell read reopens the miss the delivery closes.
  - **Touched**: a word of the command, its quoting undone, names a path in
    the project that exists after the call and that a rule's `paths` glob
    matches, or names a directory inside a glob's literal base. A `Grep`
    call's `path` is one such word. The command is never run or expanded, so
    a variable, a glob the shell would expand, a path reached through `cd`,
    a heredoc's body and a path inside another program's argument (`python
    -c`) touch nothing. A search over a directory wider than a rule's base
    (`grep -r x .`) touches no rule, since it works in no one area; the file
    the agent opens next does. `Glob` lists names and reads no content, so
    it touches nothing.
  - **Held**: keyed by session and agent (`session_id`, `agent_id`), since a
    subagent has its own context. A rule is held once the runtime loads it
    (`InstructionsLoaded`) or the delivery attaches it. Nothing is held after
    the context compacts (`PostCompact`): attached text does not survive a
    compaction, and the runtime re-arms its own path rules after one (observed
    in temper's tap, 12 compactions: the `compact` reloads follow
    `PostCompact` and name only the always-loaded files). The held set is
    ephemeral, one file per session in the system temp directory; losing it
    costs at most a rule delivered twice.
  - **What attaches**: each rule's body as projected, without its
    frontmatter, under one line naming the rule and the path that touched
    it, and only ever whole. Claude Code caps an `additionalContext` value
    at 10,000 characters and above it passes only a 2,000-character preview
    of a saved file, which it never asks Claude to read; one hook call
    returns one value (code.claude.com/docs/en/hooks, "JSON output" and "Add
    context for Claude", retrieved 2026-12-03). So a rule whose body would
    cross the cap splits at its top-level headings into parts, each whole,
    and a call attaches whole rules and parts in order while its value stays
    within the cap. What remains is still owed: the next `Bash` or `Grep`
    call in the same context attaches the next of it, whatever that call
    touched, and each part's line names it ("part 2 of 3"). A file tool
    that loads the rule natively settles the debt, since the runtime then
    holds it whole. Only a single section over the cap attaches as a line
    telling the agent to read the rule's file with the Read tool.
  - **Cost**: one engine start per `Bash` or `Grep` call (about 35 ms through
    the launcher, measured 2026-12-03), and each rule's text at most once per
    context, the same text the runtime's own load costs.
  - It is a default pattern, registered on `PostToolUse` (`Bash|Grep`),
    `InstructionsLoaded` and `PostCompact`. A consumer opts out with
    `defaultPatterns({ delivery: false })`.

`temper install` is the one on-ramp: discovery report, one question, every
answer flag-spelled (`--yes`), no invisible state — re-running converges.
Placements are lock-grounded, never assumed; every managed line is
content-keyed, and `check` verifies its own gate is installed and undrifted.
On a tree with no program, the seated temper `SessionStart` hook is the
install's evidence: where one is seated, `check` judges it and the schema
modelines it placed, a stale one a finding; where none is, nothing says a
gate was installed, and `check` claims none. Every reporter (terminal,
SARIF, session-start) renders one diagnostic source, and every placement
speaks the kernel nouns exactly — a synonym forks the reader's mental model.
**Fail-loud invariant:** a placement that cannot run the engine errors,
never silently skips. So the SDK pins its engine; a missing platform binary
is an install error, not a runtime shrug — if it cannot check, it fails
loud. For a gate hook, loud is the runtime's blocking exit: a hook that
cannot reach the engine (a missing binary, a missing platform package)
exits 2 with the install instructions on stderr, since Claude Code treats
every other non-zero exit, a shell's 127 included, as a non-blocking error
and lets the action through (code.claude.com/docs/en/hooks, "Exit code
output", retrieved 2026-11-27). A gate hook whose engine is older than the
harness fails the same way, loudly and with its remedy: when the engine exits
non-zero and its version differs from the engine the lock records, the hook
names both versions and the install that levels them (`npm -C .temper
install`, and the SDK's own install where `.temper` links it), never a bare
usage error such as an unrecognized verb. The check lives in the command text
`emit` writes, since when the engine is the stale part, that text is the only
new code that runs, and it runs only on a failing exit, so a working call
pays nothing. Loud is a gate's alone: the tap and the delivery never exit 2
on a missing or stale engine, because on `Stop` and `UserPromptSubmit` exit 2
refuses the stop or erases the prompt, and an observer that blocks over its
own failure has become a gate. The tap's lost record surfaces as the reader's
stated absence (`pipeline.md`, "Telemetry"), a delivery's as nothing
attached, and the gate hooks beside them name the remedy. The emit payload — the compiled program the SDK pipes to its pinned
engine — is internal, versioned in lockstep, never a public format; the
committed interface is artifacts plus the lock.

The Claude Code facts these placements name — the `SessionStart`,
`PreToolUse` and `PostToolUse` hook shapes, the `additionalContext` cap, the
`yaml-language-server` modeline, the SARIF version — are external facts,
each cited at its enforcement site in the engine (`reporter.rs`, the
guard, `install`), never asserted bare here (the `builtins.md` discipline,
placement facts held to the same bar as kind-format facts).

## Versioning

- The engine and the SDK carry one version and move together. Interim
  cuts stay on `0.0.x`; `0.1.0` is the launch tag, staked only when the
  launch gate below is met. Before `1.0` any cut may break.
- Every break an adopter meets — a CLI flag or output, an SDK export or
  signature, a lock or address spelling, a verdict an unchanged harness now
  receives — lands under `### Breaking` in `CHANGELOG.md`, naming its
  remedy. A cut with a `### Breaking` section ships a migration note,
  `docs/MIGRATING-<version>.md`, walking each break before and after; it
  opens by naming the note before it, so an adopter skipping cuts reads
  them in order.
- The changelog is a release artifact mined from git history at the cut,
  never a per-commit obligation: `build:` commits are the source, and a
  body line starting `BREAKING:` routes an entry under `### Breaking`. A
  file every entry must touch serializes the build queue, and asserting
  that a commit touched it proves nothing about what it says.
- The version bump, the curation, the release commit and the tag are
  human-performed. Pushing a `v*` tag publishes the engines and the SDK,
  skipping any version the registry already holds; a cut is shipped only
  when the registry install round-trips `install`, `emit` and `check`.

## The offering — terms and the road to a stranger

The README is the landing page: ~800 words, a tagline naming category and
differentiator (the type checker for the harness, not another linter), one
hero visual — a real `check` finding rendered by `miette`, guidance attached,
regenerable from the shipped binary, never a screenshot that drifts — and a
run-before-install quickstart: the stranger gate itself. Honest status is a
trust feature: pre-1.0 policy stated plainly — pre-1.0 releases carry no
backward-compatibility burden — a root CHANGELOG, frequent tagged releases;
`CLAUDE.md` the agent memory, `AGENTS.md` at root pointing other runtimes
to it.

**License:** MIT OR Apache-2.0, dual (`LICENSE-MIT` + `LICENSE-APACHE`);
never copyleft — a voluntarily adopted gate cannot carry adoption friction.
**AI authorship** is two-sided disclosure: the codebase is stated plainly as
largely agent-built under human-authored specs and gated commits, and
AI-assisted contributions are welcome with disclosure from a contributor who
can defend the change unassisted. The community surface stays small —
`CONTRIBUTING.md`; `SECURITY.md` with private reporting and an evidence bar
(reports demonstrate, never speculate); one bug form, one feature form —
while Discussions, a code of conduct, and `good-first-issue` bait wait for
a community. Launch sequencing: soft-launch to the Claude Code ecosystem
first (curated awesome-lists — submission requires the repo public ≥1 week —
plugin marketplaces, community channels); general stages second. The wedge
demo: this repo's own spec corpus governed by a declared spec kind — laws
and invariants as typed, contracted members the gate holds — reproducible
with one command; every shipped capability is a relaunch moment.

**The v0.1 launch gate is mechanical:** prebuilt binaries install on all
three OSes without a Rust toolchain; the zero-config `temper check` produces
real findings on a clean machine — the quickstart survives a stranger; the
demo asset regenerates from the shipped binary. The name stays `temper` on
uncontested registry forms (crate `temper-cli`, scoped npm `@dtmd`, own
Homebrew tap) — a provisional keep reaffirmed at launch; the USPTO name
screen is the due-diligence item before it. Fail loud, never wave through.
