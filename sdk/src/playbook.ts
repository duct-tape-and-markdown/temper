/**
 * The playbook — one area of guidance emitted across the surfaces Claude Code loads for
 * it: a `rule` holding the area's standing facts and its standards whole, and a `skill`
 * whose `SKILL.md` routes to one `supporting-doc` topic per procedure, every reference
 * between them a typed mention. A standard binds whenever the area is touched, so it
 * renders in the rule Claude Code loads on that touch, never in a topic an agent must
 * choose to open. Each part takes the form its input takes: typed `facts` (a `blocks()`
 * body) type the rule's pointer and the skill's router as directives, and a
 * {@link procedure} or {@link standard} is typed while a plain topic stays prose.
 * The consumer supplies the content (the name, the facts, the description, the topics);
 * the shape supplies the wiring and the wording, whose router is a default the consumer
 * replaces.
 *
 * Its axes: the trigger the area loads on, who may invoke its skill, its topics, its
 * enforcement attachments.
 */

import { GUARD_MATCHER, gateHook, rule, skill, supportingDoc } from "./builtins.js";
import type { Clause, Requirement } from "./contract.js";
import type { KindFacts, Member } from "./kind.js";
import { isRootHosted, templatesOf } from "./kind.js";
import { placementInUnit } from "./emit.js";
import { memberAddress, nestedAddress } from "./member-address.js";
import { recordPattern } from "./pattern-origin.js";
import { bash, capability } from "./needs.js";
import type { Capability } from "./needs.js";
import { blocks, isTextSpan, joined, linked, linkedText, mentionOf } from "./prose.js";
import type { Blocks, Mentionable, Prose, Text } from "./prose.js";
import type { EmbeddedMemberValue, Input } from "./kind.js";
import { direct, doc, entailing, procedureOf, routeTo, sectionOf } from "./vocabulary.js";
import type { Child, Intent, InvariantNode, Step, Words } from "./vocabulary.js";
import type { AreaMode, AreaRow } from "./generated/index.js";

/**
 * Who may invoke the playbook's skill: `"model-and-user"` (the default) leaves both
 * channels live; `"user"` withholds it from Claude, so only `/name` runs it; `"model"`
 * hides it from the `/` menu, so only Claude loads it.
 */
export type PlaybookInvocation = "model-and-user" | "user" | "model";

/**
 * A playbook bound to the files of its area: its rule loads the first time Claude reads a
 * file its `paths` match.
 */
export interface PathsTrigger {
  /** The globs naming the area's files — the rule's `paths`. */
  readonly paths: readonly string[];
  /**
   * When the skill joins the skill listing: `"always"` (the default), so a question asked
   * before any file is read can find it, or `"on-touch"`, gating the listing on the same
   * `paths` — it spends no listing budget until the area is read, and is undiscoverable
   * until then.
   */
  readonly listing?: "always" | "on-touch";
}

/**
 * A playbook nested in a subdirectory: its rule lands in `<dir>/.claude/rules/` and its
 * skill in `<dir>/.claude/skills/`, both loaded on demand once Claude works in that
 * directory (code.claude.com/docs/en/memory, "Organize rules with `.claude/rules/`";
 * code.claude.com/docs/en/skills, "Load skills in monorepos and subdirectories";
 * retrieved 2026-11-24/25). Both members are named by the directory's segments joined
 * with `:` ahead of the playbook's name — `apps/web` and `deploy` are `apps:web:deploy`.
 */
export interface NestedTrigger {
  /** The subdirectory, relative to the harness root — `apps/web`. */
  readonly nested: string;
}

/**
 * What a playbook loads on — a {@link PathsTrigger} or a {@link NestedTrigger}; absent,
 * its rule loads at launch.
 */
export type PlaybookTrigger = PathsTrigger | NestedTrigger;

/**
 * A typed topic body — a {@link procedure}, composed into a topic file once the playbook
 * names its topic, or a {@link standard}, composed into the area's rule.
 */
export interface TopicBody {
  readonly form: "procedure" | "standard";
  /** The topic's body, given the topic's name. */
  readonly compose: (topic: string) => Blocks;
  /** The files its invariants' checks claim by path; the member it renders in carries them. */
  readonly pathClaims: readonly Input[];
}

