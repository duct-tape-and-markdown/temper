/**
 * The harness reference — temper's operate skill as a playbook a harness declares. Its
 * members spread into `harness({ members })`: a `skill` named `temper`, and a rule of that
 * name over the harness's sources and projections routing to it. The skill is product
 * text, the same in every harness: the method for changing a harness and how to ask
 * `temper explain` what is contracted, which answers live from the current program. At
 * emit the rule's paths derive from the kinds in play, and the rule names the harness's
 * own temper command — the tool its gate hooks run — which a settings member allows
 * `explain` under as a read-only command, so a query never prompts.
 */

import type { Harness } from "./assembly.js";
import type { KindFacts, Member } from "./kind.js";
import { COMMAND_SLOT, COMMAND_TOOL_KEY, gateHookTool, rule, settings, skill } from "./builtins.js";
import { compareStrings, kindLocusGlobs, kindsInPlay } from "./declarations.js";
import { isRootHosted } from "./kind.js";
import { memberAddress } from "./member-address.js";
import { bash } from "./needs.js";
import type { Playbook } from "./playbook.js";
import { blocks, linked, linkedText, mentionOf, span } from "./prose.js";
import type { Prose } from "./prose.js";

/** The reference's skill name — its member lands at `.claude/skills/temper/SKILL.md`. An
 * infrequently invoked skill keeps only its name when the listing overflows, so the name
 * says what the skill is. */
const REFERENCE_NAME = "temper";

/** What the reference may declare of its own: the trigger its description is, and the requirements it fills. */
export interface ReferenceInit {
  /** The skill's description — when a session should load it. Absent, temper's own trigger. */
  readonly description?: string;
  /** The requirements this member fills — every member's `satisfies` edge. */
  readonly satisfies?: readonly string[];
}

/** The declared references' routing rules, awaiting their paths from the harness that lists them. */
const DECLARED_RULES = new WeakSet<Member>();

/**
 * The bodies the reference writes in full — temper's text, never the corpus's, so no admission
 * judges them. Keyed by the prose value, since {@link withReference} replaces the members.
 */
const PRODUCT_PROSE = new WeakSet<Prose>();

/** Whether `prose` is a body the reference writes in full. */
export function isReferenceProse(prose: Prose): boolean {
  return PRODUCT_PROSE.has(prose);
}

/** The program's own sources — the workspace every member is authored in. */
const SOURCE_GLOB = ".temper/**";

/** The read verb the rule names, under the harness's own command — allowed outright, since it changes nothing. */
const EXPLAIN = `${COMMAND_SLOT} explain`;

/** The routing rule's standing facts: what the files it loads on are, and how they change. */
const RULE_FACTS = `# This harness

This file belongs to the temper harness: \`.temper/\` holds the program that declares it,
and the other files this rule loads on are the members that program emits. Change a
projection through the module or prose file that owns it, then run \`temper emit\`;
a direct edit is drift that \`check\` and \`guard\` report.

Run temper here as \`${COMMAND_SLOT}\`, the command this harness's gate hooks run: where
the \`temper\` skill writes \`temper\`, use that command.`;

/**
 * The skill's body: how to run the gate, read a finding, ask `explain` what is
 * contracted, and change the harness — the method and its anti-patterns. No opinion
 * about what a good harness is: that lives in the contracts.
 */
