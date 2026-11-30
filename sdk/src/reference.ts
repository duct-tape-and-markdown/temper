/**
 * The harness reference — temper's operate skill as a playbook a harness declares. Its
 * members spread into `harness({ members })`: a `skill` named `harness-map`, and a rule of
 * that name over the harness's sources and projections routing to it. At emit the rule's
 * paths derive from the kinds in play, and the skill's
 * description and body render from the program's own declarations: the product's
 * mechanics, then one index line per declared pattern and per contracted requirement, and a
 * description naming those requirements so every session starts knowing which are taken.
 * `SKILL.md` stands within the budget a compaction re-attaches, so the index lines it has no
 * room for move to an `index.md` topic, and the kinds in play are one pointer to `kinds.md`.
 * Every unit gets its topic flat beside `SKILL.md`, a `supporting-doc`: `pattern-<p>.md`
 * carries a pattern's axes, its members as the surfaces they fill, and the requirements
 * they fill; `kind-<k>.md` carries the kind's counsel, locus, fields, edges in and
 * out with their intent, the contract in force over it — counsel and clauses each marked
 * built-in or authored, a clause by name and severity alone, since its reason is the
 * finding's and `explain`'s to give — and its requirements; `requirement-<r>.md` the
 * requirement's prose, what holds it, and its owners. A kind topic names no member but
 * the `tool` topic's commands, so it grows with declarations, never with documents.
 *
 * It renders only committed declarations: a kind at a `local` locus (the dial among
 * them) and every member of one stay out of the index, since a committed projection
 * cannot carry what one machine alone declared.
 */

import type { Harness } from "./assembly.js";
import type { Clause, Verifier } from "./contract.js";
import type { KindFacts, Member } from "./kind.js";
import { absenceGatesOf, isRootHosted, isRootHostedKind, isTool, locusPattern } from "./kind.js";
import { rule, skill, supportingDoc } from "./builtins.js";
import {
  clauseField,
  compareStrings,
  contractedRequirements,
  isShippedClause,
  isShippedKind,
  kindEdges,
  kindLocusGlobs,
  kindsInPlay,
  listItem,
  shippedDefaultContract,
  targetList,
} from "./declarations.js";
import type { ContractedRequirement, EdgeIntent } from "./declarations.js";
import { readLockfile } from "./lockfile.js";
import { memberAddress, nestedAddress } from "./member-address.js";
import { patternOf } from "./pattern-origin.js";
import type { PatternOrigin } from "./pattern-origin.js";
import type { Playbook } from "./playbook.js";
import { blocks, joined, linked, linkedText, mentionOf, span } from "./prose.js";
import type { Linked, Mentionable, Text } from "./prose.js";

/** The reference's skill name — its member lands at `.claude/skills/harness-map/SKILL.md`. An
 * infrequently invoked skill keeps only its name when the listing overflows, so the name
 * says what the skill is. */
export const REFERENCE_NAME = "harness-map";

/**
 * What the reference may declare of its own: the trigger its description opens with, and
 * the requirements it fills. Its body and topics are never authored — they derive from the
 * harness listing it.
 */
export interface ReferenceInit {
  /**
   * The trigger the skill's description opens with — when a session should load it.
   * Absent, temper's own trigger. Either way the rendered description closes by naming
   * the harness's contracted requirements, which derive from what is declared.
   */
  readonly description?: string;
  /** The requirements this member fills — every member's `satisfies` edge. */
  readonly satisfies?: readonly string[];
}

/** The declared references, awaiting their render from the harness that lists them. */
const DECLARED = new WeakSet<Member>();

/** The declared references' routing rules, awaiting their paths from the harness that lists them. */
const DECLARED_RULES = new WeakSet<Member>();

/** The program's own sources — the workspace every member is authored in. */
const SOURCE_GLOB = ".temper/**";

/** The routing rule's standing facts: what the files it loads on are, and how they change. */
const RULE_FACTS = `# This harness

This file belongs to the temper harness: \`.temper/\` holds the program that declares it,
and the other files this rule loads on are the members that program emits. Change a
projection through the module or prose file that owns it, then run \`temper emit\`;
a direct edit is drift that \`check\` and \`guard\` report.`;