/**
 * Compose a procedure topic: under its title, the nodes that lead into it (an orientation,
 * or a directive where the lead instructs), then one procedure node keyed by the topic's name — what
 * done means, its steps in order, and the check that confirms it. An invariant's `fix`
 * reaches it at {@link procedureAddress}.
 */
export function procedure(init: {
  title: string;
  before?: readonly Child[];
  outcome: Words;
  steps: readonly [Step, ...Step[]];
  check: Words;
  serves?: Intent;
}): TopicBody {
  const { before, title, ...rest } = init;
  return {
    form: "procedure",
    compose: (topic) => doc(sectionOf(title, ...(before ?? []), procedureOf({ key: topic, ...rest }))),
    pathClaims: [],
  };
}

/**
 * Compose a standard: the nodes that lead into it, its invariants, then the nodes that
 * follow them (the directives an invariant's rule entails) ahead of the last invariant's
 * standards, each invariant carrying its check's path claim onto the area's rule, where the
 * standard renders. Under a `title`, the invariants nest one level beneath it.
 */
export function standard(init: {
  title?: string;
  before?: readonly Child[];
  invariants: readonly [InvariantNode, ...InvariantNode[]];
  after?: readonly Child[];
}): TopicBody {
  // The `after` nodes follow the last invariant ahead of its standards, so they sit under
  // the principle, never under its last standard's heading.
  const invariants = [...init.invariants];
  const last = invariants.length - 1;
  invariants[last] = entailing(invariants[last]!, init.after ?? []);
  const children: Child[] = [...(init.before ?? []), ...invariants];
  return {
    form: "standard",
    compose: () => (init.title === undefined ? doc(...children) : doc(sectionOf(init.title, ...children))),
    pathClaims: init.invariants.flatMap((node) => node.pathClaims),
  };
}

/** One topic the skill routes to — its own file beside `SKILL.md`. */
export interface PlaybookTopic {
  /** The topic's file stem — `<name>.md` beside `SKILL.md`. */
  readonly name: string;
  /** The moment the router sends Claude to it — "deploying to staging". */
  readonly when: string;
  /**
   * The topic itself: a typed {@link procedure} or plain prose, each its own file, or a
   * {@link standard}, which renders in the area's rule and never routes from the skill.
   */
  readonly prose: Prose | TopicBody;
}

/** Whether a topic's body is typed. */
function isTopicBody(prose: Prose | TopicBody): prose is TopicBody {
  return "form" in prose;
}

/** What the router renderer receives: the skill's name and a link per topic. */
export interface RouterView {
  readonly name: string;
  readonly topics: readonly {
    readonly name: string;
    readonly when: string;
    /** The topic's path from `SKILL.md` — a typed mention, never a hand-typed path. */
    readonly link: Mentionable;
  }[];
}

/** The form a topic takes: a typed {@link procedure} or {@link standard}, or plain prose. */
export type TopicForm = TopicBody["form"] | "prose";

/** What the pointer renderer receives: who may invoke the skill, a mention of it, and its topics' forms. */
export interface PointerView {
  readonly invocation: PlaybookInvocation;
  readonly skill: Mentionable;
  /** Each form the skill's topics take, once, in the order procedure, prose — never a standard, which renders in the rule. */
  readonly forms: readonly Exclude<TopicForm, "standard">[];
}

/**
 * The playbook's wording: `router` renders the skill's `SKILL.md` body, `pointer` the
 * line the rule closes on, sending Claude from the area's facts and standards to its
 * procedures.
 */
export interface PlaybookRenderer {
  readonly router: (view: RouterView) => Text;
  readonly pointer: (view: PointerView) => Text;
}

/** The requirements a playbook's rule and its skill each fill — the consumer's own domains. */
export interface PlaybookSatisfies {
  readonly rule?: readonly string[];
  readonly skill?: readonly string[];
}

/**
 * The guard attachment: temper's own `guard` reads every pending edit's path against the
 * area's paths, and `"point"` sends an edit there to the area's rule while `"refuse"`
 * denies it naming the rule.
 */
