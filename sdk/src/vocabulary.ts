/**
 * The block vocabulary: the embedded kinds a body is typed into, each a **node** that
 * represents one piece of information in the harness graph. Its leaves are the
 * information, its edge fields the relations it draws, and its render the markdown a
 * session reads. A session reads only that markdown; the types serve whoever writes
 * `.temper/`, the gate, and the loop.
 *
 * temper's opinion lives here as shape: what each node must carry, the edges it may
 * draw, which nodes each host admits ({@link admission}), and the advisory contracts
 * over those edges ({@link vocabularyContracts}). Every kind is an ordinary declared
 * kind, so a consumer admits these, extends them, or declares its own instead.
 */

import type { Admission, ExpectBinding } from "./assembly.js";
import { clause, degree, deny } from "./contract.js";
import type { EmbeddedMemberValue, Input, KindDefinition, LeafValue, Member } from "./kind.js";
import { embeddedMemberValue, isTool, kind } from "./kind.js";
import { memberAddress } from "./member-address.js";
import { isRootHosted } from "./kind.js";
import type { Text } from "./prose.js";
import { blocks } from "./prose.js";
import type { Blocks } from "./prose.js";
import { memory, requirement, rule, skill, supportingDoc, tool } from "./builtins.js";

/** A leaf's authored words: a plain string, or a `text` carrying mentions. */
export type Words = string | Text;

const embedded = { locus: { kind: "embedded" }, unitShape: "file" } as const;

/**
 * The `serves` edge every node may draw: to each requirement whose intent it carries. A
 * list, since one rule often rests on several principles; each element is its own edge.
 */
const serves = { field: "serves", to: [requirement], many: true } as const;

/** A heading at `level`, the depth {@link doc} gave the node from its position. */
function heading(level: string | undefined, title: string | undefined): string {
  return `${"#".repeat(Number(level ?? "1"))} ${title ?? ""}`;
}

/** The parts of a render, blank ones dropped, joined as paragraphs. */
function paragraphs(...parts: readonly (string | undefined)[]): string {
  return parts.filter((part): part is string => part !== undefined && part !== "").join("\n\n");
}

/**
 * A heading over the nodes {@link doc} nests beneath it: the one node that groups rather
 * than informs. Its level is its depth, never authored.
 */
export const section = kind<{ title: string; level: string }>(
  { name: "section", ...embedded, leaves: { title: true, level: true } },
  { render: (value) => heading(value.leaves.level, value.leaves.title) },
);

/** Context a reader needs, stated without imperative force. */
export const orientation = kind<{ says: string; serves: readonly string[] }>(
  { name: "orientation", ...embedded, leaves: { says: true, serves: true }, edgeFields: [serves] },
  { render: (value) => value.leaves.says ?? "" },
);

/** An instruction: the one node that carries imperative force. */
export const directive = kind<{ says: string; serves: readonly string[] }>(
  { name: "directive", ...embedded, leaves: { says: true, serves: true }, edgeFields: [serves] },
  { render: (value) => value.leaves.says ?? "" },
);

/**
 * One line of a router: the moment to open a topic, and a link to it rendered from the
 * resolved target, so a renamed or moved topic re-renders its link.
 */
export const route = kind<{ when: string; topic: string }>(
  { name: "route", ...embedded, leaves: { when: true, topic: true }, edgeFields: [{ field: "topic", to: [supportingDoc] }] },
  {
    render: (value) => {
      const target = value.targets.topic;
      return target === undefined ? "" : `- When ${value.leaves.when}: read [${target.name}](${target.path}).`;
    },
  },
);

/** A procedure's leaves; its steps are its `steps` collection, ordered by position. */
export interface ProcedureFields {
  title: string;
  level: string;
  outcome: string;
  check: string;
  serves: readonly string[];
}

/**
 * How to do one thing: what done means, its steps in order, and the check that confirms
 * it. A step's number is its position. An invariant's `fix` edge lands here.
 */
export const procedureNode = kind<ProcedureFields>(
  {
    name: "procedure",
    ...embedded,
    leaves: { title: true, level: true, outcome: true, check: true, serves: true },
    edgeFields: [serves],
  },
  {
    render: (value) => {
      const steps = (value.collections.steps ?? []).map((step, i) =>
        [`${i + 1}. ${step.leaves.do ?? ""}`, ...(step.leaves.why === undefined ? [] : [`   Why: ${step.leaves.why}`])].join("\n"),
      );
      return paragraphs(
        value.leaves.title === undefined ? undefined : heading(value.leaves.level, value.leaves.title),
        `**Done means:** ${value.leaves.outcome ?? ""}`,
        steps.join("\n"),
        `**Check:** ${value.leaves.check ?? ""}`,
      );
    },
  },
);

