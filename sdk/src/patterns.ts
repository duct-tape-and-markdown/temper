/**
 * The `@dtmd/temper/patterns` subpath — temper's default harness as shapes the consumer
 * hydrates. Each export is a typed constructor: temper supplies the structure, wiring,
 * edges and rendering; the consumer supplies the content. A required parameter is where
 * the consumer's own content lives and has no default; an optional one is mechanics,
 * with a default.
 *
 * These are the **mechanics** shapes — what using temper well takes in any harness:
 *
 * - {@link gateHooks} — the three gate hooks: the session-start report and the guard's
 *   two edges.
 * - {@link deliveryHooks} — the delivery of path rules a shell touch reached.
 * - {@link typecheck} — the compiler `emit` runs over the program before running it.
 * - {@link reference} — the harness reference, a playbook whose skill is temper's product
 *   text, its description hydratable, and whose rule paths derive from what is declared.
 *
 * And the central pattern, {@link playbook}: one area of guidance as a path rule, a routing
 * skill and its topic files.
 *
 * The SDK counsel rule is not a shape here: `emit` synthesizes it over every program,
 * patterns or not, so there is nothing to compose. {@link defaultPatterns} composes every shape
 * with its defaults, and the playbooks it is given, into the parts `harness()` takes. It carries no taste — no memory
 * content, no conventions — and declares no telemetry: a tap is opt-in, the consumer's
 * own `require` entry with a `telemetry` verifier.
 */

import type { Typecheck } from "./assembly.js";
import { DELIVERY_MATCHER, GUARD_MATCHER, deliveryHook, gateHook, tool as toolMember } from "./builtins.js";
import type { Input, Member } from "./kind.js";
import { isTool } from "./kind.js";
import { recordPattern } from "./pattern-origin.js";
import type { Playbook } from "./playbook.js";
import { reference } from "./reference.js";
import type { ReferenceInit } from "./reference.js";

export type { ReferenceInit } from "./reference.js";
export { reference } from "./reference.js";
export type {
  NestedTrigger,
  PathsTrigger,
  Playbook,
  PlaybookAttachments,
  PlaybookGuard,
  PlaybookInit,
  PlaybookInvocation,
  PlaybookPrecondition,
  PlaybookRenderer,
  PlaybookSatisfies,
  PlaybookTopic,
  PlaybookTrigger,
  PointerView,
  RouterView,
  TopicBody,
  TopicForm,
} from "./playbook.js";
export { playbook, procedure, standard } from "./playbook.js";
export type {
  Child,
  FactInit,
  FactNode,
  Holder,
  Intent,
  InvariantFields,
  InvariantInit,
  InvariantNode,
  ProcedureFields,
  ProcedureInit,
  Section,
  Step,
  Unverified,
  Words,
} from "./vocabulary.js";
export {
  admission,
  direct,
  directive,
  doc,
  fact,
  factOf,
  intentTrace,
  reviewRemainder,
  invariant,
  invariantOf,
  orient,
  orientation,
  procedureAddress,
  procedureNode,
  procedureOf,
  route,
  routeTo,
  section,
  sectionOf,
  summary,
  summaryOf,
  vocabulary,
  vocabularyContracts,
} from "./vocabulary.js";

/**
 * The tool-name matcher the guard's `PostToolUse` edge binds: a Bash write carries no file
 * path, so the guard judges the tree the call left.
 */
const SHELL_MATCHER = "Bash";

/** What {@link gateHooks} takes — mechanics alone, every field defaulted. */
export interface GateHooksInit {
  /**
   * The {@link tool} member every gate hook runs as temper. Absent, the temper package's
   * bin from the program's `node_modules/.bin` — the gate hook's own default.
   */
  readonly tool?: Member;
  /**
   * The requirements the gate hooks fill, keyed by the event each hook binds — each entry
   * the `satisfies` edge of that hook alone, never a flat list binding all three, since a
   * requirement may bind the one member that fills it. Absent, none.
   */
  readonly satisfies?: GateHooksSatisfies;
}

/** The requirements each gate hook fills, keyed by the event it binds. */
export interface GateHooksSatisfies {
  /** The session-start report's claims. */
  readonly SessionStart?: readonly string[];
  /** The guard's file-writing edge's claims. */
  readonly PreToolUse?: readonly string[];
  /** The guard's shell edge's claims. */
  readonly PostToolUse?: readonly string[];
}

/**
 * The three gate hooks: the advisory report at `SessionStart`, the write-boundary guard
 * at `PreToolUse` over the file-writing tools, and the guard's shell edge at
 * `PostToolUse` over `Bash`. Each is a `gateHook(...)` member, so the engine renders its
 * command; the harness's `mode` decides how firmly the guard binds.
 *
 * # Throws
 * If `tool` is not a `tool(...)` member (`gateHook`).
 */