export interface PlaybookGuard {
  /** What the guard does with an edit on the area. */
  readonly mode: AreaMode;
  /**
   * The {@link tool} the guard hook runs temper as — the same tool the harness's own gate
   * hooks run, so the two hooks are one. Absent, the temper package's bin.
   */
  readonly tool?: Member;
}

/**
 * The precondition attachment: the area's file tools refuse until the playbook's skill is
 * in the acting context — invoked, typed, or preloaded since the last compaction. It
 * rides the same guard hook a {@link PlaybookGuard} places, failing closed. A context
 * gate, never a security boundary: it gates only the file tools on the area's paths.
 */
export interface PlaybookPrecondition {
  /**
   * The {@link tool} the guard hook runs temper as; absent, the temper package's bin. A
   * playbook declaring both a guard and a precondition places one hook, so the two name
   * the same tool.
   */
  readonly tool?: Member;
}

/**
 * What must always be true of the area, held by the harness rather than by a prose MUST.
 * Permission rule syntax is Claude Code's (code.claude.com/docs/en/permissions, retrieved
 * 2026-11-26).
 */
export interface PlaybookAttachments {
  /**
   * Clauses judged over the area's members — its rule, its skill and its topics. They
   * attach to a requirement the playbook publishes, named `playbook:<name>`, that every
   * one of those members satisfies, so the lock records them over exactly that selection.
   */
  readonly clauses?: readonly Clause[];
  /**
   * The paths that need an owner present: each gitignore-style glob, relative to the
   * harness root, derives the `ask` rule `Edit(/<glob>)` — `Edit` covers every built-in
   * tool that edits files, and a leading `/` anchors the pattern at the project
   * ("Read and Edit", "How path patterns match").
   */
  readonly fence?: readonly string[];
  /**
   * The area's task scripts, each the command exactly as its procedure invokes it —
   * `./scripts/deploy.sh staging`. Each derives the allow rule `Bash(<command>)`, which
   * matches that one command and nothing wider ("Wildcard patterns": a rule with no `*`
   * matches one exact command).
   */
  readonly tasks?: readonly string[];
  /**
   * The guard hook over the area's paths — a `PreToolUse` gate hook over the file-writing
   * tools, the same hook the harness's own gates place, so the edge still runs one
   * command. Needs an area with paths: a paths or a nested trigger.
   */
  readonly guard?: PlaybookGuard;
  /**
   * The area's one precondition — its skill in context before a file tool acts on the
   * area. Needs an area with paths, and a skill the model may invoke.
   */
  readonly precondition?: PlaybookPrecondition;
}

/** What {@link playbook} takes. */
export interface PlaybookInit {
  /** The area's name — the rule's file stem and the skill's directory. */
  readonly name: string;
  /**
   * The skill's description — how a session finds it. Required even for a path-triggered
   * playbook, since its rule loads only on a read and never before.
   */
  readonly description: string;
  /**
   * The area's standing facts — the rule's body, before its standards and its pointer to
   * the skill. A `blocks()` body types the playbook: its pointer and router render as
   * directives.
   */
  readonly facts: Text | Blocks;
  /** The procedures and prose topics, one topic file each, and the standards the rule renders. At least one. */
  readonly topics: readonly PlaybookTopic[];
  /** What the area loads on; absent, its rule loads at launch. */
  readonly trigger?: PlaybookTrigger;
  /** Who may invoke the skill; absent, `"model-and-user"`. */
  readonly invocation?: PlaybookInvocation;
  /**
   * The requirements the area fills, per surface — each the `satisfies` edge of that
   * member. Per surface because a requirement may bind the kind that fills it: the
   * standing facts fill one domain, the procedures another. Absent, none.
   */
  readonly satisfies?: PlaybookSatisfies;
  /** Replaces the default wording, either half. */
  readonly render?: Partial<PlaybookRenderer>;
  /** What the harness holds true of the area; absent, nothing. */
  readonly attachments?: PlaybookAttachments;
}

