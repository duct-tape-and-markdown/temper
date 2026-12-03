/**
 * The patterns subpath — the mechanics shapes as typed constructors, and `defaultPatterns()`
 * composing them into a harness that emits the gates, the typecheck and the reference.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import { harness, input, requirement, span, text, tool } from "../src/index.js";
import { emit } from "../src/emit.js";
import { rule } from "../src/claude-code.js";
import { DELIVER_TOOL_KEY, GATE_TOOL_KEY } from "../src/builtins.js";
import { defaultPatterns, gateHooks, playbook, reference, typecheck } from "../src/patterns.js";

const project = input(import.meta.url, "./tsconfig.json");

/** The gate hooks a result registers, as `event:matcher` (matcher absent, the bare event). */
function gates(result: ReturnType<typeof emit>): string[] {
  return result.registrations
    .filter((registration) => registration.kind === "hook")
    .map((registration) => {
      const matcher = registration.fields.find(([key]) => key === "matcher")?.[1];
      return matcher === undefined ? registration.key : `${registration.key}:${String(matcher)}`;
    })
    .sort();
}

function referenceDescription(result: ReturnType<typeof emit>): unknown {
  const member = result.members.find((m) => m.kind === "skill" && m.name === "temper");
  assert.ok(member, "the reference projects as the `temper` skill");
  return member.fields.find(([key]) => key === "description")?.[1];
}

test("defaultPatterns() composes into a harness that emits the gates, the typecheck and the reference", () => {
  const result = emit(harness(defaultPatterns({ typecheck: { project } })));

  assert.deepEqual(gates(result), [
    "InstructionsLoaded",
    "PostCompact",
    "PostToolUse:Bash",
    "PostToolUse:Bash|Grep",
    "PreToolUse:Write|Edit|MultiEdit",
    "SessionStart",
  ]);

  const row = result.declarations.typecheck;
  assert.ok(row, "the default patterns declare the program's typecheck");
  assert.equal(row.tool, "root/tool/tsc");
  assert.match(row.project, /tsconfig\.json$/);

  const skill = result.members.find((m) => m.kind === "skill" && m.name === "temper");
  assert.ok(skill, "the reference projects as the `temper` skill");
  assert.ok(skill.body.startsWith("# Operating the temper gate\n"), skill.body);
  assert.match(referenceDescription(result) as string, /^Invoke this skill first, before you /);
});

test("defaultPatterns() carries no taste: no memory, no rule but the reference's routing, no telemetry", () => {
  const base = defaultPatterns({ typecheck: { project } });
  assert.deepEqual(base.members.map((member) => member.kind).sort(), [
    "hook",
    "hook",
    "hook",
    "hook",
    "hook",
    "hook",
    "rule",
    "skill",
    "tool",
  ]);
  assert.deepEqual(
    base.members.filter((member) => member.kind === "rule").map((member) => member.name),
    ["temper"],
  );
  const result = emit(harness(base));
  assert.ok(!result.members.some((m) => m.kind === "memory"));
  assert.ok(!result.registrations.some((r) => r.fields.some(([, value]) => JSON.stringify(value).includes("tap"))));
});

/** The registrations a result's delivery hooks carry: `event:matcher` → the row's tool address. */
function deliveries(result: ReturnType<typeof emit>): Map<string, unknown> {
  const rows = new Map<string, unknown>();
  for (const registration of result.registrations) {
    const tool = registration.fields.find(([key]) => key === DELIVER_TOOL_KEY);
    if (tool === undefined) continue;
    const matcher = registration.fields.find(([key]) => key === "matcher")?.[1];
    rows.set(matcher === undefined ? registration.key : `${registration.key}:${String(matcher)}`, tool[1]);
  }
  return rows;
}

test("default patterns register the delivery on post tool use over bash and grep on instructions loaded and on post compact", () => {
  const result = emit(harness(defaultPatterns({ typecheck: { project } })));
  const rows = deliveries(result);
  assert.deepEqual([...rows.keys()].sort(), ["InstructionsLoaded", "PostCompact", "PostToolUse:Bash|Grep"]);
  // No tool declared: the engine's default, the temper package's bin.
  assert.ok([...rows.values()].every((tool) => tool === null));
  // The guard's shell edge stays its own gate row, never a delivery.
  const guard = result.registrations.find(
    (r) => r.key === "PostToolUse" && r.fields.some(([key, value]) => key === "matcher" && value === "Bash"),
  );
  assert.ok(guard?.fields.some(([key]) => key === GATE_TOOL_KEY));
  assert.ok(!guard?.fields.some(([key]) => key === DELIVER_TOOL_KEY));

  const gate = tool({ package: "@dtmd/temper", bin: "temper", name: "gate" });
  const declared = deliveries(emit(harness(defaultPatterns({ typecheck: { project }, gates: { tool: gate } }))));
  assert.equal(declared.size, 3);
  assert.ok([...declared.values()].every((address) => address === "root/tool/gate"));
});