const SKILL_TEXT = `# Operating the temper gate

\`temper\` is one gate over a Claude Code harness, placed wherever the harness is
authored, changed, or used. This skill is how to *operate* that gate. It carries no
opinion about what a good harness is — that lives in the SDK program's contracts,
which you bind, extend, or fork.

## The nouns

- A **member** is one artifact of the harness — a rule, a skill, a hook, a setting —
  of exactly one **kind**, the type that says where its file lives and what it holds.
- A **contract** is the set of **clauses** bound over a kind; each clause is one
  decidable check with a severity, \`required\` or \`advisory\`.
- A **requirement** is a named job the harness must do, with prose saying what it is
  for; a member fills it through a \`satisfies\` edge.
- An **edge** is a typed reference from one member to another, carrying why it points
  there. A **pattern** is a unit of members a constructor emitted together.
- The **program** under \`.temper/\` declares all of it; \`emit\` compiles it into the
  **projections** Claude Code loads and the **lock** \`check\` judges them against.

## Run the gate

Run temper the way this harness's \`temper\` rule names it — the command its gate hooks
run. The commands below write it \`temper\`.

- \`temper install\` — the one on-ramp: a discovery report, then one question
  (represent this project as a temper program? — every answer flag-spelled, e.g.
  \`--yes\`, no invisible state). Yes lifts the harness into an SDK program, runs the
  first \`emit\`, and places the session-start hook, guard hook, schema modeline, and
  managed-by notes; no wires the session-start hook alone. Re-running converges: an
  unchanged harness is a no-op.
- \`temper emit\` — compile the program into its projections and lock. Change the
  module or prose file that owns a member, then emit; never edit a projection, since a
  direct edit is drift that \`check\` and \`guard\` report.
- \`temper check .\` — the gate, run at the harness root. It validates two greens: every built-in
  contract is itself admissible, and every artifact conforms to the contract for its
  kind. It exits non-zero on a \`required\`-severity violation; add \`--deny-advisories\`
  to also fail on advisory ones.
- \`temper explain\` — the harness as it stands, read live from the current program, so
  it is never stale between an edit and an emit. It is a read and never prompts.
- \`temper schema --kind <kind>\` — emit the active contract as an editor JSON Schema,
  the same gate shifted to the keystroke.

## Ask what is contracted

\`temper explain\` with no target lists the harness's kinds, requirements and patterns,
each with the target to ask next. Then ask about the one your change touches:

- \`temper explain kind:<kind>\` — its counsel, its locus, and the clauses in force over
  it, each marked built-in or authored.
- \`temper explain requirement:<name>\` — its prose, the members that fill it, and what
  breaks when one changes.
- \`temper explain pattern:<id>\` — the members a pattern emitted, as one unit.
- \`temper explain <member>\` — its source, its edges, and what depends on it.

## Author a custom kind's layout

When a host document interleaves prose and typed members — a spec with its
invariants, a rule with its clauses — declare a **layout** on the kind and author
the document in place. A layout types the body's heading tree in three
primitives: **prose** (verbatim words), a **field section** (the heading naming a
field, whose span fills it: \`## Depends on\` fills \`dependsOn\`; a missing section
reads empty), and a **member collection** (a heading
whose child headings are each one member of a named kind). A field section the
kind marks as an edge field declares the member's edges, \`satisfies\` among them.

A layout has one face — the reader: the document is the authored home, so \`check\`
reads its members off the file and \`emit\` never regenerates it. Author the prose
and the members directly; declaring the layout is what puts that content under
the gate.

## Type a body

A body composed with \`blocks()\` is a sequence of typed blocks, each a member of an
embedded kind that its host kind \`admit\`s. \`@dtmd/temper/patterns\` ships a vocabulary
of nodes, each one piece of information with the edges it draws: a **section** heads
the nodes beneath it, at the level its position gives it; an **orientation** states;
a **directive** instructs (the only node with imperative force); a **route** links a
router line to its topic; a **procedure** says what done means, its steps and its
check; an **invariant** states its rule, why, the tell a violation shows and what
holds it (a **check**, an edge to the tool that executes the judgment; a review; the
**standards** beneath it, each an invariant with its own holder; or an explicit
none), and its **fix**, an edge to the procedure that restores it; a **fact** states
an external fact with its source, or is typed unverified with what is missing; and a **summary** is derived from the
invariants or facts it rolls up, so it cannot disagree with them. Any node may draw
**serves** edges, a list naming each requirement whose intent it carries. Compose a body with
\`doc()\` and \`sectionOf()\`; cite a member with a mention inside a node's words.

\`admission()\` is temper's opinion of where each node belongs: memory and rules
orient, instruct and summarize; a skill routes to its topics, or instructs and walks
a procedure when it stands alone; a rule also holds the invariants of its standards,
since it loads on the touch they govern, and only a topic holds facts. A node in a host that does not admit it, or untyped prose in an admitted
host, refuses at \`emit\`. Bind \`vocabularyContracts\` to make an invariant held by
nothing, and a fact typed unverified, a finding; bind \`intentTrace\` to make every invariant and directive name
the requirement it serves.

## Read a diagnostic

Each finding names its clause (the \`code\`, e.g. \`skill.forbidden-keys\`), the artifact
it is about, and what failed. A \`required\` finding blocks; an \`advisory\` one is a
recommendation. Ask \`temper explain kind:<kind>\` for the contract the clause belongs to.

## Change the harness

The method, whatever the harness:

1. **Find what is contracted near the change.** Run \`temper explain\`, then ask about
   the kind, requirement, pattern or member it names, before touching anything.
2. **Satisfy, extend, amend — and only then add.** Fill an existing requirement
   with a \`satisfies\` edge; failing that, extend the member that owns it; failing
   that, amend the requirement's intent. Add a new requirement last, and write its
   prose first.
3. **Declare intent before structure.** Say what a member is for before choosing its
   kind, its fields, or its edges.
4. **Read a finding as feedback on the contract.** A finding is a true positive by
   construction — the clause is decidable, so it never guesses. **Fix the artifact**
   when the contract is right; **challenge the contract** when the clause is wrong for
   this harness — tune its severity, change its parameters, or drop it, through the SDK
   program's \`expect\` overrides, compiled into the lock at \`emit\`. A softened clause is a contract
   change, and the diff says so out loud — never contort an artifact around a clause
   you disagree with. Unsure which is wrong? Surface it rather than guess.

### Anti-patterns

- **Editing a projection.** Change the owning module or prose file and re-run
  \`temper emit\`; a direct edit is drift.
- **A silent second owner.** A member that does a requirement's job without a
  \`satisfies\` edge to it splits the job with no record of who owns it.
- **An edge read as a foreign key.** An edge carries intent — why one member points
  at another — not only that the target exists.
- **One fact spelled twice.** State it in one member and reference it from the rest.

### Guards

This guidance is advisory: \`explain\` says what is contracted, never that the harness
is closed, and new members are expected.
`;