/** The playbook's members — spread `members` into `harness({ members })`. */
export interface Playbook {
  readonly rule: Member;
  /** The routing skill — absent when every topic is a standard, leaving nothing to route to. */
  readonly skill?: Member;
  /** The topic files — the procedures and prose topics, never a standard. */
  readonly topics: readonly Member[];
  /** The guard hook a guard or precondition attachment places, when the playbook declares one. */
  readonly guard?: Member;
  /** The rule, the skill when there is one, its topics, then its guard hook. */
  readonly members: readonly Member[];
}

/** Each guarded playbook's rule mapped to the area its guard or precondition binds — the fact
 * {@link playbookArea} reads, keyed by the member so the rule's fields stay exactly its
 * frontmatter. */
const guardedAreas = new WeakMap<Member, AreaRow>();

/**
 * The area a guarded playbook's rule records on the lock, or `undefined` for every other
 * member. The one reader is the declaration erasure (`declarations.ts`).
 */
export function playbookArea(member: Member): AreaRow | undefined {
  return guardedAreas.get(member);
}

/**
 * The paths a guard or precondition attachment binds: a paths trigger's own globs, or
 * everything beneath a nested trigger's directory.
 *
 * # Throws
 * If the playbook has no trigger, since an area loaded at launch names no paths to guard.
 */
function guardedPaths(name: string, trigger: PlaybookTrigger | undefined, attachment: string): string[] {
  if (trigger !== undefined && "paths" in trigger) return [...trigger.paths];
  if (trigger !== undefined) return [`${trigger.nested}/**`];
  throw new Error(
    `playbook \`${name}\`: a ${attachment} attachment binds the edits on the area's paths, and a playbook ` +
      `with no trigger names none — give it a \`paths\` or \`nested\` trigger, or drop \`${attachment}\`.`,
  );
}

/**
 * The tool the area's one guard hook runs — the guard's and the precondition's, which must
 * agree, since both ride that hook.
 *
 * # Throws
 * If the guard and the precondition each name a tool and the two differ.
 */
function guardTool(name: string, guard: PlaybookGuard | undefined, precondition: PlaybookPrecondition | undefined): Member | undefined {
  const tools = [guard?.tool, precondition?.tool].filter((tool): tool is Member => tool !== undefined);
  if (tools.length === 2 && tools[0] !== tools[1]) {
    throw new Error(
      `playbook \`${name}\`: the guard and the precondition ride one hook, so they run one tool — ` +
        "name the same `tool` on both, or on one of them.",
    );
  }
  return tools[0];
}

/** The default router: a heading, then one line per topic naming its moment and its file. */
function defaultRouter(view: RouterView): Text {
  return linkedText(
    joined(
      [
        `# ${view.name}\n\nOpen the one topic the step at hand needs:\n`,
        ...view.topics.map((topic) => linked`- When ${topic.when}: read [${topic.name}](${topic.link}).`),
        "",
      ],
      "\n",
    ),
  );
}

/** `a`, `a or b`, `a, b or c` — with `last` as the final conjunction. */
function series(words: readonly string[], last: string): string {
  return words.length < 2 ? (words[0] ?? "") : `${words.slice(0, -1).join(", ")} ${last} ${words.at(-1)!}`;
}

/**
 * The default pointer, naming only the forms its topics take, so it is true of each: a
 * plain-prose topic is named only as a topic. A user-only skill is withheld from Claude,
 * so the rule asks the user to run it rather than sending Claude to a skill it cannot load.
 */
function defaultPointer(view: PointerView): Text {
  const prose = view.forms.includes("prose");
  const nouns = view.forms.map((form) => (form !== "prose" ? form : view.forms.length > 1 ? "other topic" : "topic"));
  // A nested skill's mention already renders its invocation, slash and all (`/apps/web:x`).
  const slash = view.skill.display.startsWith("/") ? "" : "/";
  if (view.invocation === "user") {
    const plural = series(
      nouns.map((noun) => `${noun}s`),
      "and",
    );
    const verb = view.forms.length === 1 && view.forms[0] === "procedure" ? "run" : "load";
    return linkedText(
      linked`This area's ${plural} ${verb} only when the user invokes them: when one is needed, ask the user to run \`${slash}${view.skill}\`.`,
    );
  }
  const one = series(nouns, "or");
  const routes = prose ? "one file per topic" : `one topic per ${one}`;
  return linkedText(linked`For a ${one} in this area, use the \`${view.skill}\` skill: it routes to ${routes}.`);
}