/** An invariant's leaves; `why`, `check`, `fix` and `serves` may be absent. */
export interface InvariantFields {
  title: string;
  level: string;
  rule: string;
  why: string;
  tell: string;
  holder: string;
  held: string;
  check: string;
  fix: string;
  serves: readonly string[];
}

/**
 * What must always hold: its rule, why, the tell a violation shows, and what holds it. A
 * check holder is an edge to the `tool` that executes the judgment; `held` is the species
 * the gate judges. One node type in two hosts: composed into a topic, or read off a spec
 * document as a layout collection entry, whose sub-headings (`Rule`, `Tell`, `Holder`,
 * `Check`, `Fix`, `Serves`) name its leaves and its edges. The `fix` edge names the procedure that restores it, which is where a
 * loop learns a violation is its to fix.
 */
export const invariant = kind<InvariantFields>(
  {
    name: "invariant",
    ...embedded,
    leaves: {
      title: true,
      level: true,
      rule: true,
      why: true,
      tell: true,
      holder: true,
      held: true,
      check: true,
      fix: true,
      serves: true,
    },
    edgeFields: [{ field: "check", to: [tool] }, { field: "fix", to: [procedureNode] }, serves],
  },
  {
    render: (value) => {
      const { level, title, rule, why, tell, holder } = value.leaves;
      const fix = value.targets.fix;
      return paragraphs(
        heading(level, title),
        rule,
        why,
        `**Tell:** ${tell ?? ""} **Held by:** ${holder ?? ""}`,
        fix === undefined ? undefined : `**Fix:** [${fix.name}](${fix.path}).`,
      );
    },
  },
);

/**
 * An external fact: a claim about a tool or platform this code depends on, what it means
 * for the work, and its source — a cited document or a probe with its version.
 */
export const fact = kind<{ claim: string; level: string; detail: string; source: string; serves: string }>(
  {
    name: "fact",
    ...embedded,
    leaves: { claim: true, level: true, detail: true, source: true, serves: true },
    edgeFields: [serves],
  },
  {
    render: (value) =>
      paragraphs(heading(value.leaves.level, value.leaves.claim), value.leaves.detail, `**Source:** ${value.leaves.source ?? ""}`),
  },
);

/** A roll-up of invariants' rules or facts' claims, one line each — derived by {@link summaryOf}, never authored. */
export const summary = kind<{ lines: string }>(
  { name: "summary", ...embedded, leaves: { lines: true } },
  { render: (value) => value.leaves.lines ?? "" },
);

/** Every kind in the vocabulary, in declaration order. */
export const vocabulary = [section, orientation, directive, route, procedureNode, invariant, fact, summary] as const;

/** What a node may name as its intent: a requirement member, or its `root/requirement/<name>` address. */
export type Intent = Member | string;

function intentLeaf(serves: Intent | readonly Intent[] | undefined): { serves?: readonly string[] } {
  if (serves === undefined) return {};
  const intents: readonly Intent[] = Array.isArray(serves) ? serves : [serves as Intent];
  if (intents.length === 0) return {};
  return { serves: intents.map((intent) => (typeof intent === "string" ? intent : memberAddress(intent, isRootHosted))) };
}

/**
 * `value` as composed into `host`, with the `serves` edges it draws: its own where it
 * names any, else each requirement the nearest enclosing member satisfies — `host`, or,
 * where `host` satisfies nothing, the member nesting it, and so on outward (a skill's
 * topic takes its skill's). A value whose kind declares no `serves` edge to a
 * requirement, or whose enclosing members satisfy nothing, is returned as authored.
 *
 * Emit's render and the lock's row both read a value through this, so the derived edges
 * are the node's own on the wire and the gate judges them as any edge.
 */
export function withEnclosingIntent(host: Member, value: EmbeddedMemberValue): EmbeddedMemberValue {
  const draws = (value.edgeFields ?? []).some(
    (edge) => edge.field === serves.field && edge.many === true && edge.to.some((target) => target.key === requirement.key),
  );
  if (!draws || value.leaves[serves.field] !== undefined) return value;
  let enclosing: Member | undefined = host;
  while (enclosing !== undefined && enclosing.satisfies.length === 0) enclosing = enclosing.host;
  if (enclosing === undefined) return value;
  const addresses = enclosing.satisfies.map((name) =>
    memberAddress({ kind: requirement.key, name, facts: requirement.facts } as unknown as Member, isRootHosted),
  );
  return { ...value, leaves: { ...value.leaves, [serves.field]: addresses } };
}

