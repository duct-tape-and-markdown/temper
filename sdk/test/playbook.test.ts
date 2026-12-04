/**
 * The playbook — one area as a path rule, a routing skill and its topic files: each axis
 * the shape offers, what it derives, its replaceable wording, and the axes it refuses.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import { clause, harness, maxLen, span, text, tool } from "../src/index.js";
import { emit } from "../src/emit.js";
import { gateHooks, playbook } from "../src/patterns.js";
import type { PlaybookInit, PointerView } from "../src/patterns.js";
import type { Text } from "../src/index.js";

const base: PlaybookInit = {
  name: "rust-code",
  description: "Procedures for changing the Rust code. Use when adding a module or writing a test.",
  facts: text`# Rust code\n\nRun cargo fmt before committing.`,
  topics: [
    { name: "adding-a-module", when: "adding a module", prose: span("# Adding a module\n") },
    { name: "writing-a-test", when: "writing a test", prose: span("# Writing a test\n") },
  ],
};

type Result = ReturnType<typeof emit>;

function projected(result: Result, kind: string, name: string): Result["members"][number] {
  const member = result.members.find((m) => m.kind === kind && m.name === name);
  assert.ok(member, `the playbook projects ${kind} \`${name}\``);
  return member;
}

function field(member: Result["members"][number], key: string): unknown {
  return member.fields.find(([k]) => k === key)?.[1];
}

function emitted(init: PlaybookInit): Result {
  return emit(harness({ members: [...playbook(init).members] }));
}

test("a path-triggered playbook scopes its rule to the area and keeps its skill listed", () => {
  const result = emitted({ ...base, trigger: { paths: ["src/**/*.rs"] } });
  assert.deepEqual(field(projected(result, "rule", "rust-code"), "paths"), ["src/**/*.rs"]);
  const skill = projected(result, "skill", "rust-code");
  assert.equal(field(skill, "paths"), undefined);
  assert.equal(field(skill, "description"), base.description);
});

test("an on-touch listing gates the skill's listing on the trigger's paths", () => {
  const result = emitted({ ...base, trigger: { paths: ["src/**/*.rs"], listing: "on-touch" } });
  assert.deepEqual(field(projected(result, "skill", "rust-code"), "paths"), ["src/**/*.rs"]);
  assert.deepEqual(field(projected(result, "rule", "rust-code"), "paths"), ["src/**/*.rs"]);
});

test("a playbook with no trigger loads its rule at launch", () => {
  const result = emitted(base);
  assert.equal(field(projected(result, "rule", "rust-code"), "paths"), undefined);
});

test("a nested playbook places its rule and skill under the subdirectory's own .claude folders", () => {
  const result = emitted({ ...base, trigger: { nested: "apps/web" } });
  const rule = projected(result, "rule", "apps:web:rust-code");
  assert.equal(rule.location, "apps/web/.claude/rules/rust-code.md");
  assert.equal(field(rule, "paths"), undefined);
  const skill = projected(result, "skill", "apps:web:rust-code");
  assert.equal(skill.location, "apps/web/.claude/skills/rust-code/SKILL.md");
  assert.deepEqual(skill.fields[0], ["name", "rust-code"]);
  assert.match(skill.body, /read \[adding-a-module\]\(adding-a-module\.md\)/);
  assert.match(rule.body, /use the `\/apps\/web:rust-code` skill/);
});

test("a nested user-only playbook asks the user to run the skill by its nested invocation", () => {
  const result = emitted({ ...base, trigger: { nested: "apps/web" }, invocation: "user" });
  assert.match(projected(result, "rule", "apps:web:rust-code").body, /ask the user to run `\/apps\/web:rust-code`/);
});

test("a nested playbook refuses a directory that is no plain relative path", () => {
  for (const nested of ["", "/apps", "apps/../web", "apps/.claude", "apps/*"]) {
    assert.throws(() => playbook({ ...base, trigger: { nested } }), /nested directory .* is no plain relative path/);
  }
});