/**
 * The standards' composed nodes, in topic order, refused when one shares a kind and key
 * with the area's facts or another standard: the rule hosts them all in one key space, and
 * a key is what its author wrote, never rewritten under its standard.
 *
 * # Throws
 * Naming both holders of the first shared key.
 */
function hostedKeys(
  name: string,
  facts: Text | Blocks,
  standards: readonly (PlaybookTopic & { readonly prose: TopicBody })[],
): (Text | EmbeddedMemberValue)[] {
  const holders = new Map<string, string>();
  const claim = (values: readonly (Text | EmbeddedMemberValue)[], holder: string) => {
    for (const value of values) {
      if (isTextSpan(value)) continue;
      const slot = `${value.kind} \`${value.key}\``;
      const prior = holders.get(slot);
      if (prior !== undefined) {
        const both = prior === holder ? `${holder} twice` : `${prior} and ${holder}`;
        throw new Error(
          `playbook \`${name}\`: ${slot} is keyed by ${both} — the rule hosts the area's facts and every ` +
            "standard in one key space, so give one of them another key.",
        );
      }
      holders.set(slot, holder);
    }
  };
  if (facts.kind === "blocks") claim(facts.values, "the area's facts");
  return standards.flatMap((topic) => {
    const values = topic.prose.compose(topic.name).values;
    claim(values, `topic \`${topic.name}\``);
    return values;
  });
}

/** Whether a topic is a standard, which renders in the rule rather than as a topic file. */
function isStandard(topic: PlaybookTopic): topic is PlaybookTopic & { readonly prose: TopicBody } {
  return isTopicBody(topic.prose) && topic.prose.form === "standard";
}

/** The forms the skill's topics take, each once, in a fixed order. */
function formsOf(topics: readonly PlaybookTopic[]): Exclude<TopicForm, "standard">[] {
  const taken = new Set(topics.map((topic): TopicForm => (isTopicBody(topic.prose) ? topic.prose.form : "prose")));
  return (["procedure", "prose"] as const).filter((form) => taken.has(form));
}

/** The skill fields an invocation sets. */
function invocationFields(invocation: PlaybookInvocation): Record<string, boolean> {
  switch (invocation) {
    case "model-and-user":
      return {};
    case "user":
      return { "disable-model-invocation": true };
    case "model":
      return { "user-invocable": false };
  }
}

/** Where a playbook's members land: their identity prefix and declared locations. */
interface Placement {
  readonly prefix: string;
  readonly rule?: string;
  readonly skill?: string;
}

/**
 * The placement a trigger gives the playbook named `name`: a nested trigger prefixes both
 * members with its directory's segments and declares where each lands under it.
 *
 * # Throws
 * If the nested directory is no plain relative path, or names a `.claude` folder.
 */
function placementOf(name: string, trigger: PlaybookTrigger | undefined): Placement {
  if (trigger === undefined || !("nested" in trigger)) return { prefix: "" };
  const segments = trigger.nested.split("/");
  const plain = segments.every(
    (segment) => segment !== "" && segment !== "." && segment !== ".." && segment !== ".claude" && !/[\\:*?]/.test(segment),
  );
  if (!plain) {
    throw new Error(
      `playbook \`${name}\`: nested directory \`${trigger.nested}\` is no plain relative path — ` +
        "name the subdirectory from the harness root, `/`-joined, with no `.`, `..`, `.claude`, `:` or glob segment.",
    );
  }
  const dir = segments.join("/");
  return {
    prefix: `${segments.join(":")}:`,
    rule: `${dir}/${placedThroughLocus(rule.facts, name)}`,
    skill: `${dir}/${placedThroughLocus(skill.facts, name)}`,
  };
}