/** Compose an orientation node. */
export const orient = (key: string, says: Words, init: { serves?: Intent | readonly Intent[] } = {}): EmbeddedMemberValue =>
  embeddedMemberValue({ kind: orientation, key, leaves: { says, ...intentLeaf(init.serves) } as Record<"says" | "serves", LeafValue> });

/** Compose a directive node. */
export const direct = (key: string, says: Words, init: { serves?: Intent | readonly Intent[] } = {}): EmbeddedMemberValue =>
  embeddedMemberValue({ kind: directive, key, leaves: { says, ...intentLeaf(init.serves) } as Record<"says" | "serves", LeafValue> });

/** Compose a route to the topic at `address` — its host-qualified address. */
export const routeTo = (when: Words, address: string, key: string): EmbeddedMemberValue =>
  embeddedMemberValue({ kind: route, key, leaves: { when, topic: address } });

/**
 * What holds an invariant: a **check** (the `tool` that executes the judgment, and `in`,
 * the file that carries it, an input the lock fingerprints so deleting it refuses at emit),
 * a **review** naming the reader whose judgment holds it, or `"none"`. The edge reaches the
 * runner, a member; the file is no member, so it rides as the input.
 */
export type Holder =
  | { readonly check: Member; readonly in: Input; readonly says: Words }
  | { readonly review: Words }
  | "none";

/** What {@link invariantOf} takes. */
export interface InvariantInit {
  /** The node's key, unique among its host's invariants. */
  readonly key: string;
  /** The heading it takes. */
  readonly title: string;
  /** The invariant, one line — what a summary rolls up. */
  readonly rule: string;
  /** Why it holds: the reason, never further rules. */
  readonly why?: Words;
  /** The observable sign of a violation at one place. */
  readonly tell: Words;
  /** What holds it. */
  readonly held: Holder;
  /** The procedure that restores it — its address, as {@link procedureAddress} spells it. */
  readonly fix?: string;
  /** The requirement whose intent it carries. */
  readonly serves?: Intent | readonly Intent[];
}

/**
 * An invariant node, the fields a summary reads off it (its title and rule), and the
 * inputs its check fingerprints on the host member.
 */
export interface InvariantNode {
  readonly value: EmbeddedMemberValue;
  readonly title: string;
  readonly rule: string;
  readonly inputs: readonly Input[];
}

/**
 * Compose an invariant node. A topic built by `standard()` carries its `inputs`; a body
 * composed by hand spreads them into the hosting member's.
 *
 * # Throws
 * If a check names no `tool(...)` member, or no file it holds the invariant in.
 */
export function invariantOf(init: InvariantInit): InvariantNode {
  const held = init.held;
  const leaves: Record<string, LeafValue> = { title: init.title, level: "1", rule: init.rule, tell: init.tell };
  if (init.why !== undefined) leaves.why = init.why;
  if (held === "none") {
    leaves.held = "none";
    leaves.holder = "nothing.";
  } else if ("review" in held) {
    leaves.held = "review";
    leaves.holder = held.review;
  } else {
    if (!isTool(held.check)) {
      throw new Error(`invariant \`${init.key}\`: \`check\` names what executes the judgment — pass a \`tool(...)\` member.`);
    }
    if ((held as { in?: Input }).in === undefined) {
      throw new Error(
        `invariant \`${init.key}\`: a check holder names \`in\`, the file that carries the judgment — ` +
          "a check with nothing deletable behind it is held by nothing the gate can see.",
      );
    }
    leaves.held = "check";
    leaves.holder = held.says;
    leaves.check = memberAddress(held.check, isRootHosted);
  }
  if (init.fix !== undefined) leaves.fix = init.fix;
  Object.assign(leaves, intentLeaf(init.serves));
  const inputs = held !== "none" && "check" in held ? [held.in] : [];
  const typed = leaves as Readonly<Record<keyof InvariantFields, LeafValue>>;
  return { value: embeddedMemberValue({ kind: invariant, key: init.key, leaves: typed }), title: init.title, rule: init.rule, inputs };
}