export function gateHooks(init: GateHooksInit = {}): readonly Member[] {
  const tool = init.tool === undefined ? {} : { tool: init.tool };
  const claims = (event: keyof GateHooksSatisfies) => {
    const names = init.satisfies?.[event];
    return names === undefined ? {} : { satisfies: names };
  };
  const hooks = [
    gateHook({ event: "SessionStart", ...tool, ...claims("SessionStart") }),
    gateHook({ event: "PreToolUse", matcher: GUARD_MATCHER, ...tool, ...claims("PreToolUse") }),
    gateHook({ event: "PostToolUse", matcher: SHELL_MATCHER, ...tool, ...claims("PostToolUse") }),
  ] as const;
  recordPattern({ id: "gate-hooks", title: "the gate hooks", axes: [] }, [
    [hooks[0], "the advisory report at session start"],
    [hooks[1], "the guard over every file write"],
    [hooks[2], "the guard's shell edge, judging the tree a `Bash` call left"],
  ]);
  return hooks;
}

/** What {@link deliveryHooks} takes — mechanics alone. */
export interface DeliveryHooksInit {
  /** The {@link tool} member each delivery hook runs as temper; absent, the temper package's bin. */
  readonly tool?: Member;
}

/**
 * The delivery's three hooks: `temper deliver` after a `Bash` or `Grep` call
 * (`PostToolUse`), on the runtime's own instruction load (`InstructionsLoaded`), and after
 * a compaction (`PostCompact`). Each is a `deliveryHook(...)` member, so the engine renders
 * its command.
 *
 * # Throws
 * If `tool` is not a `tool(...)` member (`deliveryHook`).
 */
export function deliveryHooks(init: DeliveryHooksInit = {}): readonly Member[] {
  const tool = init.tool === undefined ? {} : { tool: init.tool };
  const hooks = [
    deliveryHook({ event: "PostToolUse", matcher: DELIVERY_MATCHER, ...tool }),
    deliveryHook({ event: "InstructionsLoaded", ...tool }),
    deliveryHook({ event: "PostCompact", ...tool }),
  ] as const;
  recordPattern({ id: "delivery", title: "the delivery", axes: [] }, [
    [hooks[0], "the path rules a `Bash` or `Grep` call touched and the context does not hold"],
    [hooks[1], "the rules the runtime loaded, held"],
    [hooks[2], "the held rules, cleared at compaction"],
  ]);
  return hooks;
}

/** What {@link typecheck} takes — the project file is the consumer's; the compiler is mechanics. */
export interface TypecheckInit {
  /** The project file the compiler checks — `input(import.meta.url, "./tsconfig.json")`. */
  readonly project: Input;
  /**
   * The {@link tool} member that runs the compiler. Absent, the program's own TypeScript
   * compiler: `tool({ package: "typescript", bin: "tsc" })`.
   */
  readonly tool?: Member;
}

/**
 * The program's typecheck — the compiler `emit` runs before the program, refusing on a
 * type error. Its `tool` is a member the harness composes in `members`, as {@link defaultPatterns}
 * does.
 *
 * # Throws
 * If `tool` is not a `tool(...)` member.
 */
export function typecheck(init: TypecheckInit): Typecheck {
  if (init.tool !== undefined && !isTool(init.tool)) {
    throw new Error(
      "typecheck: `tool` names the compiler the typecheck runs — pass a `tool(...)` member, " +
        "or omit it for the program's own `tsc`.",
    );
  }
  return {
    tool: init.tool ?? toolMember({ package: "typescript", bin: "tsc" }),
    project: init.project,
  };
}

/** What {@link defaultPatterns} takes — one option per shape, each the shape's own init. */
export interface DefaultPatternsOptions {
  /** The {@link typecheck} — required, since its project file is the consumer's path. */
  readonly typecheck: TypecheckInit;
  /** The {@link gateHooks}' mechanics; absent, their defaults. */
  readonly gates?: GateHooksInit;
  /** `false` composes no {@link deliveryHooks}; absent, they run the gates' tool. */
  readonly delivery?: false;
  /** The {@link reference}'s description and what it fills; absent, its defaults. */
  readonly reference?: ReferenceInit;
  /** The {@link playbook}s the harness declares — the consumer's own areas; absent, none. */
  readonly playbooks?: readonly Playbook[];
}

/**
 * The composed default patterns — the parts `harness()` takes:
 * `harness(defaultPatterns(options))` is a whole program, and a consumer adds its own members by spreading
 * (`harness({ ...base, members: [...base.members, ...mine] })`).
 */
export interface DefaultPatterns {
  /** Every tool the shapes run, then the gate hooks, the delivery hooks, the reference, and each playbook's members. */
  readonly members: readonly Member[];
  /** The program's typecheck, its tool among {@link members}. */
  readonly typecheck: Typecheck;
}

/**
 * Compose every mechanics shape with its defaults: the typecheck and its compiler, the
 * three gate hooks and any tool they run, the delivery hooks unless `delivery: false`, the harness reference, then every playbook given.
 * A tool two shapes share is composed once.
 */
export function defaultPatterns(options: DefaultPatternsOptions): DefaultPatterns {
  const checked = typecheck(options.typecheck);
  const tools = [...new Set([checked.tool, ...(options.gates?.tool === undefined ? [] : [options.gates.tool])])];
  return {
    members: [
      ...tools,
      ...gateHooks(options.gates),
      ...(options.delivery === false ? [] : deliveryHooks(options.gates?.tool === undefined ? {} : { tool: options.gates.tool })),
      ...reference(options.reference).members,
      ...(options.playbooks ?? []).flatMap((playbook) => playbook.members),
    ],
    typecheck: checked,
  };
}