/** Where a top-level member named `name` lands under an `at` kind's first template. */
function placedThroughLocus(facts: KindFacts, name: string): string {
  if (facts.locus.kind !== "at") throw new Error(`kind \`${facts.name}\` has no \`at\` locus to place a playbook member in.`);
  return placementInUnit(facts, templatesOf(facts.locus)[0]!, name);
}

/**
 * The `ask` capabilities a fence derives, one `Edit(/<glob>)` rule per path.
 *
 * # Throws
 * If a path is blank, anchored (`/`, `//`, `~`), or climbs out of the harness root (`..`).
 */
function fenceNeeds(name: string, fence: readonly string[]): Capability[] {
  return fence.map((path) => {
    const relative = path.trim() !== "" && !/^[/~]/.test(path) && !path.split("/").includes("..");
    if (!relative) {
      throw new Error(
        `playbook \`${name}\`: fence path \`${path}\` is no glob relative to the harness root — ` +
          "write it the way a `paths` trigger names files, with no leading `/`, `~` or `..` segment.",
      );
    }
    return capability(`Edit(/${path})`, { list: "ask" });
  });
}

/**
 * The allow capabilities the task scripts derive, one exact `Bash(<command>)` rule each.
 *
 * # Throws
 * If a command is blank, carries a `*` (which would widen the rule past the invocation), or
 * chains commands with a shell separator (Claude Code matches each subcommand on its own,
 * so a compound rule matches nothing — "Compound commands").
 */
function taskNeeds(name: string, tasks: readonly string[]): Capability[] {
  return tasks.map((command) => {
    if (command.trim() === "" || command !== command.trim()) {
      throw new Error(`playbook \`${name}\`: task \`${command}\` is blank or padded — write the command as invoked.`);
    }
    if (command.includes("*")) {
      throw new Error(
        `playbook \`${name}\`: task \`${command}\` carries a \`*\` — a task's allow rule is the command ` +
          "exactly as invoked, never a wildcard.",
      );
    }
    if (/[;|&\n]/.test(command)) {
      throw new Error(
        `playbook \`${name}\`: task \`${command}\` chains commands — Claude Code matches each subcommand ` +
          "on its own, so allowlist one script per task.",
      );
    }
    return bash(command);
  });
}

/** The playbook's axes, one line each: its trigger, invocation and attachments. */
function playbookAxes(
  trigger: PlaybookTrigger | undefined,
  invocation: PlaybookInvocation,
  attached: PlaybookAttachments,
  area: string | undefined,
  hasSkill: boolean,
): string[] {
  const code = (values: readonly string[]) => values.map((value) => `\`${value}\``).join(", ");
  const loads =
    trigger === undefined
      ? "Its rule loads at launch."
      : "nested" in trigger
        ? `It is nested in \`${trigger.nested}\`: its rule${hasSkill ? " and skill load" : " loads"} once Claude works there.`
        : `Its rule loads on a read of ${code(trigger.paths)}${
            hasSkill ? `; its skill is listed ${trigger.listing === "on-touch" ? "only once the area is read" : "always"}` : ""
          }.`;
  const invoked = {
    "model-and-user": "Both the model and the user may invoke its skill.",
    user: "Only the user invokes its skill.",
    model: "Only the model invokes its skill.",
  }[invocation];
  return [
    loads,
    ...(hasSkill ? [invoked] : ["Every topic is a standard, so it emits no skill."]),
    ...(area === undefined ? [] : [`Its clauses hold the area through the \`${area}\` requirement.`]),
    ...((attached.fence ?? []).length === 0 ? [] : [`Edits to ${code(attached.fence ?? [])} ask for an owner.`]),
    ...((attached.tasks ?? []).length === 0 ? [] : [`Its task scripts are allowed: ${code(attached.tasks ?? [])}.`]),
    ...(attached.guard === undefined
      ? []
      : [
          attached.guard.mode === "refuse"
            ? "Its guard hook refuses an edit on the area, naming its rule."
            : "Its guard hook points an edit on the area to its rule.",
        ]),
    ...(attached.precondition === undefined
      ? []
      : ["Its precondition: the area's file tools refuse until its skill is in context."]),
  ];
}