/** What {@link factOf} takes. */
export interface FactInit {
  readonly key: string;
  /** The fact, one line — its heading, and what a summary rolls up. */
  readonly claim: string;
  /** What it means for the work: the consequence, and what to do instead. */
  readonly detail: Words;
  /** Where it was learned: a document with its retrieval date, or a probe with its version. */
  readonly source: Words;
  readonly serves?: Intent | readonly Intent[];
}

/** A fact node, and the field a summary reads off it: its claim. */
export interface FactNode {
  readonly value: EmbeddedMemberValue;
  readonly claim: string;
}

/**
 * Compose a fact node.
 *
 * # Throws
 * If `source` is blank: an external fact is cited, or marked `UNVERIFIED`.
 */
export function factOf(init: FactInit): FactNode {
  const source = typeof init.source === "string" ? init.source : init.source.template;
  if (source.trim() === "") {
    throw new Error(
      `fact \`${init.key}\`: \`source\` is blank — cite the document (with its retrieval date) or the probe ` +
        "(with its version) it was learned from, or write `UNVERIFIED`.",
    );
  }
  const leaves = { claim: init.claim, level: "1", detail: init.detail, source: init.source, ...intentLeaf(init.serves) };
  return {
    value: embeddedMemberValue({ kind: fact, key: init.key, leaves: leaves as Record<"claim" | "level" | "detail" | "source" | "serves", LeafValue> }),
    claim: init.claim,
  };
}

/** One step: what to do, and why where the reason is not obvious from the step. */
export type Step = Words | { readonly do: Words; readonly why: Words };

/** What {@link procedureOf} takes. */
export interface ProcedureInit {
  /** The node's key — a playbook keys it by its topic's name. */
  readonly key: string;
  /** Its heading; absent where a section above it already titles it. */
  readonly title?: string;
  /** What is true when the procedure is done. */
  readonly outcome: Words;
  readonly steps: readonly [Step, ...Step[]];
  /** How the one doing it confirms it is done. */
  readonly check: Words;
  readonly serves?: Intent | readonly Intent[];
}

/** Compose a procedure node: its steps are a collection keyed by position. */
export function procedureOf(init: ProcedureInit): EmbeddedMemberValue {
  const steps = init.steps.map((step, i) => ({
    key: `${i + 1}`,
    leaves: (typeof step === "string" || "template" in step ? { do: step } : { do: step.do, why: step.why }) as Record<string, Words>,
  }));
  const leaves = {
    ...(init.title === undefined ? {} : { title: init.title }),
    level: "1",
    outcome: init.outcome,
    check: init.check,
    ...intentLeaf(init.serves),
  };
  return embeddedMemberValue({
    kind: procedureNode,
    key: init.key,
    leaves: leaves as Record<keyof ProcedureFields, LeafValue>,
    collections: { steps },
  });
}

/**
 * The address of the procedure a playbook's topic carries, for an invariant's `fix`:
 * `skill` is the playbook's skill name (a nested playbook's, prefix and all).
 */
export function procedureAddress(skillName: string, topic: string): string {
  return `skill:${skillName}/supporting-doc/${topic}/procedure/${topic}`;
}

/** The line a summary writes for a node by default: an invariant's rule, a fact's claim. */
function ownLine(node: InvariantNode | FactNode): string {
  return "rule" in node ? node.rule : node.claim;
}

/**
 * Derive a summary node: one `- <line>` per invariant or fact, in order, each written from
 * the node's own fields, so the roll-up cannot disagree with what it summarizes. `line`
 * writes a node's line from those fields, as a title-led summary writes its bold title
 * before the rule; absent, the line is an invariant's rule or a fact's claim.
 */
export function summaryOf<N extends InvariantNode | FactNode>(
  key: string,
  nodes: readonly N[],
  line: (node: N) => string = ownLine,
): EmbeddedMemberValue {
  return embeddedMemberValue({ kind: summary, key, leaves: { lines: nodes.map((node) => `- ${line(node)}`).join("\n") } });
}

/** A heading over its children, as {@link doc} nests it. */
export interface Section {
  readonly title: string;
  readonly key?: string;
  readonly children: readonly Child[];
}

/** What a document holds: a node (or a node with inputs), or a section of more. */
export type Child = EmbeddedMemberValue | InvariantNode | FactNode | Section;

/** A heading over `children`; its key is its title's slug unless given. */
export function sectionOf(title: string, ...children: readonly Child[]): Section {
  return { title, children };
}