/**
 * The method an agent operating the gate needs, whatever the harness — run the gate,
 * read a finding, and change the harness: what is contracted first, satisfy before add,
 * intent before structure, a finding as feedback on the contract. No opinion about what a good
 * harness is: that lives in the contracts.
 */
const MECHANICS = `# Operating the temper gate

\`temper\` is one gate over a Claude Code harness, placed wherever the harness is
authored, changed, or used. This skill is how to *operate* that gate. It carries no
opinion about what a good harness is — that lives in the SDK program's contracts,
which you bind, extend, or fork.

## Run the gate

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
- \`temper schema --kind <kind>\` — emit the active contract as an editor JSON Schema,
  the same gate shifted to the keystroke.

## Author a custom kind's layout

When a host document interleaves prose and typed members — a spec with its
invariants, a rule with its clauses — declare a **layout** on the kind and author
the document in place. A layout types the body's heading tree in three
primitives: **prose** (verbatim words), a **field section** (a heading whose span
fills a named field, intent among them), and a **member collection** (a heading
whose child headings are each one member of a named kind). A field section the
kind marks as an edge field declares the member's edges, \`satisfies\` among them.

A layout has one face — the reader: the document is the authored home, so \`check\`
reads its members off the file and \`emit\` never regenerates it. Author the prose
and the members directly; declaring the layout is what puts that content under
the gate.

## Read a diagnostic

Each finding names its clause (the \`code\`, e.g. \`skill.forbidden-keys\`), the artifact
it is about, and what failed. A \`required\` finding blocks; an \`advisory\` one is a
recommendation. The clause id is the contract clause that fired — read it against the
contract for that kind to see exactly what was checked.

## Change the harness

The method, whatever the harness:

1. **Find what is contracted near the change.** Read this map's topic for the
   requirement, pattern or kind your change touches before touching it.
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

This map's guidance is advisory: it says what is contracted, never that the harness is
closed, and new members are expected. The map is a projection of the program, so where
the two disagree the source wins until \`temper emit\` refreshes the map.
`;

/** The trigger every reference description opens with, before its requirements. */
const TRIGGER =
  "Use when operating the temper gate on this harness — running `temper emit` or `temper check`, " +
  "reading a temper finding, deciding whether to fix a member or challenge its contract — " +
  "or before adding to or restructuring the harness.";

/**
 * Declare the harness reference as a playbook: a `skill` named {@link REFERENCE_NAME}
 * whose description and body `emit` renders from the harness listing it, and a rule of
 * the same name over the harness's sources and projections that routes to it — a file
 * tool fires the rule where the skill's description may not match. `description` hydrates
 * the description's trigger; `satisfies` lets the skill fill a requirement — and so list
 * itself as that requirement's owner. Spread `members` into `harness({ members })`.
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
    prose: span(MECHANICS),
    satisfies: [...(init.satisfies ?? [])],
  });
  DECLARED.add(member);
  const routing = rule({
    name: REFERENCE_NAME,
    paths: [SOURCE_GLOB],
    prose: blocks(
      span(RULE_FACTS),
      linkedText(
        linked`Before adding to, restructuring, or changing this harness, use the \`${mentionOf(member)}\` skill: its map is the contract in force here, and it routes to one topic per pattern, requirement and kind.`,
      ),
    ),
  });
  DECLARED_RULES.add(routing);
  return { rule: routing, skill: member, topics: [], members: [routing, member] };
}

/** Whether a kind's documents are committed — every locus but an `at` locus marked `local`. */
function committed(facts: KindFacts): boolean {
  return !(facts.locus.kind === "at" && facts.locus.commitment === "local");
}

/** The program as the reference may render it: its committed members, and the kinds in play over them. */
function committedView(harness: Harness): Harness {
  return {
    ...harness,
    members: harness.members.filter((member) => committed(member.facts)),
    expect: harness.expect.filter((binding) => committed(binding.kind.facts)),
    admit: harness.admit.filter((admission) => committed(admission.host.facts)),
  };
}

/**
 * What holds a requirement's behavior, as its requirement topic states it — a declared
 * verifier, or that it is unheld. The two read distinctly: a review names the reader
 * whose judgment holds the requirement, while unheld names that nothing judges it.
 */