/**
 * Declare a playbook: its rule, its routing skill and its topics, with its attachments.
 *
 * # Throws
 * If `description` is blank, if there is no topic, if two topics share a name, if a nested directory is no plain
 * relative path, if a fence path or task command is malformed, if a guard or precondition
 * attachment is declared on a playbook with no trigger or with a tool that is not a
 * `tool(...)` member, if the two name different tools, or if a precondition requires a
 * user-only skill the model could never load, or if a playbook whose every topic is a standard
 * — and so emits no skill — declares a precondition, task scripts or a skill `satisfies`.
 */
export function playbook(init: PlaybookInit): Playbook {
  const { name } = init;
  if (init.description.trim() === "") {
    throw new Error(
      `playbook \`${name}\`: \`description\` is how a session finds the skill before any file is read — write one.`,
    );
  }
  if (init.topics.length === 0) {
    throw new Error(`playbook \`${name}\`: a playbook routes to at least one topic — declare its procedures.`);
  }
  const seen = new Set<string>();
  for (const topic of init.topics) {
    if (seen.has(topic.name)) throw new Error(`playbook \`${name}\`: two topics are named \`${topic.name}\`.`);
    seen.add(topic.name);
  }

  const invocation = init.invocation ?? "model-and-user";
  const router = init.render?.router ?? defaultRouter;
  const pointer = init.render?.pointer ?? defaultPointer;
  const trigger = init.trigger;
  const byPaths = trigger !== undefined && "paths" in trigger ? trigger : undefined;
  const paths = byPaths === undefined ? undefined : [...byPaths.paths];
  const gated = paths !== undefined && byPaths?.listing === "on-touch";
  const placement = placementOf(name, trigger);
  const id = `${placement.prefix}${name}`;

  const attached = init.attachments ?? {};
  const fence = fenceNeeds(name, attached.fence ?? []);
  const tasks = taskNeeds(name, attached.tasks ?? []);
  const clauses = attached.clauses ?? [];
  // The area requirement exists only to carry the attached clauses over the area's members.
  const area = clauses.length === 0 ? undefined : `playbook:${id}`;
  const claims = (names: readonly string[] | undefined) => {
    const all = [...(names ?? []), ...(area === undefined ? [] : [area])];
    return all.length === 0 ? {} : { satisfies: all };
  };
  const needs = (list: Capability[]) => (list.length === 0 ? {} : { needs: list });
  const requires = (): { requires?: Record<string, Requirement> } =>
    area === undefined
      ? {}
      : {
          requires: {
            [area]: {
              prose: `What must always be true of the \`${id}\` playbook's area — its rule, its skill and its topics.`,
              clauses,
            },
          },
        };
  const fields = {
    name: id,
    description: init.description,
    ...claims(init.satisfies?.skill),
    ...needs(tasks),
    ...invocationFields(invocation),
    ...(gated ? { paths } : {}),
    ...(placement.skill === undefined ? {} : { location: placement.skill }),
  };
  const draft = skill(fields);
  const host = memberAddress(draft, isRootHosted);
  const standards = init.topics.filter(isStandard);
  const routed = init.topics.filter((topic) => !isStandard(topic));
  // Every topic a standard leaves the skill nothing to route to, so it is not emitted, and
  // what only a skill could carry refuses rather than vanish with it.
  const hasSkill = routed.length > 0;
  if (!hasSkill) {
    const skillOnly = [
      ...(init.attachments?.precondition === undefined ? [] : ["a `precondition`, which requires the skill in context"]),
      ...((init.attachments?.tasks ?? []).length === 0 ? [] : ["`tasks`, whose allow rules the skill carries"]),
      ...(init.satisfies?.skill === undefined ? [] : ["`satisfies.skill`, which the skill fills"]),
    ];
    if (skillOnly.length > 0) {
      throw new Error(
        `playbook \`${name}\`: every topic is a standard, so it emits no skill — and it declares ` +
          `${series(skillOnly, "and")}; add a procedure topic for the skill to route to, or drop them.`,
      );
    }
  }
  const body = router({
    name,
    topics: routed.map((topic) => ({
      name: topic.name,
      when: topic.when,
      link: { address: nestedAddress(host, supportingDoc.key, topic.name), display: topic.name, form: "path" },
    })),
  });
  // Typed facts type the playbook's own lines too: the author's words in them (topic names
  // and their moments) then face the same admission as every other block.
  const typed = init.facts.kind === "blocks";
  if (typed && init.render?.router !== undefined) {
    throw new Error(
      `playbook \`${name}\`: a custom \`render.router\` returns text whose links are path mentions, which a ` +
        "typed block cannot carry — drop it, or give the playbook plain `text` facts.",
    );
  }
  const routes = routed.map((topic) =>
    routeTo(topic.when, nestedAddress(host, supportingDoc.key, topic.name), `route-${topic.name}`),
  );
  const routing = skill({
    ...fields,
    prose: typed
      ? doc(sectionOf(name, ...routes))
      : body,
  });
  const topics = routed.map((topic) =>
    isTopicBody(topic.prose)
      ? supportingDoc({
          name: topic.name,
          host: routing,
          ...claims(undefined),
          pathClaims: [...topic.prose.pathClaims],
          prose: topic.prose.compose(topic.name),
        })
      : supportingDoc({ name: topic.name, host: routing, ...claims(undefined), prose: topic.prose }),
  );
  // A skill with no topic left has nothing to point to, so the rule closes on its standards.
  const pointing =
    !hasSkill ? undefined : pointer({ invocation, skill: mentionOf(routing), forms: formsOf(routed) });
  const bound = hostedKeys(name, init.facts, standards);
  const pathClaims = standards.flatMap((topic) => topic.prose.pathClaims);
  const standing = rule({
    name: id,
    ...claims(init.satisfies?.rule),
    ...requires(),
    ...needs(fence),
    ...(pathClaims.length === 0 ? {} : { pathClaims }),
    ...(paths === undefined ? {} : { paths }),
    ...(placement.rule === undefined ? {} : { location: placement.rule }),
    prose:
      init.facts.kind === "blocks"
        ? blocks(...init.facts.values, ...bound, ...(pointing === undefined ? [] : [direct("pointer", pointing)]))
        : blocks(init.facts, ...bound, ...(pointing === undefined ? [] : [pointing])),
  });
  const { guard: guarding, precondition } = attached;
  const surfaces: [Member, string][] = [
    [standing, `the rule — the area's standing facts${standards.length === 0 ? "" : " and its standards"}`],
    ...(hasSkill ? [[routing, "the skill — the router to its procedures"] as [Member, string]] : []),
    ...topics.map((topic, i): [Member, string] => [topic, `the procedure for when ${routed[i]!.when}`]),
  ];
  const origin = {
    id: `playbook-${id.replaceAll(":", "-")}`,
    title: `the \`${id}\` playbook`,
    axes: playbookAxes(trigger, invocation, attached, area, hasSkill),
  };
  const skilled = hasSkill ? { skill: routing } : {};
  const emitted = hasSkill ? [standing, routing, ...topics] : [standing, ...topics];
  if (guarding === undefined && precondition === undefined) {
    recordPattern(origin, surfaces);
    return { rule: standing, ...skilled, topics, members: emitted };
  }
  if (precondition !== undefined && invocation === "user") {
    throw new Error(
      `playbook \`${name}\`: a precondition requires the skill before the model acts, and a user-only ` +
        "skill is withheld from the model — let the model invoke it, or drop `precondition`.",
    );
  }
  const tool = guardTool(name, guarding, precondition);
  guardedAreas.set(standing, {
    rule: memberAddress(standing, isRootHosted),
    paths: guardedPaths(name, trigger, guarding === undefined ? "precondition" : "guard"),
    ...(guarding === undefined ? {} : { mode: guarding.mode }),
    ...(precondition === undefined ? {} : { precondition: memberAddress(routing, isRootHosted) }),
  });
  const guard = gateHook({ event: "PreToolUse", matcher: GUARD_MATCHER, ...(tool === undefined ? {} : { tool }) });
  recordPattern(origin, [...surfaces, [guard, "the guard hook over the area's paths"]]);
  return { rule: standing, ...skilled, topics, guard, members: [...emitted, guard] };
}
