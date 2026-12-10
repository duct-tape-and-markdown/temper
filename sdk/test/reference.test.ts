/**
 * The harness reference — temper's operate skill, product text a harness declares as a
 * playbook: the same `temper` skill in every harness, and a routing rule over the
 * harness's sources and projections.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import { dial, harness, requirement, span, text } from "../src/index.js";
import { emit } from "../src/emit.js";
import { gateHook, rule, settings, settingsLocal, skill, tool } from "../src/claude-code.js";
import { COMMAND_SLOT, COMMAND_TOOL_KEY } from "../src/builtins.js";
import { gateHooks, playbook, reference } from "../src/patterns.js";

function declared(...extra: Parameters<typeof harness>[0]["members"]) {
  return harness({
    members: [rule({ name: "rust", paths: ["src/**/*.rs"], prose: text`# Rust` }), ...extra],
    require: {
      "release-procedure": requirement({ prose: "How a release is cut." }),
      conventions: requirement({ prose: "The code conventions.", required: false }),
    },
  });
}

function referenceOf(result: ReturnType<typeof emit>) {
  const member = result.members.find((m) => m.kind === "skill" && m.name === "temper");
  assert.ok(member, "the declared reference projects as the `temper` skill");
  return member;
}

function descriptionOf(member: ReturnType<typeof referenceOf>): unknown {
  return member.fields.find(([key]) => key === "description")?.[1];
}

test("the emitted SKILL.md carries the method, its anti-patterns and its guards, the finding stance spelled once", () => {
  const body = referenceOf(emit(declared(...reference().members))).body;
  assert.ok(body.startsWith("# Operating the temper gate\n"), body);
  for (const step of [
    /\*\*Find what is contracted near the change\.\*\* Run `temper explain`/,
    /\*\*Satisfy, extend, amend — and only then add\.\*\*/,
    /write its\s+prose first/,
    /\*\*Declare intent before structure\.\*\*/,
    /\*\*Read a finding as feedback on the contract\.\*\*/,
    /A softened clause is a contract\s+change, and the diff says so out loud/,
  ]) {
    assert.match(body, step);
  }
  for (const antiPattern of ["Editing a projection.", "A silent second owner.", "An edge read as a foreign key.", "One fact spelled twice."]) {
    assert.ok(body.includes(`- **${antiPattern}**`), `anti-pattern ${antiPattern} is named`);
  }
  assert.match(body, /guidance is advisory/);
  assert.match(body, /new members are expected/);
  assert.equal(body.match(/true positive by\s+construction/g)?.length, 1);
});

test("the emitted SKILL.md teaches the kernel nouns and how to ask explain", () => {
  const body = referenceOf(emit(declared(...reference().members))).body;
  for (const noun of ["member", "kind", "contract", "clauses", "requirement", "edge", "pattern", "program", "projections", "lock"]) {
    assert.ok(body.includes(`**${noun}**`), `the noun ${noun} is taught`);
  }
  for (const query of ["`temper explain kind:<kind>`", "`temper explain requirement:<name>`", "`temper explain pattern:<id>`", "`temper explain <member>`"]) {
    assert.ok(body.includes(query), `the query ${query} is taught`);
  }
});

test("the reference skill is the same product text in every harness, no topic beside it", () => {
  const bare = emit(harness({ members: reference().members }));
  const deploy = playbook({
    name: "deploy",
    description: "Use when deploying.",
    facts: span("# deploy"),
    topics: [{ name: "staging", when: "deploying to staging", prose: text`# Staging` }],
  });
  const rich = emit(declared(...reference({ satisfies: ["conventions"] }).members, ...gateHooks(), ...deploy.members));
  assert.equal(referenceOf(rich).body, referenceOf(bare).body);
  assert.equal(descriptionOf(referenceOf(rich)), descriptionOf(referenceOf(bare)));
  assert.match(descriptionOf(referenceOf(bare)) as string, /^Invoke this skill first, before you /);
  assert.doesNotMatch(descriptionOf(referenceOf(rich)) as string, /contracted requirements|conventions/);
  assert.deepEqual(
    rich.members.filter((m) => m.host === "skill:temper").map((m) => m.name),
    [],
    "the reference carries no generated topic",
  );
});

test("a bare reference's default description says to invoke the skill first", () => {
  const description = descriptionOf(referenceOf(emit(declared(...reference().members)))) as string;
  assert.match(description, /^Invoke this skill first, before you /);
  assert.doesNotMatch(description, /\bUse when\b/);
  for (const step of [
    "`temper emit`",
    "`temper check`",
    "`temper explain`",
    "read a temper finding",
    "fix a member or challenge its contract",
    "restructure the harness",
  ]) {
    assert.ok(description.includes(step), `the description names the step ${step}`);
  }
});

/** The explain allow the reference derives, its command left for the engine to render. */
const EXPLAIN_ALLOW = `Bash(${COMMAND_SLOT} explain *)`;

function commandToolOf(member: { readonly fields: readonly (readonly [string, unknown])[] } | undefined): unknown {
  return member?.fields.find(([key]) => key === COMMAND_TOOL_KEY)?.[1];
}

test("the reference's needs derive the temper explain allow rule", () => {
  assert.deepEqual(emit(declared(...reference().members)).permissions.allow, [EXPLAIN_ALLOW]);
  assert.deepEqual(emit(declared()).permissions.allow, []);
});