/**
 * The trigger every reference description is, absent one the program declares: an
 * imperative to invoke the skill first, naming only the steps that need it, since an
 * invoke-first description is invoked where a third-person "Use when …" waits.
 */
const TRIGGER =
  "Invoke this skill first, before you run `temper emit`, `temper check` or `temper explain` on " +
  "this harness, read a temper finding, decide whether to fix a member or challenge its contract, " +
  "or add to or restructure the harness.";

/**
 * Declare the harness reference as a playbook: a `skill` named {@link REFERENCE_NAME}
 * carrying temper's product text and allowing `temper explain`, and a rule of the same
 * name over the harness's sources and projections that routes to it — a file tool fires
 * the rule where the skill's description may not match. `description` hydrates the
 * skill's trigger; `satisfies` lets the skill fill a requirement. Spread `members` into
 * `harness({ members })`.
 *
 * # Throws
 * If `description` is blank — a skill's description is how a session finds it.
 */
export function reference(init: ReferenceInit = {}): Playbook {
  const trigger = init.description ?? TRIGGER;
  if (trigger.trim() === "") {
    throw new Error(
      "reference: `description` is the trigger a session loads the skill by — write one, " +
        "or omit it for temper's own.",
    );
  }
  const member = skill({
    name: REFERENCE_NAME,
    description: trigger,
    prose: span(SKILL_TEXT),
    satisfies: [...(init.satisfies ?? [])],
    // The allow joins a declared settings member only, its command rendered at emit. A trailing ` *` also matches the bare command (code.claude.com/docs/en/permissions,
    // "Wildcard patterns", retrieved 2026-11-30), so one rule allows the overview and every target.
    needs: [bash(`${EXPLAIN} *`)],
  });
  const routing = rule({
    name: REFERENCE_NAME,
    paths: [SOURCE_GLOB],
    prose: blocks(
      span(RULE_FACTS),
      linkedText(
        linked`Before adding to, restructuring, or changing this harness, use the \`${mentionOf(member)}\` skill: it carries the method, and \`${EXPLAIN}\` answers what is contracted here.`,
      ),
    ),
  });
  DECLARED_RULES.add(routing);
  for (const written of [member, routing]) if (written.prose !== undefined) PRODUCT_PROSE.add(written.prose);
  return { rule: routing, skill: member, topics: [], members: [routing, member] };
}