function heldBy(verifier: Verifier | undefined): string {
  switch (verifier?.species) {
    case undefined:
      return "It is unheld — no verifier is declared, so nothing judges its behavior.";
    case "review":
      return `It is held by review: ${verifier.prose}`;
    case "script":
      return `It is held by script: \`${verifier.path}\`.`;
    case "telemetry":
      return `It is held by telemetry over ${verifier.events.map((event) => `\`${event}\``).join(", ")}.`;
  }
}

/** The body of a requirement's topic — its prose, what holds it, and the members that own it. */
function requirementTopic(requirement: ContractedRequirement): string {
  const owners =
    requirement.satisfiers.length === 0
      ? "No member fills it yet."
      : requirement.satisfiers.map((owner) => `- \`${owner.address}\``).join("\n");
  return [
    `# The \`${requirement.name}\` requirement`,
    requirement.prose,
    `## Verifier\n\n${heldBy(requirement.verifier)}`,
    `## Owners\n\n${owners}`,
  ].join("\n\n");
}

/** The topic file name a requirement's index line links to — without its `.md`, the doc's identity. */
function requirementTopicName(name: string): string {
  return `requirement-${name}`;
}

/** The topic file name a kind's index line links to — without its `.md`, the doc's identity. */
function kindTopicName(name: string): string {
  return `kind-${name}`;
}

/** Where a kind's members live, as its topic states it — the locus and the globs it occupies. */
function locusSection(facts: KindFacts, globs: readonly string[]): string {
  const { locus } = facts;
  const gates = locus.kind === "at" ? absenceGatesOf(locus) : [];
  const gateNote = (glob: string): string => {
    const gate = locus.kind === "at" ? gates.find((g) => locusPattern(locus.root, g.glob) === glob) : undefined;
    if (gate === undefined) return "";
    const named = gate.absent.map((path) => `\`${path}\``).join(", ");
    return ` — at launch, loaded only where none of ${named} sits in the working directory or above; in a subdirectory, on demand only where that subdirectory has none of its own; an import still reaches it`;
  };
  const listed = globs.map((glob) => `- \`${glob}\`${gateNote(glob)}`).join("\n");
  switch (facts.locus.kind) {
    case "at":
      return `Each member is its own document, at:\n\n${listed}`;
    case "nested-file":
      return globs.length === 0
        ? "Each member is a file nested in a host's unit, and no host in play templates it."
        : `Each member is a file nested in a host's unit, at:\n\n${listed}`;
    case "embedded":
      if (isRootHostedKind(facts)) return "Each member is embedded in the harness root and owns no file.";
      return globs.length === 0
        ? "Each member is embedded in a host's document, and no host in play templates or admits it."
        : `Each member is embedded in a host's document, at:\n\n${listed}`;
  }
}

/** The fields a kind's topic lists — its leaf set, then any counselled field beyond it, edge fields aside. */
function fieldLines(facts: KindFacts): string[] {
  const edges = new Set((facts.edgeFields ?? []).map((edge) => edge.field));
  const counsel = (facts.fieldGuidance ?? {}) as Record<string, string | undefined>;
  const names = [...new Set([...Object.keys(facts.leaves ?? {}), ...Object.keys(counsel)])];
  return names.filter((name) => !edges.has(name)).map((name) => listItem(`\`${name}\``, counsel[name]));
}

/** Where a piece of the contract in force comes from: temper ships it, or the program authors it. */
function provenance(builtIn: boolean): string {
  return builtIn ? "built-in" : "authored";
}

/**
 * One clause bound over a kind, as its topic points at it: the predicate, its field, its
 * severity and its provenance. Never its guidance — the reason is the finding's to give.
 */
function clauseLine(clause: Clause): string {
  const field = clauseField(clause.predicate);
  const on = field === undefined ? "" : ` on \`${field}\``;
  return `- \`${clause.predicate.key}\`${on} (${clause.severity}, ${provenance(isShippedClause(clause))})`;
}

/**
 * The commands a `tool` topic lists — each composed tool, its command, and for a
 * `{ package, bin }` tool the version its program's lockfile records. A tool is a
 * declaration of what the harness runs, so its topic is where the version is read.
 */