test("default patterns with delivery false register no delivery hook", () => {
  const result = emit(harness(defaultPatterns({ typecheck: { project }, delivery: false })));
  assert.ok(result.registrations.length > 0, "the gates still register");
  assert.equal(deliveries(result).size, 0);
  assert.deepEqual(gates(result), ["PostToolUse:Bash", "PreToolUse:Write|Edit|MultiEdit", "SessionStart"]);
});

test("a consumer composes its own members beside the default patterns'", () => {
  const base = defaultPatterns({ typecheck: { project } });
  const result = emit(
    harness({
      ...base,
      members: [...base.members, rule({ name: "conventions", satisfies: ["conventions"] })],
      require: { conventions: requirement({ prose: "The code conventions." }) },
    }),
  );
  assert.ok(result.members.some((m) => m.kind === "rule" && m.name === "conventions"));
});

test("defaultPatterns() options override each shape's defaults", () => {
  const compiler = tool({ package: "typescript", bin: "tsc", name: "compiler" });
  const temper = tool({ package: "@dtmd/temper", bin: "temper", name: "gate" });
  const base = defaultPatterns({
    typecheck: { project, tool: compiler },
    gates: { tool: temper },
    reference: { description: "Use when changing this repo's harness." },
  });
  assert.deepEqual(
    base.members.filter((member) => member.kind === "tool").map((member) => member.name),
    ["compiler", "gate"],
  );
  const result = emit(harness(base));
  assert.equal(result.declarations.typecheck?.tool, "root/tool/compiler");
  assert.ok(result.declarations.runs.some((row) => row.tool === "root/tool/gate"));
  assert.equal(referenceDescription(result), "Use when changing this repo's harness.");
});

test("defaultPatterns() composes the playbooks it is given after its own shapes", () => {
  const area = playbook({
    name: "releasing",
    description: "Cut a release: bump the versions, tag, push. Use when asked to release.",
    facts: text`A release is a tag push.`,
    topics: [{ name: "cutting", when: "cutting a release", prose: span("# Cutting\n") }],
    invocation: "user",
  });
  const base = defaultPatterns({ typecheck: { project }, playbooks: [area] });
  assert.deepEqual(base.members.slice(-3), [...area.members]);
  const result = emit(harness(base));
  assert.ok(result.members.some((m) => m.kind === "rule" && m.name === "releasing"));
  assert.ok(result.members.some((m) => m.kind === "skill" && m.name === "releasing"));
  assert.ok(result.members.some((m) => m.kind === "supporting-doc" && m.name === "cutting"));
});

test("the default patterns carry the reference's routing rule beside its skill", () => {
  const base = defaultPatterns({ typecheck: { project } });
  const routing = base.members.find((m) => m.kind === "rule" && m.name === "temper");
  assert.ok(routing, "the reference's rule is among the composed members");
  assert.ok(base.members.some((m) => m.kind === "skill" && m.name === "temper"));
  const result = emit(harness(base));
  const paths = result.members.find((m) => m.kind === "rule" && m.name === "temper")?.fields.find(([key]) => key === "paths")?.[1];
  assert.ok(Array.isArray(paths) && paths.includes(".temper/**") && paths.includes("**/.claude/skills/*/SKILL.md"), String(paths));
});

test("a tool the typecheck and the gates share is composed once", () => {
  const shared = tool({ package: "@dtmd/temper", bin: "temper" });
  const base = defaultPatterns({ typecheck: { project, tool: shared }, gates: { tool: shared } });
  assert.equal(base.members.filter((member) => member.kind === "tool").length, 1);
});

test("each shape hydrates standalone", () => {
  assert.equal(gateHooks().length, 3);
  const checked = typecheck({ project });
  assert.equal(checked.tool.kind, "tool");
  assert.equal(checked.project, project);
  assert.throws(() => reference({ description: "  " }), /description/);
  assert.throws(() => typecheck({ project, tool: rule({ name: "x" }) }), /tool\(\.\.\.\)/);
  assert.throws(() => gateHooks({ tool: rule({ name: "x" }) }), /tool\(\.\.\.\)/);
});

/** The lifecycle event a hook member registers under — its name's segment before the matcher. */
function eventOf(member: { readonly name: string }): string | undefined {
  return member.name.split(":")[0];
}

test("gateHooks passes each event's satisfies to that event's hook alone", () => {
  const hooks = gateHooks({ satisfies: { SessionStart: ["report"] } });
  const byEvent = new Map(hooks.map((member) => [eventOf(member), member.satisfies]));
  assert.deepEqual(byEvent.get("SessionStart"), ["report"]);
  assert.deepEqual(byEvent.get("PreToolUse"), []);
  assert.deepEqual(byEvent.get("PostToolUse"), []);
  const composed = defaultPatterns({ typecheck: { project }, gates: { satisfies: { PreToolUse: ["guard"] } } });
  const claimed = composed.members.filter((member) => member.satisfies.includes("guard"));
  assert.equal(claimed.length, 1);
  assert.equal(claimed[0] === undefined ? undefined : eventOf(claimed[0]), "PreToolUse");
});