test("the rule holds the area's facts, then points at the skill by a typed mention", () => {
  const book = playbook(base);
  const result = emit(harness({ members: [...book.members] }));
  const body = projected(result, "rule", "rust-code").body;
  assert.equal(
    body,
    "# Rust code\n\nRun cargo fmt before committing.\n\n" +
      "For a topic in this area, use the `rust-code` skill: it routes to one file per topic.\n",
  );
  const ruleBody = book.rule.prose;
  assert.ok(ruleBody?.kind === "blocks");
  const pointer = ruleBody.values[1] as Text;
  assert.deepEqual(
    pointer.mentions.map((m) => m.target.address),
    ["skill:rust-code"],
  );
});

test("the router links each topic by its path, one topic file per procedure beside SKILL.md", () => {
  const result = emitted(base);
  const body = projected(result, "skill", "rust-code").body;
  assert.match(body, /- When adding a module: read \[adding-a-module\]\(adding-a-module\.md\)\./);
  assert.match(body, /- When writing a test: read \[writing-a-test\]\(writing-a-test\.md\)\./);
  assert.equal(projected(result, "supporting-doc", "adding-a-module").body.trim(), "# Adding a module");
  projected(result, "supporting-doc", "writing-a-test");
});

test("a user-only playbook asks the user to run it, and its skill keeps its own description", () => {
  const result = emitted({ ...base, trigger: { paths: ["src/**"] }, invocation: "user" });
  const skill = projected(result, "skill", "rust-code");
  assert.equal(field(skill, "disable-model-invocation"), true);
  assert.equal(field(skill, "description"), base.description);
  assert.match(projected(result, "rule", "rust-code").body, /ask the user to run `\/rust-code`/);
});

test("a model-only playbook hides its skill from the menu", () => {
  const result = emitted({ ...base, invocation: "model" });
  const skill = projected(result, "skill", "rust-code");
  assert.equal(field(skill, "user-invocable"), false);
  assert.equal(field(skill, "disable-model-invocation"), undefined);
});

test("the default invocation leaves both channels live", () => {
  const skill = projected(emitted(base), "skill", "rust-code");
  assert.equal(field(skill, "user-invocable"), undefined);
  assert.equal(field(skill, "disable-model-invocation"), undefined);
});