function commandLines(view: Harness): string[] {
  const tools = view.members.filter(isTool);
  if (tools.length === 0) return [];
  const lockfile = tools.some((tool) => tool.fields.some(([key]) => key === "package"))
    ? readLockfile(process.cwd())
    : undefined;
  return [...tools]
    .sort((a, b) => compareStrings(a.name, b.name))
    .map((tool) => {
      const leaf = (name: string) => tool.fields.find(([key]) => key === name)?.[1] as string | undefined;
      const head = `\`${nestedAddress("root", tool.kind, tool.name)}\``;
      const pkg = leaf("package");
      if (pkg !== undefined) {
        const version = lockfile?.version(pkg);
        const locked =
          lockfile === undefined
            ? "no lockfile records it"
            : version === undefined
              ? `not in \`${lockfile.name}\``
              : `version ${version}, locked by \`${lockfile.name}\``;
        return listItem(head, `the bin \`${leaf("bin") ?? ""}\` of \`${pkg}\` — ${locked}.`);
      }
      const file = leaf("file");
      if (file !== undefined) return listItem(head, `the committed file \`${file}\`.`);
      return listItem(head, `the system tool \`${leaf("system") ?? ""}\` on the PATH, claiming no version.`);
    });
}

/** The body of a kind's topic — every declaration over the kind, and no member of it but a tool's command. */
function kindTopic(
  facts: KindFacts,
  view: Harness,
  kinds: readonly KindFacts[],
  requirements: readonly ContractedRequirement[],
  link: TopicLink,
): Linked {
  const counsel = facts.guidance?.trim();
  const fields = fieldLines(facts);
  const commands = facts.name === "tool" ? commandLines(view) : [];
  const { outbound, inbound } = kindEdges(facts, kinds);
  const edge = (head: string, intent: EdgeIntent["intent"]) => listItem(head, intent ?? "no intent declared.");
  const edges = [
    ...(outbound.length === 0
      ? []
      : [`### Out\n\n${outbound.map((e) => edge(`\`${e.field}\` → ${targetList(e.to)}`, e.intent)).join("\n")}`]),
    ...(inbound.length === 0
      ? []
      : [`### In\n\n${inbound.map((e) => edge(`\`${e.from}\`.\`${e.field}\` → here`, e.intent)).join("\n")}`]),
  ];
  const bindings = view.expect.filter((binding) => binding.kind.facts.name === facts.name);
  const clauses = bindings.flatMap((binding) => binding.clauses);
  const shipped = shippedDefaultContract(facts.name);
  const contract =
    bindings.length === 0
      ? shipped === undefined
        ? "The program binds no clauses over it, and temper ships it no default contract — no clause holds its members."
        : shipped.length === 0
          ? "The program binds no clauses over it, and the default contract temper ships for it is empty — no clause holds its members."
          : `The program binds no clauses over it, so the default contract temper ships for it holds its members:\n\n${shipped.map(clauseLine).join("\n")}`
      : clauses.length === 0
        ? "The program binds it an empty contract — no clause holds its members."
        : clauses.map(clauseLine).join("\n");
  const owned = requirements.flatMap((requirement) => {
    const declared = requirement.kind === facts.name;
    const filled = requirement.satisfiers.some((satisfier) => satisfier.kind === facts.name);
    if (!declared && !filled) return [];
    const how = [declared ? "declared over this kind" : "", filled ? "a member of this kind fills it" : ""]
      .filter((part) => part !== "")
      .join("; ");
    const topic = requirementTopicName(requirement.name);
    return [linked`- \`${requirement.name}\` (${how}) — read [${topic}.md](${link(topic)}).`];
  });
  return joined([
    `# The \`${facts.name}\` kind`,
    counsel === undefined || counsel === ""
      ? "The kind declares no counsel."
      : `Counsel (${provenance(isShippedKind(facts))}):\n\n${counsel}`,
    `## Locus\n\n${locusSection(facts, kindLocusGlobs(facts, view))}`,
    ...(fields.length === 0 ? [] : [`## Fields\n\n${fields.join("\n")}`]),
    ...(edges.length === 0 ? [] : [`## Edges\n\n${edges.join("\n\n")}`]),
    ...(commands.length === 0 ? [] : [`## Commands\n\n${commands.join("\n")}`]),
    `## Clauses\n\n${contract}`,
    ...(owned.length === 0 ? [] : [joined(["## Requirements\n", ...owned], "\n")]),
  ]);
}