/**
 * The one tool every gate hook in `harness` runs — its address, or `null` for the temper
 * package's bin when the gate hooks declare none or there are none.
 *
 * # Throws
 * If two gate hooks run different tool members: the routing rule names one command.
 */
function gateCommandTool(harness: Harness): string | null {
  const tools = new Set<Member | null>();
  for (const member of harness.members) {
    const tool = gateHookTool(member);
    if (tool !== undefined) tools.add(tool);
  }
  if (tools.size > 1) {
    const named = [...tools].map((tool) => (tool === null ? "the temper package's bin" : `tool \`${tool.name}\``));
    throw new Error(
      `reference: the gate hooks run different tools (${named.join(", ")}), and the \`temper\` rule names one ` +
        "command — give every `gateHook(...)` the same `tool`, or none.",
    );
  }
  const [tool] = tools;
  return tool === undefined || tool === null ? null : memberAddress(tool, isRootHosted);
}

/** `member` carrying the tool its {@link COMMAND_SLOT} renders from. */
function withCommandTool(member: Member, tool: string | null): Member {
  return { ...member, fields: [...member.fields, [COMMAND_TOOL_KEY, tool] as const] };
}

/** Whether a kind's documents are committed — every locus but an `at` locus marked `local`. */
function committed(facts: KindFacts): boolean {
  return !(facts.locus.kind === "at" && facts.locus.commitment === "local");
}

/**
 * The globs the reference's rule loads on: the program's sources, then every file a
 * committed kind in play occupies — the harness's projections, named by locus so the
 * rule grows with the kinds declared, never with the documents. A member of a `local`
 * kind stays out: a committed rule cannot carry what one machine alone declared.
 */
function harnessPaths(harness: Harness): string[] {
  const view: Harness = {
    ...harness,
    members: harness.members.filter((member) => committed(member.facts)),
    expect: harness.expect.filter((binding) => committed(binding.kind.facts)),
    admit: harness.admit.filter((admission) => committed(admission.host.facts)),
  };
  const projections = kindsInPlay(view)
    .filter(committed)
    .flatMap((facts) => kindLocusGlobs(facts, view));
  return [...new Set([SOURCE_GLOB, ...projections])].sort(compareStrings);
}

/**
 * `harness` with every declared routing rule's paths derived from it — the one view emit
 * compiles, so the projection and the declaration rows agree — and the rule and each
 * settings member, whose derived allow names the command, carrying the gate hooks' tool
 * for the engine to render. A harness carrying none comes back as is.
 *
 * # Throws
 * If the gate hooks run different tool members ({@link gateCommandTool}).
 */
export function withReference(harness: Harness): Harness {
  if (!harness.members.some((member) => DECLARED_RULES.has(member))) return harness;
  const paths = harnessPaths(harness);
  const tool = gateCommandTool(harness);
  return {
    ...harness,
    members: harness.members.map((member) => {
      if (DECLARED_RULES.has(member)) {
        const routed = { ...member, fields: member.fields.map(([key, value]) => [key, key === "paths" ? paths : value] as const) };
        return withCommandTool(routed, tool);
      }
      return member.kind === settings.key ? withCommandTool(member, tool) : member;
    }),
  };
}