const TITLED = new Set(["section", "procedure", "invariant", "fact"]);

function isSection(child: Child): child is Section {
  return "children" in child;
}

function valueOf(child: EmbeddedMemberValue | InvariantNode | FactNode): EmbeddedMemberValue {
  return "value" in child ? child.value : child;
}

function slug(title: string): string {
  return title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
}

/**
 * Lower a document tree to a typed body. A titled node's heading level is its depth: a
 * top-level one is `#`, each section nests its children one deeper. Headings nest by
 * position, so no node's words open a heading of their own.
 *
 * # Throws
 * If two sections at once slug to one key, or a node's words open a markdown heading.
 */
export function doc(...children: readonly Child[]): Blocks {
  const values: EmbeddedMemberValue[] = [];
  const keys = new Set<string>();
  const walk = (items: readonly Child[], level: number) => {
    for (const child of items) {
      if (isSection(child)) {
        const key = child.key ?? slug(child.title);
        if (keys.has(key)) throw new Error(`doc(): two sections key \`${key}\` — give one an explicit \`key\`.`);
        keys.add(key);
        values.push(embeddedMemberValue({ kind: section, key, leaves: { title: child.title, level: String(level) } }));
        walk(child.children, level + 1);
        continue;
      }
      const value = valueOf(child);
      refuseHeadingWords(value);
      values.push(
        TITLED.has(value.kind) ? { ...value, leaves: { ...value.leaves, level: String(level) } } : value,
      );
    }
  };
  walk(children, 1);
  return blocks(...values);
}

/**
 * Refuse a node whose words open a markdown heading: a heading is a section's, at the
 * level its position gives it.
 */
function refuseHeadingWords(value: EmbeddedMemberValue): void {
  const words = [
    ...Object.values(value.leaves),
    ...Object.values(value.collections).flatMap((entries) => entries.flatMap((entry) => Object.values(entry.leaves))),
  ];
  for (const word of words) {
    // An address list is edges, never words a heading could open.
    if (Array.isArray(word)) continue;
    const textual = typeof word === "string" ? word : (word as Text).template;
    if (/^#{1,6} /m.test(textual)) {
      throw new Error(
        `doc(): \`${value.kind}\` \`${value.key}\` opens a markdown heading in its words — a heading is a ` +
          "section's, nested by position: wrap the nodes beneath it in `sectionOf(title, ...)`.",
      );
    }
  }
}

/**
 * temper's opinion, as admission — what loads unprompted orients and points, what loads
 * on demand teaches. Memory holds sections, orientations and directives; a rule adds the
 * summary of what its topics hold; a skill routes to its topics or, standing alone,
 * instructs and walks a procedure; a topic teaches, and only a topic holds invariants and
 * facts, so each has one addressable home a fix edge or a summary can reach.
 */
export function admission(): Admission[] {
  const always = [section, orientation, directive];
  return [
    { host: memory, admits: [...always] },
    { host: rule, admits: [...always, summary] },
    { host: skill, admits: [...always, route, procedureNode] },
    { host: supportingDoc, admits: [...always, procedureNode, invariant, fact, summary] },
  ] as Admission[];
}

/**
 * The contracts the vocabulary's edges allow, advisory as every shipped default enters:
 * an invariant held by nothing is a finding. A `fix` edge reaches a procedure by its
 * declared target, so resolution holds it, and a topic nothing reaches is already the
 * `supporting-doc` kind's own default finding.
 */
export const vocabularyContracts: readonly ExpectBinding[] = [
  {
    kind: invariant as KindDefinition<never>,
    clauses: [
      clause(deny("held", ["none"]), {
        severity: "advisory",
        guidance:
          "An invariant held by nothing is a promise no check keeps: name the tool that executes the judgment, or the review that holds it.",
      }),
    ],
  },
];

/**
 * The intent trace, unbound: every invariant and directive draws a `serves` edge. It
 * demands declaration density (specs/intent.md, invariant 1), so no default binds it;
 * an author that wants every binding statement traced binds it in `expect`.
 */
export const intentTrace: readonly ExpectBinding[] = [invariant, directive].map((node) => ({
  kind: node as KindDefinition<never>,
  clauses: [
    clause(degree({ outgoing: { min: 1 }, fields: ["serves"] }), {
      severity: "advisory",
      guidance: "A binding statement that serves no requirement has no stated intent: name the requirement it exists for.",
    }),
  ],
}));