/** A topic the reference carries beside `SKILL.md`: its doc name and its body. */
interface Topic {
  readonly name: string;
  readonly body: Text;
}

/** The mention a link to the named topic renders: its doc's path from the linking file. */
type TopicLink = (topic: string) => Mentionable;

/** The compaction budget `SKILL.md` stands within: the tokens a compaction re-attaches of an
 * invoked skill (code.claude.com/docs/en/skills, "Skill content lifecycle", retrieved 2026-11-30). */
export const SKILL_BUDGET_TOKENS = 5_000;

/** The ceiling the rendered `SKILL.md` is held to, short of {@link SKILL_BUDGET_TOKENS} by a
 * margin for its frontmatter keys, the managed note, and the estimate's error on code-dense text. */
const SKILL_CEILING_TOKENS = 4_000;

/** The share of the ceiling the description may take: past it, its requirements are counted, not named. */
const DESCRIPTION_CEILING_TOKENS = 500;

/**
 * A token estimate of `rendered`: about 3.5 English characters a token
 * (platform.claude.com/docs/en/about-claude/glossary, "Tokens", retrieved 2026-11-30).
 * Exact counts are the token-counting endpoint's; the reference never calls out to render.
 */
export function estimatedTokens(rendered: string): number {
  return Math.ceil(rendered.length / 3.5);
}

/** `value` as its file renders it, near enough to estimate: each sibling-topic link as its file name. */
function plain(value: string | Linked): string {
  if (typeof value === "string") return value;
  return value.chunks.reduce((out, chunk, i) => out + chunk + (i < value.targets.length ? `${value.targets[i]!.display}.md` : ""));
}

/** The topic file name a pattern's index line links to — without its `.md`, the doc's identity. */
function patternTopicName(id: string): string {
  return `pattern-${id}`;
}

/** The overflow topic: the index lines `SKILL.md` has no room for. */
const OVERFLOW_TOPIC = "index";

/** The kinds topic: one line per kind in play, each to its kind topic. */
const KINDS_TOPIC = "kinds";

/** One declared pattern as the map renders it: its origin and its members in the view, with their surfaces. */
interface PatternUnit {
  readonly origin: PatternOrigin;
  readonly members: readonly { readonly member: Member; readonly surface: string }[];
}

/** The declared patterns over the view's members, grouped by the pattern that emitted them, in topic order. */
function patternUnits(view: Harness): PatternUnit[] {
  const units = new Map<string, { origin: PatternOrigin; members: { member: Member; surface: string }[] }>();
  for (const member of view.members) {
    const provenance = patternOf(member);
    if (provenance === undefined) continue;
    const unit = units.get(provenance.origin.id) ?? { origin: provenance.origin, members: [] };
    unit.members.push({ member, surface: provenance.surface });
    units.set(provenance.origin.id, unit);
  }
  return [...units.values()].sort((a, b) => compareStrings(a.origin.id, b.origin.id));
}

/** The body of a pattern's topic — its axes, its members as the surfaces they fill, and the requirements they fill. */
function patternTopic(
  unit: PatternUnit,
  kinds: ReadonlySet<string>,
  requirements: readonly ContractedRequirement[],
  link: TopicLink,
): Linked {
  const { origin } = unit;
  const memberLines = unit.members.map(({ member, surface }) => {
    const head = `- \`${memberAddress(member, isRootHosted)}\`: ${surface}`;
    if (!kinds.has(member.kind)) return `${head}.`;
    const topic = kindTopicName(member.kind);
    return linked`${head} — its kind in [${topic}.md](${link(topic)}).`;
  });
  const addresses = new Set(unit.members.map(({ member }) => memberAddress(member, isRootHosted)));
  const filled = requirements.filter((requirement) =>
    requirement.satisfiers.some((satisfier) => addresses.has(satisfier.address)),
  );
  const requirementLines = filled.map((requirement) => {
    const topic = requirementTopicName(requirement.name);
    return linked`- \`${requirement.name}\` — read [${topic}.md](${link(topic)}).`;
  });
  const title = origin.title.charAt(0).toUpperCase() + origin.title.slice(1);
  return joined([
    `# ${title}`,
    ...(origin.axes.length === 0 ? [] : [`## Shape\n\n${origin.axes.map((axis) => `- ${axis}`).join("\n")}`]),
    joined(["## Members\n", ...memberLines], "\n"),
    ...(requirementLines.length === 0 ? [] : [joined(["## Requirements\n", ...requirementLines], "\n")]),
  ]);
}