test("the derived allow rule projects into the settings member beside its authored rules", () => {
  const fieldsOf = (result: ReturnType<typeof emit>) =>
    Object.fromEntries(result.members.find((m) => m.kind === "settings")?.fields ?? []);
  const authored = settings({
    name: "settings",
    permissions: { allow: ["Bash(cargo test:*)", "Bash(temper explain *)"], deny: ["Read(.env)"] },
  });
  assert.deepEqual(fieldsOf(emit(declared(...reference().members, authored))).permissions, {
    allow: ["Bash(cargo test:*)", "Bash(temper explain *)", EXPLAIN_ALLOW],
    deny: ["Read(.env)"],
  });
  assert.deepEqual(fieldsOf(emit(declared(...reference().members, settings({ name: "settings" })))).permissions, {
    allow: [EXPLAIN_ALLOW],
  });
  assert.equal(fieldsOf(emit(declared(settings({ name: "settings" })))).permissions, undefined);
});

test("declared reference may declare satisfies and so own its requirement", () => {
  const result = emit(
    harness({
      members: [...reference({ satisfies: ["gate-operation"] }).members],
      require: { "gate-operation": requirement({ prose: "How to operate the gate." }) },
    }),
  );
  assert.deepEqual(
    result.declarations.satisfies.map((row) => [row.member, row.requirement]),
    [["skill:temper", "gate-operation"]],
  );
});

test("a hydrated reference description is the description as given", () => {
  const result = emit(declared(...reference({ description: "Use when touching the harness." }).members));
  assert.equal(descriptionOf(referenceOf(result)), "Use when touching the harness.");
  assert.throws(() => reference({ description: "  " }), /description/);
});

test("a harness without the reference projects no temper skill", () => {
  const result = emit(declared(skill({ name: "other", description: "Use when testing.", prose: text`# Other` })));
  assert.equal(
    result.members.find((m) => m.name === "temper"),
    undefined,
  );
});

test("the declared reference ships as a playbook whose rule loads on the harness's sources and projections and routes to the temper skill", () => {
  const map = reference();
  assert.deepEqual(map.members, [map.rule, map.skill]);
  const result = emit(declared(...map.members, ...gateHooks()));
  const routing = result.members.find((m) => m.kind === "rule" && m.name === "temper");
  assert.ok(routing, "the reference projects its routing rule as `.claude/rules/temper.md`");
  const paths = routing.fields.find(([key]) => key === "paths")?.[1];
  // The program's sources, then every committed kind's locus.
  assert.deepEqual(paths, [
    "**/.claude/rules/**/*.md",
    "**/.claude/skills/*/SKILL.md",
    ".claude/settings.json",
    ".temper/**",
  ]);
  assert.match(routing.body, /`temper` skill/);
  assert.ok(routing.body.includes(`\`${COMMAND_SLOT} explain\` answers what is contracted here`), routing.body);
  assert.ok(
    result.declarations.mentions.some((row) => row.member === "rule:temper" && row.target === "skill:temper"),
    "the rule's mention is a typed edge to the skill",
  );
});

test("the routing rule's paths name only committed kinds", () => {
  const program = harness({ members: [...reference().members, settingsLocal({ name: "settings.local" }), dial({ name: "dial" })] });
  const routing = emit(program).members.find((m) => m.kind === "rule" && m.name === "temper");
  const paths = routing?.fields.find(([key]) => key === "paths")?.[1] as string[];
  assert.ok(!paths.some((path) => path.includes("settings.local")), String(paths));
});

test("the routing rule names the command the gate hooks run", () => {
  const temper = tool({ system: "temper" });
  const result = emit(declared(...reference().members, temper, gateHook({ event: "SessionStart", tool: temper })));
  const routing = result.members.find((m) => m.kind === "rule" && m.name === "temper");
  assert.equal(commandToolOf(routing), "root/tool/temper", "the rule carries the gate hooks' tool for the engine to render");
  assert.ok(routing?.body.includes(`Run temper here as \`${COMMAND_SLOT}\``), routing?.body);
  // No gate hook reads as a gate hook's own default, the temper package's bin.
  const bare = emit(declared(...reference().members)).members.find((m) => m.kind === "rule" && m.name === "temper");
  assert.equal(commandToolOf(bare), null);
});

test("the explain allow names the gate hooks command", () => {
  const temper = tool({ system: "temper" });
  const result = emit(declared(...reference().members, temper, gateHook({ event: "SessionStart", tool: temper }), settings({ name: "settings" })));
  const projected = result.members.find((m) => m.kind === "settings");
  assert.equal(commandToolOf(projected), "root/tool/temper");
  assert.deepEqual(Object.fromEntries(projected?.fields ?? []).permissions, { allow: [EXPLAIN_ALLOW] });
});

test("emit refuses when the gate hooks run different tool members", () => {
  const temper = tool({ system: "temper" });
  const program = declared(
    ...reference().members,
    temper,
    gateHook({ event: "SessionStart", tool: temper }),
    gateHook({ event: "PreToolUse", matcher: "Write|Edit|MultiEdit" }),
  );
  assert.throws(() => emit(program), /gate hooks run different tools \(tool `temper`, the temper package's bin\)/);
  // Agreeing gate hooks emit.
  emit(declared(...reference().members, temper, gateHook({ event: "SessionStart", tool: temper }), gateHook({ event: "PreToolUse", matcher: "Write|Edit|MultiEdit", tool: temper })));
});

test("the temper skill says to run temper as the routing rule names it", () => {
  const body = referenceOf(emit(declared(...reference().members))).body;
  assert.match(body, /Run temper the way this harness's `temper` rule names it/);
  assert.ok(!body.includes(COMMAND_SLOT), "the skill is product text, the same in every harness");
});

test("a harness without a settings member gets no explain allow", () => {
  const result = emit(declared(...reference().members));
  assert.equal(result.members.find((m) => m.kind === "settings"), undefined);
  assert.ok(
    !result.members.some((m) => JSON.stringify(m.fields).includes("explain *")),
    "no projected member carries the explain allow",
  );
});