test("the router and pointer wording are renderers the consumer replaces", () => {
  const result = emitted({
    ...base,
    render: {
      router: (view) => text`# Routes\n\nFirst: ${view.topics[0].link}.\n`,
      pointer: (view) => text`See ${view.skill}.`,
    },
  });
  assert.match(projected(result, "skill", "rust-code").body, /^# Routes\n\nFirst: adding-a-module\.md\.\n/);
  assert.match(projected(result, "rule", "rust-code").body, /See rust-code\./);
});

test("replacing one renderer keeps the other's default", () => {
  const result = emitted({ ...base, render: { pointer: () => text`Use the skill.` } });
  assert.match(projected(result, "skill", "rust-code").body, /Open the one topic the step at hand needs/);
  assert.match(projected(result, "rule", "rust-code").body, /Use the skill\./);
});

test("a playbook declares no execution or preloading axis", () => {
  // @ts-expect-error -- `execution` is not a playbook field.
  playbook({ ...base, execution: "inline" });
  // @ts-expect-error -- `preloadedBy` is not a playbook field.
  playbook({ ...base, preloadedBy: [] });
});

test("a playbook refuses a blank description, no topics, and a duplicated topic", () => {
  assert.throws(() => playbook({ ...base, description: " " }), /description/);
  assert.throws(() => playbook({ ...base, topics: [] }), /at least one topic/);
  const [first] = base.topics;
  assert.throws(() => playbook({ ...base, topics: [first, first] }), /two topics are named `adding-a-module`/);
});

test("a playbook's rule and skill each fill the requirements named for them", () => {
  const book = playbook({ ...base, satisfies: { rule: ["standards"], skill: ["operations"] } });
  assert.deepEqual(book.rule.satisfies, ["standards"]);
  assert.deepEqual(book.skill!.satisfies, ["operations"]);
  for (const topic of book.topics) assert.deepEqual(topic.satisfies, []);
  const bare = playbook(base);
  assert.deepEqual([bare.rule.satisfies, bare.skill!.satisfies], [[], []]);
});

test("an attached clause lands in the lock over the area's rule, skill and topics", () => {
  const short = clause(maxLen("description", 200), { severity: "advisory", guidance: "Keep it short." });
  const book = playbook({ ...base, satisfies: { rule: ["standards"] }, attachments: { clauses: [short] } });
  const result = emit(harness({ members: [...book.members], require: { standards: { prose: "The standing facts." } } }));
  const area = result.declarations.requirements.find((r) => r.name === "playbook:rust-code");
  assert.ok(area, "the playbook publishes its area requirement");
  assert.equal(area.clauses.length, 1);
  assert.equal(area.clauses[0].guidance, "Keep it short.");
  const satisfiers = result.declarations.satisfies
    .filter((row) => row.requirement === "playbook:rust-code")
    .map((row) => row.member)
    .sort();
  assert.deepEqual(satisfiers, [
    "rule:rust-code",
    "skill:rust-code",
    "skill:rust-code/supporting-doc/adding-a-module",
    "skill:rust-code/supporting-doc/writing-a-test",
  ]);
  assert.ok(result.declarations.satisfies.some((row) => row.member === "rule:rust-code" && row.requirement === "standards"));
});

test("a playbook with no attached clause publishes no area requirement", () => {
  const result = emitted(base);
  assert.equal(result.declarations.requirements.find((r) => r.name === "playbook:rust-code"), undefined);
});

test("an ask fence derives settings permissions.ask over the owner paths, anchored at the project", () => {
  const book = playbook({ ...base, attachments: { fence: ["src/lib.rs", "migrations/**"] } });
  const result = emit(harness({ members: [...book.members] }));
  assert.deepEqual(result.permissions, { allow: [], ask: ["Edit(/migrations/**)", "Edit(/src/lib.rs)"] });
  assert.deepEqual(
    book.rule.needs.map((need) => need.list),
    ["ask", "ask"],
  );
});

test("a fence refuses a path that is not relative to the harness root", () => {
  for (const path of ["", "/src/**", "//etc/**", "~/x", "../up/**"]) {
    assert.throws(() => playbook({ ...base, attachments: { fence: [path] } }), /fence path .* is no glob relative/);
  }
});

test("a task script's allow rule is the Bash rule of the command as invoked", () => {
  const book = playbook({ ...base, attachments: { tasks: ["./scripts/deploy.sh staging", "cargo xtask lint"] } });
  const result = emit(harness({ members: [...book.members] }));
  assert.deepEqual(result.permissions, {
    allow: ["Bash(./scripts/deploy.sh staging)", "Bash(cargo xtask lint)"],
    ask: [],
  });
  assert.deepEqual(
    book.skill!.needs.map((need) => need.permission),
    ["Bash(./scripts/deploy.sh staging)", "Bash(cargo xtask lint)"],
  );
});

test("a task refuses a wildcard, a compound command and a blank one", () => {
  assert.throws(() => playbook({ ...base, attachments: { tasks: ["./deploy.sh *"] } }), /never a wildcard/);
  assert.throws(() => playbook({ ...base, attachments: { tasks: ["./a.sh && ./b.sh"] } }), /chains commands/);
  assert.throws(() => playbook({ ...base, attachments: { tasks: ["./a.sh | tee log"] } }), /chains commands/);
  assert.throws(() => playbook({ ...base, attachments: { tasks: [" "] } }), /blank/);
});

/** The `PreToolUse` hook registrations a result carries. */
function guardHooks(result: Result): Result["registrations"] {
  return result.registrations.filter((registration) => registration.kind === "hook" && registration.key === "PreToolUse");
}

test("a guard attachment emits a hook running temper guard and a lock area row", () => {
  const book = playbook({ ...base, trigger: { paths: ["src/**/*.rs"] }, attachments: { guard: { mode: "refuse" } } });
  assert.ok(book.guard, "the playbook carries its guard hook");
  assert.equal(book.members.at(-1), book.guard);
  const result = emit(harness({ members: [...book.members] }));
  const hooks = guardHooks(result);
  assert.equal(hooks.length, 1);
  assert.equal(hooks[0].fields.find(([key]) => key === "matcher")?.[1], "Write|Edit|MultiEdit");
  const handlers = hooks[0].fields.find(([key]) => key === "hooks")?.[1];
  assert.deepEqual(handlers, [{ type: "command" }]);
  assert.ok(hooks[0].fields.some(([key]) => key === "temper:gate-tool"), "the engine renders the guard's command");
  assert.deepEqual(result.declarations.areas, [{ rule: "rule:rust-code", paths: ["src/**/*.rs"], mode: "refuse" }]);
});

test("a nested playbook's guard binds everything beneath its directory", () => {
  const result = emitted({ ...base, trigger: { nested: "apps/web" }, attachments: { guard: { mode: "point" } } });
  assert.deepEqual(result.declarations.areas, [{ rule: "rule:apps:web:rust-code", paths: ["apps/web/**"], mode: "point" }]);
});

test("a guard attachment rides the harness's own gate guard hook, one command per edge", () => {
  const book = playbook({ ...base, trigger: { paths: ["src/**"] }, attachments: { guard: { mode: "point" } } });
  const result = emit(harness({ members: [...gateHooks(), ...book.members] }));
  assert.equal(guardHooks(result).length, 1);
  assert.equal(result.declarations.areas.length, 1);
});

test("a playbook with no guard attachment records no area and no hook", () => {
  const result = emitted({ ...base, trigger: { paths: ["src/**"] } });
  assert.deepEqual(result.declarations.areas, []);
  assert.deepEqual(guardHooks(result), []);
});

test("a guard attachment refuses a playbook with no trigger, since it names no paths", () => {
  assert.throws(() => playbook({ ...base, attachments: { guard: { mode: "refuse" } } }), /guard attachment .* names none/);
});

test("a precondition emits a guard hook over the area's file tools and an area row naming the skill", () => {
  const book = playbook({ ...base, trigger: { paths: ["src/**/*.rs"] }, attachments: { precondition: {} } });
  assert.ok(book.guard, "the precondition places the guard hook");
  const result = emit(harness({ members: [...book.members] }));
  const hooks = guardHooks(result);
  assert.equal(hooks.length, 1);
  assert.equal(hooks[0].fields.find(([key]) => key === "matcher")?.[1], "Write|Edit|MultiEdit");
  assert.deepEqual(result.declarations.areas, [
    { rule: "rule:rust-code", paths: ["src/**/*.rs"], precondition: "skill:rust-code" },
  ]);
});

test("a guard and a precondition on one area share one hook and one area row", () => {
  const result = emitted({
    ...base,
    trigger: { nested: "apps/web" },
    attachments: { guard: { mode: "point" }, precondition: {} },
  });
  assert.equal(guardHooks(result).length, 1);
  assert.deepEqual(result.declarations.areas, [
    { rule: "rule:apps:web:rust-code", paths: ["apps/web/**"], mode: "point", precondition: "skill:apps:web:rust-code" },
  ]);
});

test("a precondition refuses a playbook with no trigger, since it names no paths", () => {
  assert.throws(() => playbook({ ...base, attachments: { precondition: {} } }), /precondition attachment .* names none/);
});

test("a precondition refuses a user-only skill the model could never load", () => {
  assert.throws(
    () => playbook({ ...base, invocation: "user", trigger: { paths: ["src/**"] }, attachments: { precondition: {} } }),
    /user-only skill is withheld from the model/,
  );
});

test("a guard and a precondition naming different tools refuse, since they ride one hook", () => {
  const one = tool({ package: "@dtmd/temper", bin: "temper", name: "one" });
  const two = tool({ package: "@dtmd/temper", bin: "temper", name: "two" });
  assert.throws(
    () =>
      playbook({
        ...base,
        trigger: { paths: ["src/**"] },
        attachments: { guard: { mode: "refuse", tool: one }, precondition: { tool: two } },
      }),
    /ride one hook/,
  );
  const book = playbook({
    ...base,
    trigger: { paths: ["src/**"] },
    attachments: { guard: { mode: "refuse", tool: one }, precondition: { tool: one } },
  });
  assert.ok(book.guard);
});

test("a playbook's provenance reaches the lock as one pattern row: its area and the members it produced", () => {
  const book = playbook({ ...base, trigger: { paths: ["src/**"] } });
  const result = emit(harness({ members: [...gateHooks(), ...book.members] }));
  const patterns = result.declarations.patterns;
  assert.deepEqual(
    patterns.map((pattern) => pattern.id),
    ["gate-hooks", "playbook-rust-code"],
  );
  const row = patterns[1];
  assert.equal(row.title, "the `rust-code` playbook");
  assert.ok(row.area.some((line) => line.includes("`src/**`")), "the area names the trigger's paths");
  assert.deepEqual(
    row.members.map(({ member }) => member),
    [
      "rule:rust-code",
      "skill:rust-code",
      "skill:rust-code/supporting-doc/adding-a-module",
      "skill:rust-code/supporting-doc/writing-a-test",
    ],
  );
  assert.equal(row.members[0].surface, "the rule — the area's standing facts");
  assert.deepEqual(patterns[0].area, [], "the gate hooks declare no area");
});

test("a member authored on its own records no pattern row", () => {
  const result = emit(harness({ members: [tool({ package: "typescript", bin: "tsc" })] }));
  assert.deepEqual(result.declarations.patterns, []);
});

// ---------------------------------------------------------------------------
// Typed form: each part takes the form its input takes.
// ---------------------------------------------------------------------------

import { input } from "../src/index.js";
import { admission, direct, doc, invariantOf, orient, procedure, procedureAddress, sectionOf, standard } from "../src/patterns.js";

const bodies = (members: ReturnType<typeof playbook>["members"], admit = admission()) =>
  Object.fromEntries(emit(harness({ members: [...members], admit })).members.map((m) => [`${m.kind}:${m.name}`, m.body]));

const ship = procedure({
  title: "Ship",
  before: [orient("lead", "Ship from main only.")],
  outcome: "the release is live.",
  steps: ["Run the gate.", { do: "Push the tag.", why: "the tag push publishes." }],
  check: "the registry serves the version.",
});

test("a typed router is the skill's heading and one route per topic, each linking from the resolved target", () => {
  const book = playbook({
    name: "deploy",
    description: "Use when deploying.",
    facts: doc(sectionOf("Deploy", orient("about", "Ship from main."))),
    topics: [
      { name: "staging", when: "deploying to staging", prose: ship },
      { name: "prod", when: "deploying to prod", prose: ship },
    ],
  });
  const out = bodies(book.members);
  assert.equal(
    out["skill:deploy"],
    "# deploy\n\n- When deploying to staging: read [staging](staging.md).\n\n- When deploying to prod: read [prod](prod.md).\n",
  );
  assert.equal(
    out["rule:deploy"],
    "# Deploy\n\nShip from main.\n\nFor a procedure in this area, use the `deploy` skill: it routes to one topic per procedure.\n",
  );
});

test("a custom router refuses under typed facts: its path links cannot ride a typed block", () => {
  assert.throws(
    () =>
      playbook({
        name: "deploy",
        description: "Use when deploying.",
        facts: doc(orient("about", "Deploy.")),
        topics: [{ name: "t", when: "w", prose: text`# T` }],
        render: { router: () => text`# Custom` },
      }),
    /playbook `deploy`: a custom `render.router` returns text whose links are path mentions/,
  );
});

const pin = input(import.meta.url, "./playbook.test.js");
const cargo = tool({ system: "cargo" });
const held = invariantOf({
  key: "pinned",
  title: "A fix ships its test",
  rule: "A fix ships the test that would have caught it.",
  tell: "a green pre-fix tree.",
  held: { check: cargo, in: pin, says: "the pin." },
  fix: procedureAddress("area", "ship"),
});
const pinned = {
  name: "pinned",
  when: "fixing a bug",
  prose: standard({ invariants: [held], after: [direct("pre-fix", "The test fails on the pre-fix tree.")] }),
};
const shipping = { name: "ship", when: "shipping", prose: ship };

/** A playbook over `topics` in a harness that admits the vocabulary. */
function areaBook(topics: PlaybookInit["topics"], invocation?: PlaybookInit["invocation"]) {
  return playbook({
    name: "area",
    description: "Use in the area.",
    facts: doc(orient("about", "The area.")),
    topics,
    ...(invocation === undefined ? {} : { invocation }),
  });
}

test("a procedure topic renders done-means, steps by position and its check", () => {
  const out = bodies(areaBook([shipping]).members);
  assert.equal(
    out["supporting-doc:ship"],
    "# Ship\n\nShip from main only.\n\n**Done means:** the release is live.\n\n" +
      "1. Run the gate.\n2. Push the tag.\n   Why: the tag push publishes.\n\n**Check:** the registry serves the version.\n",
  );
});

test("a playbook's standard renders its invariants in the area's rule and emits no topic file for it", () => {
  const book = areaBook([shipping, pinned]);
  const out = emit(harness({ members: [cargo, ...book.members], admit: admission() })).members;
  assert.deepEqual(
    out.filter((m) => m.kind === "supporting-doc").map((m) => m.name),
    ["ship"],
  );
  assert.deepEqual(book.topics.map((t) => t.name), ["ship"]);
  assert.equal(
    out.find((m) => m.kind === "rule")!.body,
    "The area.\n\n# A fix ships its test\n\nA fix ships the test that would have caught it.\n\n" +
      "**Tell:** a green pre-fix tree.\n\n**Held by:** the pin.\n\n**Fix:** [ship](../skills/area/ship.md).\n\n" +
      "The test fails on the pre-fix tree.\n\n" +
      "For a procedure in this area, use the `area` skill: it routes to one topic per procedure.\n",
  );
});

test("a standard's check files are claimed by path on the area's rule, never declared as its inputs", () => {
  const book = areaBook([shipping, pinned]);
  assert.deepEqual(book.rule.pathClaims, [pin]);
  assert.deepEqual(book.rule.inputs, []);
  assert.ok(book.topics.every((t) => t.inputs.length === 0 && t.pathClaims.length === 0));
});

test("a playbook's router routes only to its procedure and prose topics", () => {
  const plain = { name: "notes", when: "reading notes", prose: doc(sectionOf("Notes", orient("notes", "Loose notes."))) };
  const out = bodies([cargo, ...areaBook([pinned, shipping, plain]).members]);
  assert.equal(
    out["skill:area"],
    "# area\n\n- When shipping: read [ship](ship.md).\n\n- When reading notes: read [notes](notes.md).\n",
  );
});

/** The rule's body for a playbook over `topics`, its pointer last. */
function pointerOf(topics: PlaybookInit["topics"], invocation?: PlaybookInit["invocation"]): string {
  return bodies(areaBook(topics, invocation).members)["rule:area"]!;
}

const tidy = standard({
  invariants: [invariantOf({ key: "tidy", title: "The area stays tidy", rule: "Nothing lies loose.", tell: "a loose file.", held: { review: "review." } })],
});

test("a playbook's default pointer names only the forms its skill's topics take, never standard", () => {
  const plain = { name: "notes", when: "reading notes", prose: doc(sectionOf("Notes", orient("notes", "Loose notes."))) };
  const tidying = { name: "tidy", when: "tidying", prose: tidy };
  const said = (topics: PlaybookInit["topics"], invocation?: PlaybookInit["invocation"]) =>
    pointerOf(topics, invocation).split("\n\n").at(-1)!;
  assert.equal(said([shipping]), "For a procedure in this area, use the `area` skill: it routes to one topic per procedure.\n");
  assert.equal(
    said([tidying, shipping]),
    "For a procedure in this area, use the `area` skill: it routes to one topic per procedure.\n",
  );
  assert.equal(
    said([plain, tidying, shipping]),
    "For a procedure or other topic in this area, use the `area` skill: it routes to one file per topic.\n",
  );
  assert.equal(said([plain]), "For a topic in this area, use the `area` skill: it routes to one file per topic.\n");
  assert.equal(
    said([shipping], "user"),
    "This area's procedures run only when the user invokes them: when one is needed, ask the user to run `/area`.\n",
  );
  assert.equal(
    said([shipping, plain, tidying], "user"),
    "This area's procedures and other topics load only when the user invokes them: when one is needed, ask the user to run `/area`.\n",
  );
  const seen: PointerView["forms"][] = [];
  playbook({
    name: "area",
    description: "Use in the area.",
    facts: text`The area.`,
    topics: [tidying, shipping, plain],
    render: { pointer: (view) => (seen.push(view.forms), text`See the skill.`) },
  });
  assert.deepEqual(seen, [["procedure", "prose"]]);
});

test("a playbook whose every topic is a standard emits its rule alone with no skill and no pointer", () => {
  const book = areaBook([{ name: "tidy", when: "tidying", prose: tidy }], "user");
  assert.equal(book.skill, undefined);
  assert.deepEqual(book.members, [book.rule]);
  assert.deepEqual(book.topics, []);
  const out = emit(harness({ members: [...book.members], admit: admission() })).members;
  assert.deepEqual(out.filter((m) => m.kind === "skill" || m.kind === "supporting-doc"), []);
  const body = out.find((m) => m.kind === "rule" && m.name === "area")!.body;
  assert.ok(body.endsWith("**Held by:** review.\n"), body);
  assert.doesNotMatch(body, /skill|invokes/);
});

test("a playbook whose every topic is a standard refuses a precondition attachment, having no skill to require", () => {
  const standardsOnly = {
    name: "area",
    description: "Use in the area.",
    facts: doc(orient("about", "The area.")),
    topics: [{ name: "tidy", when: "tidying", prose: tidy }],
    trigger: { paths: ["src/**"] },
  };
  assert.throws(
    () => playbook({ ...standardsOnly, attachments: { precondition: {} } }),
    /every topic is a standard, so it emits no skill .* a `precondition`/,
  );
  assert.throws(() => playbook({ ...standardsOnly, attachments: { tasks: ["make"] } }), /`tasks`/);
  assert.throws(() => playbook({ ...standardsOnly, satisfies: { skill: ["ops"] } }), /`satisfies.skill`/);
  assert.equal(playbook({ ...standardsOnly, attachments: { guard: { mode: "point" } } }).members.length, 2);
});

/** One standard's body, emitted through a playbook's rule after its facts. */
function standardBody(body: ReturnType<typeof standard>): string {
  const rendered = pointerOf([{ name: "pinned", when: "fixing a bug", prose: body }]);
  return rendered.slice("The area.\n\n".length);
}

const lower = invariantOf({
  key: "red-on-base",
  title: "A test line fails on the base",
  rule: "Each test line fails on the pre-fix tree.",
  tell: "a line green on the base.",
  held: "none",
});

test("a standard renders a principle's standards after the directives after places beneath it", () => {
  const principle = invariantOf({
    key: "pinned",
    title: "A fix ships its test",
    rule: "A fix ships the test that would have caught it.",
    tell: "a green pre-fix tree.",
    held: { standards: [lower] },
  });
  const body = standardBody(standard({ invariants: [principle], after: [direct("pre-fix", "The test fails on the pre-fix tree.")] }));
  const directive = body.indexOf("The test fails on the pre-fix tree.");
  const heading = body.indexOf("## A test line fails on the base");
  assert.ok(directive > 0 && heading > directive, body);
});

test("a standard whose principle has no standards renders its after directives directly beneath it", () => {
  const body = standardBody(standard({ invariants: [lower], after: [direct("pre-fix", "The test fails on the pre-fix tree.")] }));
  assert.ok(body.startsWith("# A test line fails on the base\n\n"), body);
  assert.ok(body.endsWith("\n\nThe test fails on the pre-fix tree.\n"), body);
});

test("a standard composes each standard once as a heading beneath its principle", () => {
  const principle = invariantOf({
    key: "pinned",
    title: "A fix ships its test",
    rule: "A fix ships the test that would have caught it.",
    tell: "a green pre-fix tree.",
    held: { standards: [lower] },
  });
  const body = standardBody(standard({ invariants: [principle], after: [direct("pre-fix", "The test fails on the pre-fix tree.")] }));
  assert.equal(body.split("A test line fails on the base").length - 1, 1, body);
  assert.match(body, /^## A test line fails on the base$/m);
  assert.match(body, /^# A fix ships its test$/m);
});

test("a typed playbook in a harness admitting nothing refuses: typed nodes need an admission", () => {
  const book = playbook({ name: "area", description: "Use in the area.", facts: doc(orient("about", "Area.")), topics: [{ name: "t", when: "w", prose: text`# T` }] });
  assert.throws(() => emit(harness({ members: [...book.members] })), /does not nest within host kind `rule`/);
});

/** A standard holding one directive keyed `key` beneath an invariant keyed `invariant`. */
function keyed(invariant: string, key: string): ReturnType<typeof standard> {
  return standard({
    invariants: [invariantOf({ key: invariant, title: `Holds ${invariant}`, rule: "It holds.", tell: "it breaks.", held: "none" })],
    after: [direct(key, "Do the thing.")],
  });
}

test("two standards whose nodes share a key refuse at compose naming both topics", () => {
  assert.throws(
    () =>
      areaBook([
        { name: "first", when: "w", prose: keyed("one", "1") },
        { name: "second", when: "w", prose: keyed("two", "1") },
      ]),
    /playbook `area`: directive `1` is keyed by topic `first` and topic `second`/,
  );
});

test("a standard whose node shares a key with the area's facts refuses at compose naming the topic", () => {
  assert.throws(
    () =>
      playbook({
        name: "area",
        description: "Use in the area.",
        facts: doc(orient("about", "The area."), direct("1", "Keep it tidy.")),
        topics: [{ name: "tidy", when: "w", prose: keyed("tidy", "1") }],
      }),
    /playbook `area`: directive `1` is keyed by the area's facts and topic `tidy`/,
  );
});

test("a standard's node keeps its authored key at the area's rule address", () => {
  const book = areaBook([shipping, { name: "first", when: "w", prose: keyed("one", "1") }, { name: "second", when: "w", prose: keyed("two", "2") }]);
  const prose = book.rule.prose;
  assert.equal(prose?.kind, "blocks");
  const keys = prose!.kind === "blocks" ? prose!.values.map((v) => ("leaves" in v ? `${v.kind}/${v.key}` : "")) : [];
  for (const authored of ["invariant/one", "directive/1", "invariant/two", "directive/2"]) {
    assert.ok(keys.includes(authored), `${authored} in ${keys.join(", ")}`);
  }
  // Both standards' nodes emit under the rule, each at its authored key.
  assert.doesNotThrow(() => emit(harness({ members: [...book.members], admit: admission() })));
});