/** One index line, and the section it sits under. */
interface IndexLine {
  readonly section: "Patterns" | "Requirements";
  readonly line: Linked;
}

/** `lines` as their sections, each under its heading, in the order the lines arrive. */
function indexSections(lines: readonly IndexLine[]): Linked[] {
  return (["Patterns", "Requirements"] as const).flatMap((section) => {
    const held = lines.filter((entry) => entry.section === section).map((entry) => entry.line);
    return held.length === 0 ? [] : [joined([`### ${section}\n`, ...held], "\n")];
  });
}

/**
 * The description: `trigger`, then the contracted requirements by name while they fit the
 * description's share of the budget, and a count of the rest.
 */
function describe(trigger: string, names: readonly string[]): string {
  if (names.length === 0) return trigger;
  const render = (shown: number) => {
    const listed = names.slice(0, shown).map((name) => `\`${name}\``);
    const rest = names.length - shown;
    const tail = rest === 0 ? "" : `${shown === 0 ? "" : ", and "}${rest} more`;
    return `${trigger} Its contracted requirements: ${listed.join(", ")}${tail}.`;
  };
  let shown = names.length;
  while (shown > 0 && estimatedTokens(render(shown)) > DESCRIPTION_CEILING_TOKENS) shown -= 1;
  return render(shown);
}

/**
 * The rendered reference over `harness`: its description — `trigger`, then the contracted
 * requirements — its body, and its topics. The body's units are the declared patterns and
 * the contracted requirements, one index line each, while `SKILL.md` stays within its
 * budget; the lines past it move whole to an `index` topic. The kinds in play are one
 * pointer to a `kinds` topic, whatever their count.
 */
export function renderReference(
  harness: Harness,
  link: TopicLink,
  trigger: string = TRIGGER,
): {
  readonly description: string;
  readonly body: Text;
  readonly topics: readonly Topic[];
} {
  const view = committedView(harness);
  const inPlay = kindsInPlay(view);
  const kinds = inPlay.filter(committed).sort((a, b) => compareStrings(a.name, b.name));
  const requirements = contractedRequirements(view);
  const patterns = patternUnits(view);
  const description = describe(
    trigger,
    requirements.map((requirement) => requirement.name),
  );

  const units: IndexLine[] = [
    ...patterns.map(({ origin }) => {
      const topic = patternTopicName(origin.id);
      return {
        section: "Patterns" as const,
        line: linked`- When you change ${origin.title}, read [${topic}.md](${link(topic)}).`,
      };
    }),
    ...requirements.map(({ name }) => {
      const topic = requirementTopicName(name);
      return {
        section: "Requirements" as const,
        line: linked`- When you fill, change, or move the \`${name}\` requirement, read [${topic}.md](${link(topic)}).`,
      };
    }),
  ];
  const head = [
    "## This harness",
    "Read the topic file for what you are about to change before changing it: it carries " +
      "what this harness declares there and why.",
  ];
  const kindsPointer = linked`### Kinds\n\nFor the contract in force over a kind — its counsel, locus, fields, edges and clauses — read [${KINDS_TOPIC}.md](${link(KINDS_TOPIC)}).`;
  const overflowPointer = (count: number) =>
    linked`### More\n\nThis file indexes what fits within the budget a compaction re-attaches; ${String(count)} more patterns and requirements are indexed in [${OVERFLOW_TOPIC}.md](${link(OVERFLOW_TOPIC)}).`;

  // Lines fit in arrival order; the first that does not, and every line after it, overflow.
  let used = estimatedTokens(
    [`description: ${description}`, MECHANICS, ...head, plain(kindsPointer), plain(overflowPointer(units.length)), ""]
      .join("\n\n"),
  );
  let fits = 0;
  for (const unit of units) {
    const cost = estimatedTokens(`${plain(unit.line)}\n`);
    if (used + cost > SKILL_CEILING_TOKENS) break;
    used += cost;
    fits += 1;
  }
  const inline = units.slice(0, fits);
  const overflow = units.slice(fits);

  const index = joined([
    ...head,
    ...indexSections(inline),
    ...(kinds.length === 0 ? [] : [kindsPointer]),
    ...(overflow.length === 0 ? [] : [overflowPointer(overflow.length)]),
  ]);
  const kindSet = new Set(kinds.map((facts) => facts.name));
  const topic = (name: string, body: Linked): Topic => ({ name, body: linkedText(joined([body, ""], "\n")) });
  return {
    description,
    body: linkedText(joined([MECHANICS, index, ""], "\n")),
    topics: [
      ...patterns.map((unit) => topic(patternTopicName(unit.origin.id), patternTopic(unit, kindSet, requirements, link))),
      ...requirements.map((requirement) =>
        topic(requirementTopicName(requirement.name), joined([requirementTopic(requirement)])),
      ),
      ...(kinds.length === 0
        ? []
        : [
            topic(
              KINDS_TOPIC,
              joined([
                "# The kinds in play",
                joined(
                  kinds.map(
                    ({ name }) =>
                      linked`- When you add or change a \`${name}\` member, read [${kindTopicName(name)}.md](${link(kindTopicName(name))}).`,
                  ),
                  "\n",
                ),
              ]),
            ),
          ]),
      ...kinds.map((facts) => topic(kindTopicName(facts.name), kindTopic(facts, view, inPlay, requirements, link))),
      ...(overflow.length === 0
        ? []
        : [topic(OVERFLOW_TOPIC, joined(["# The rest of this harness's index", ...indexSections(overflow)]))]),
    ],
  };
}

/**
 * The globs the reference's rule loads on: the program's sources, then every file a
 * committed kind in play occupies — the harness's projections, named by locus so the
 * rule grows with the kinds declared, never with the documents.
 */
function harnessPaths(harness: Harness): string[] {
  const view = committedView(harness);
  const projections = kindsInPlay(view)
    .filter(committed)
    .flatMap((facts) => kindLocusGlobs(facts, view));
  return [...new Set([SOURCE_GLOB, ...projections])].sort(compareStrings);
}

/**
 * `harness` with every declared reference rendered from it — the one view emit compiles,
 * so the projection and the declaration rows agree. Each rendered reference brings its
 * topics — one per declared pattern and contracted requirement, the `kinds` topic, and
 * the overflow `index` — as `supporting-doc` members hosted by it, and each declared
 * routing rule takes its paths from it. A harness carrying none comes back as is.
 */
export function withReference(harness: Harness): Harness {
  if (!harness.members.some((member) => DECLARED.has(member) || DECLARED_RULES.has(member))) return harness;
  const rendered = withRenderedSkills(harness);
  // The topics the skills just brought are projections too, so the paths read the rendered roster.
  const paths = harnessPaths(rendered);
  return {
    ...rendered,
    members: rendered.members.map((member) =>
      DECLARED_RULES.has(member)
        ? { ...member, fields: member.fields.map(([key, value]) => [key, key === "paths" ? paths : value] as const) }
        : member,
    ),
  };
}

/** `harness` with every declared reference skill rendered from it, its topics beside it. */
function withRenderedSkills(harness: Harness): Harness {
  return {
    ...harness,
    members: harness.members.flatMap((member) => {
      if (!DECLARED.has(member)) return [member];
      // The declared trigger is the member's own authored description.
      const declared = member.fields.find(([key]) => key === "description")?.[1];
      // Every topic sits beside `SKILL.md` under this member, so a link from the body or
      // from a sibling topic is the same path-form mention of the doc's own address.
      const host = memberAddress(member, isRootHosted);
      const link: TopicLink = (topic) => ({
        address: nestedAddress(host, supportingDoc.key, topic),
        display: topic,
        form: "path",
      });
      const { description, body, topics } = renderReference(
        harness,
        link,
        typeof declared === "string" ? declared : TRIGGER,
      );
      const rendered: Member = {
        ...member,
        prose: body,
        fields: member.fields.map(([key, value]) =>
          key === "description" ? (["description", description] as const) : ([key, value] as const),
        ),
      };
      return [
        rendered,
        ...topics.map((topic) => supportingDoc({ name: topic.name, host: rendered, prose: topic.body })),
      ];
    }),
  };
}
