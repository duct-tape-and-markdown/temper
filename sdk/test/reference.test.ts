/**
 * The harness reference — temper's operate skill declared as a member and rendered at
 * emit from the harness that lists it.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import { clause, dial, dialDefaultContract, harness, kind, reference, required, requirement, requirementDefaultContract, review, span, text } from "../src/index.js";
import { emit } from "../src/emit.js";
import { rule, settingsLocal, skill, skillDefaultContract } from "../src/claude-code.js";
import * as cc from "../src/claude-code.js";
import { shippedDefaultContract } from "../src/declarations.js";
import { gateHooks, playbook } from "../src/patterns.js";
import { SKILL_BUDGET_TOKENS, estimatedTokens } from "../src/reference.js";

function declared(...extra: Parameters<typeof harness>[0]["members"]) {
  return harness({
    members: [
      rule({ name: "rust", paths: ["src/**/*.rs"], prose: text`# Rust` }),
      ...extra,
    ],
    require: {
      "release-procedure": requirement({ prose: "How a release is cut." }),
      conventions: requirement({ prose: "The code conventions.", required: false }),
    },
  });
}

function referenceOf(result: ReturnType<typeof emit>) {
  const member = result.members.find((m) => m.kind === "skill" && m.name === "harness-map");
  assert.ok(member, "the declared reference projects as the `harness-map` skill");
  return member;
}

test("declared reference emits its SKILL.md with the mechanics, one index line per requirement, and its kinds behind one pointer", () => {
  const result = emit(declared(...reference().members));
  const skillMember = referenceOf(result);
  const body = skillMember.body;
  assert.ok(body.startsWith("# Operating the temper gate\n"), body);
  assert.match(body, /## Change the harness/);
  assert.match(body, /`temper check \.`/);

  const lines = body.split("\n");
  assert.deepEqual(
    lines.filter((line) => line.includes("](kind")),
    [
      "For the contract in force over a kind — its counsel, locus, fields, edges and clauses — read [kinds.md](kinds.md).",
    ],
  );
  const kinds = result.members.find((m) => m.kind === "supporting-doc" && m.name === "kinds");
  assert.ok(kinds, "the kinds in play are indexed in their own topic");
  const kindLines = kinds.body.split("\n").filter((line) => line.includes("](kind-"));
  assert.deepEqual(kindLines, [
    "- When you add or change a `rule` member, read [kind-rule.md](kind-rule.md).",
    "- When you add or change a `skill` member, read [kind-skill.md](kind-skill.md).",
  ]);
  const requirementLines = lines.filter((line) => line.includes("](requirement-"));
  assert.deepEqual(requirementLines, [
    "- When you fill, change, or move the `conventions` requirement, read [requirement-conventions.md](requirement-conventions.md).",
    "- When you fill, change, or move the `release-procedure` requirement, read [requirement-release-procedure.md](requirement-release-procedure.md).",
  ]);
  // The body is the method and its index — no member is listed.
  assert.doesNotMatch(body, /\brust\b/);
});

test("the emitted SKILL.md carries the method, its anti-patterns and its guards, the finding stance spelled once", () => {
  const body = referenceOf(emit(declared(...reference().members))).body;
  for (const step of [
    /\*\*Find what is contracted near the change\.\*\*/,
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
  assert.match(body, /the source wins until `temper emit` refreshes the map/);
  // The finding stance folds into the method: one home, no separate section.
  assert.doesNotMatch(body, /## Fix the artifact, or challenge the contract/);
  assert.equal(body.match(/true positive by\s+construction/g)?.length, 1);
});

test("declared reference description names the contracted requirements", () => {
  const description = referenceOf(emit(declared(...reference().members))).fields.find(([key]) => key === "description")?.[1];
  assert.equal(typeof description, "string");
  assert.match(description as string, /^Use when operating the temper gate/);
  assert.match(description as string, /Its contracted requirements: `conventions`, `release-procedure`\.$/);
});

test("declared reference may declare satisfies and so own its requirement", () => {
  const program = harness({
    members: [...reference({ satisfies: ["gate-operation"] }).members],
    require: { "gate-operation": requirement({ prose: "How to operate the gate." }) },
  });
  const result = emit(program);
  assert.deepEqual(
    result.declarations.satisfies.map((row) => [row.member, row.requirement]),
    [["skill:harness-map", "gate-operation"]],
  );
  assert.match(referenceOf(result).body, /\[requirement-gate-operation\.md\]/);
});

test("declared reference renders only committed declarations", () => {
  const program = harness({
    members: [
      ...reference().members,
      settingsLocal({ name: "settings.local", requires: { "machine-only": requirement({ prose: "One machine's slot." }) } }),
      dial({ name: "dial" }),
    ],
  });
  const result = referenceOf(emit(program));
  assert.doesNotMatch(result.body, /settings-local|kind-dial|machine-only/);
  const description = result.fields.find(([key]) => key === "description")?.[1] as string;
  assert.doesNotMatch(description, /contracted requirements/);
});

test("a harness without the reference projects no harness-map skill", () => {
  const result = emit(declared(skill({ name: "other", description: "Use when testing.", prose: text`# Other` })));
  assert.equal(
    result.members.find((m) => m.name === "harness-map"),
    undefined,
  );
});

function requirementTopicOf(result: ReturnType<typeof emit>, name: string) {
  const topic = result.members.find((m) => m.kind === "supporting-doc" && m.name === `requirement-${name}`);
  assert.ok(topic, `the reference carries a requirement-${name}.md topic`);
  assert.equal(topic.host, "skill:harness-map");
  return topic.body;
}

test("declared reference renders one requirement topic per requirement: prose, verifier, owners", () => {
  const program = harness({
    members: [
      ...reference({ satisfies: ["gate-operation"] }).members,
      rule({ name: "release", prose: text`# Release`, satisfies: ["release-procedure"] }),
    ],
    require: {
      "gate-operation": requirement({ prose: "How to operate the gate." }),
      "release-procedure": requirement({
        prose: "How a release is cut.",
        verifier: review("the release captain reads the cut against the recipe."),
      }),
    },
  });
  const result = emit(program);

  assert.equal(
    requirementTopicOf(result, "release-procedure"),
    [
      "# The `release-procedure` requirement",
      "",
      "How a release is cut.",
      "",
      "## Verifier",
      "",
      "It is held by review: the release captain reads the cut against the recipe.",
      "",
      "## Owners",
      "",
      "- `rule:release`",
      "",
    ].join("\n"),
  );
  const unheld = requirementTopicOf(result, "gate-operation");
  assert.match(unheld, /^How to operate the gate\.$/m);
  assert.match(unheld, /It is unheld — no verifier is declared/);
  assert.doesNotMatch(unheld, /held by review/);
  assert.match(unheld, /^- `skill:harness-map`$/m);
});

test("a requirement topic names that no member fills an unfilled requirement", () => {
  const result = emit(declared(...reference().members));
  assert.match(requirementTopicOf(result, "conventions"), /## Owners\n\nNo member fills it yet\.\n$/);
});

test("a contracted requirement's reference topic is titled and named as a requirement, never a domain", () => {
  const result = emit(declared(...reference().members));
  const body = referenceOf(result).body;
  assert.match(body, /^### Requirements$/m);
  assert.match(requirementTopicOf(result, "conventions"), /^# The `conventions` requirement$/m);
  const topics = result.members.filter((m) => m.kind === "supporting-doc");
  for (const rendered of [body, ...topics.map((m) => m.body)]) {
    assert.doesNotMatch(rendered, /domain/i);
  }
  for (const topic of topics) assert.doesNotMatch(topic.name, /domain/);
});

test("the reference's requirement topics are only its committed requirements", () => {
  const program = harness({
    members: [
      ...reference().members,
      settingsLocal({ name: "settings.local", requires: { "machine-only": requirement({ prose: "One machine's slot." }) } }),
    ],
  });
  const topics = emit(program).members.filter((m) => m.kind === "supporting-doc" && m.name.startsWith("requirement-"));
  assert.deepEqual(topics, []);
});

function kindTopicOf(result: ReturnType<typeof emit>, name: string) {
  const topic = result.members.find((m) => m.kind === "supporting-doc" && m.name === `kind-${name}`);
  assert.ok(topic, `the reference carries a kind-${name}.md topic`);
  assert.equal(topic.host, "skill:harness-map");
  return topic.body;
}

test("declared reference renders one kind topic per kind: counsel, locus, fields, edges with intent, clauses, requirements — and no member", () => {
  const standard = kind<{ readonly title?: string; readonly owner?: string }>({
    name: "standard",
    locus: { kind: "at", root: "standards", glob: "*.md" },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [{ via: "always" }],
    edgeFields: [{ field: "owner", to: [skill] }],
    guidance: "A standard states one rule an agent can follow.",
    fieldGuidance: {
      title: "Name the rule, not the topic.",
      owner: "The skill that keeps this standard current.",
    },
  });
  const program = harness({
    members: [
      ...reference().members,
      skill({ name: "standards", description: "Use when touching standards.", prose: text`# Standards` }),
      standard({ name: "naming-standard", owner: "standards", satisfies: ["code-standards"] }),
    ],
    expect: [
      {
        kind: standard,
        clauses: [clause(required("title"), { severity: "required", guidance: "Every standard is titled." })],
      },
    ],
    require: {
      "code-standards": requirement({ prose: "The code standards are written down.", kind: standard }),
    },
  });
  const result = emit(program);
  const body = kindTopicOf(result, "standard");

  assert.equal(
    body,
    [
      "# The `standard` kind",
      "",
      "Counsel (authored):",
      "",
      "A standard states one rule an agent can follow.",
      "",
      "## Locus",
      "",
      "Each member is its own document, at:",
      "",
      "- `standards/*.md`",
      "",
      "## Fields",
      "",
      "- `title`: Name the rule, not the topic.",
      "",
      "## Edges",
      "",
      "### Out",
      "",
      "- `owner` → `skill`: The skill that keeps this standard current.",
      "",
      "## Clauses",
      "",
      "- `required` on `title` (required, authored)",
      "",
      "## Requirements",
      "",
      "- `code-standards` (declared over this kind; a member of this kind fills it) — read [requirement-code-standards.md](requirement-code-standards.md).",
      "",
    ].join("\n"),
  );
  // The edge's intent reads at its other end too.
  assert.match(
    kindTopicOf(result, "skill"),
    /### In\n\n- `standard`\.`owner` → here: The skill that keeps this standard current\./,
  );
  // A topic grows with declarations, never with documents: no member is named.
  for (const topic of result.members.filter((m) => m.kind === "supporting-doc" && m.name.startsWith("kind-"))) {
    assert.doesNotMatch(topic.body, /naming-standard|`standards`|skill:harness-map/);
  }
});

test("a kind topic states an unbound kind and an uncounselled edge plainly", () => {
  const page = kind<object>({
    name: "page",
    locus: { kind: "at", root: "pages", glob: "*.md" },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [{ via: "always" }],
  });
  const linked = kind<{ readonly next?: string }>({
    name: "linked",
    locus: { kind: "at", root: "docs", glob: "*.md" },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [{ via: "always" }],
    edgeFields: [{ field: "next", to: [page] }],
  });
  const result = emit(harness({ members: [...reference().members, page({ name: "p" }), linked({ name: "a" })] }));
  const body = kindTopicOf(result, "linked");
  assert.match(body, /^The kind declares no counsel\.$/m);
  assert.match(body, /### Out\n\n- `next` → `page`: no intent declared\./);
  assert.match(kindTopicOf(result, "page"), /### In\n\n- `linked`\.`next` → here: no intent declared\./);
  assert.match(body, /## Clauses\n\nThe program binds no clauses over it/);
  assert.doesNotMatch(body, /## Requirements/);
});

test("a kind topic renders the contract in force, built-in and authored marked which, clauses as pointers", () => {
  const [kept] = skillDefaultContract;
  assert.ok(kept !== undefined && kept.guidance !== undefined, "the skill default contract opens with a guided clause");
  const retuned = { ...kept, severity: "advisory" as const };
  const program = harness({
    members: [...reference().members],
    expect: [{ kind: skill, clauses: [...skillDefaultContract, retuned] }],
  });
  const body = kindTopicOf(emit(program), "skill");
  assert.ok(body.includes(`Counsel (built-in):\n\n${skill.facts.guidance?.trim()}`), body);
  const clauses = body.slice(body.indexOf("## Clauses\n\n") + "## Clauses\n\n".length).split("\n\n")[0];
  const lines = (clauses ?? "").split("\n").filter((line) => line !== "");
  assert.equal(lines.length, skillDefaultContract.length + 1);
  assert.equal(lines[0], "- `required` on `name` (required, built-in)");
  assert.equal(lines.at(-1), "- `required` on `name` (advisory, authored)");
  // A clause is a pointer: no clause's guidance reaches the topic.
  for (const bound of skillDefaultContract) {
    if (bound.guidance !== undefined) assert.ok(!body.includes(bound.guidance), `guidance leaked: ${bound.guidance}`);
  }
});

test("an unbound built-in kind's topic lists the default contract temper ships for it, each clause built-in", () => {
  const body = kindTopicOf(emit(harness({ members: [...reference().members] })), "skill");
  const section = body.slice(body.indexOf("## Clauses\n\n") + "## Clauses\n\n".length);
  assert.ok(
    section.startsWith("The program binds no clauses over it, so the default contract temper ships for it holds its members:\n\n"),
    body,
  );
  const lines = section.split("\n").filter((line) => line.startsWith("- `"));
  assert.equal(lines.length, skillDefaultContract.length);
  assert.equal(lines[0], "- `required` on `name` (required, built-in)");
  assert.ok(lines.every((line) => line.endsWith(", built-in)")), lines.join("\n"));
  for (const bound of skillDefaultContract) {
    if (bound.guidance !== undefined) assert.ok(!body.includes(bound.guidance), `guidance leaked: ${bound.guidance}`);
  }
});

test("a bound built-in renders only the clauses it binds: an override is authored and a dropped default is absent", () => {
  const [kept, ...dropped] = skillDefaultContract;
  assert.ok(kept !== undefined && dropped.length > 0, "the skill default contract has a clause to keep and one to drop");
  const retuned = { ...kept, severity: "advisory" as const };
  const body = kindTopicOf(
    emit(harness({ members: [...reference().members], expect: [{ kind: skill, clauses: [retuned] }] })),
    "skill",
  );
  const section = body.slice(body.indexOf("## Clauses\n\n") + "## Clauses\n\n".length).split("\n\n")[0] ?? "";
  assert.deepEqual(section.trim().split("\n"), ["- `required` on `name` (advisory, authored)"]);
  assert.doesNotMatch(body, /default contract temper ships/);
  assert.doesNotMatch(body, /, built-in\)/);
});

test("every shipped kind resolves to its own exported default contract, the set the embedded lock carries", () => {
  const pairs: [{ readonly facts: { readonly name: string } }, readonly unknown[]][] = [
    [cc.agent, cc.agentDefaultContract],
    [cc.command, cc.commandDefaultContract],
    [dial, dialDefaultContract],
    [cc.handler, cc.handlerDefaultContract],
    [cc.hook, cc.hookDefaultContract],
    [cc.installedPlugin, cc.installedPluginDefaultContract],
    [cc.knownMarketplace, cc.knownMarketplaceDefaultContract],
    [cc.marketplace, cc.marketplaceDefaultContract],
    [cc.mcp, cc.mcpDefaultContract],
    [cc.mcpServer, cc.mcpServerDefaultContract],
    [cc.memory, cc.memoryDefaultContract],
    [cc.memoryLocal, cc.memoryLocalDefaultContract],
    [cc.outputStyle, cc.outputStyleDefaultContract],
    [cc.pluginManifest, cc.pluginManifestDefaultContract],
    [cc.rule, cc.ruleDefaultContract],
    [cc.settings, cc.settingsDefaultContract],
    [cc.settingsLocal, cc.settingsLocalDefaultContract],
    [cc.skill, cc.skillDefaultContract],
    [cc.supportingDoc, cc.supportingDocDefaultContract],
    [cc.tool, cc.toolDefaultContract],
    [requirement, requirementDefaultContract],
  ];
  for (const [shipped, contract] of pairs) {
    assert.equal(shippedDefaultContract(shipped.facts.name), contract, shipped.facts.name);
  }
  assert.equal(shippedDefaultContract("standard"), undefined);
});

test("an unbound built-in whose shipped default contract is empty says no clause holds it", () => {
  const program = harness({
    members: [...reference().members, cc.knownMarketplace({ name: "acme", source: { source: "github", repo: "acme/m" } })],
  });
  assert.match(
    kindTopicOf(emit(program), "known-marketplace"),
    /## Clauses\n\nThe program binds no clauses over it, and the default contract temper ships for it is empty/,
  );
});

test("the reference's kind topics are only its committed kinds", () => {
  const program = harness({ members: [...reference().members, settingsLocal({ name: "settings.local" }), dial({ name: "dial" })] });
  const names = emit(program)
    .members.filter((m) => m.kind === "supporting-doc")
    .map((m) => m.name);
  assert.deepEqual(names, ["kind-rule", "kind-skill", "kinds"]);
});

test("every reference topic is reached by a typed mention, never a hand-typed link", () => {
  const result = emit(
    harness({
      members: [
        rule({ name: "rust", paths: ["src/**"], satisfies: ["conventions"], prose: text`# Rust` }),
        ...reference().members,
        ...gateHooks(),
      ],
      require: { conventions: requirement({ prose: "The code conventions.", required: false }) },
    }),
  );
  const topics = result.members.filter((m) => m.kind === "supporting-doc");
  assert.ok(topics.length > 0, "the reference carries topics");
  const reached = new Set(result.declarations.mentions.map((row) => row.target));
  for (const topic of topics) {
    assert.ok(
      reached.has(`skill:harness-map/supporting-doc/${topic.name}`),
      `no mention row reaches ${topic.name}: the supporting-doc degree floor would fire on it`,
    );
  }
  // A kind topic's requirement links are mentions too, from the topic to its sibling.
  assert.ok(
    result.declarations.mentions.some(
      (row) =>
        row.member.startsWith("skill:harness-map/supporting-doc/kind-") &&
        row.target.startsWith("skill:harness-map/supporting-doc/requirement-"),
    ),
  );
});

function deployPlaybook(name: string, satisfies?: readonly string[]) {
  return playbook({
    name,
    description: `Use when deploying ${name}.`,
    facts: span(`# ${name}`),
    topics: [{ name: "staging", when: "deploying to staging", prose: text`# Staging` }],
    trigger: { paths: [`${name}/**`] },
    ...(satisfies === undefined ? {} : { satisfies: { skill: satisfies } }),
  });
}

test("the reference indexes each declared pattern as a unit, its topic naming its members and what they fill", () => {
  const deploy = deployPlaybook("deploy", ["release-procedure"]);
  const result = emit(declared(...reference().members, ...gateHooks(), ...deploy.members));
  const body = referenceOf(result).body;
  const patternLines = body.split("\n").filter((line) => line.includes("](pattern-"));
  assert.deepEqual(patternLines, [
    "- When you change the gate hooks, read [pattern-gate-hooks.md](pattern-gate-hooks.md).",
    "- When you change the `deploy` playbook, read [pattern-playbook-deploy.md](pattern-playbook-deploy.md).",
  ]);
  assert.match(body, /^### Patterns$/m);

  const topic = result.members.find((m) => m.kind === "supporting-doc" && m.name === "pattern-playbook-deploy");
  assert.ok(topic, "the playbook carries its own pattern topic");
  assert.equal(topic.host, "skill:harness-map");
  assert.equal(
    topic.body,
    [
      "# The `deploy` playbook",
      "",
      "## Shape",
      "",
      "- Its rule loads on a read of `deploy/**`; its skill is listed always.",
      "- Both the model and the user may invoke its skill.",
      "",
      "## Members",
      "",
      "- `rule:deploy`: the rule — the area's standing facts — its kind in [kind-rule.md](kind-rule.md).",
      "- `skill:deploy`: the skill — the router to its procedures — its kind in [kind-skill.md](kind-skill.md).",
      "- `skill:deploy/supporting-doc/staging`: the procedure for when deploying to staging — its kind in [kind-supporting-doc.md](kind-supporting-doc.md).",
      "",
      "## Requirements",
      "",
      "- `release-procedure` — read [requirement-release-procedure.md](requirement-release-procedure.md).",
      "",
    ].join("\n"),
  );
  // A member authored on its own is no pattern's unit.
  assert.doesNotMatch(body, /pattern-.*rust/);
});

test("the rendered SKILL.md stays within the compaction budget over a large harness, its growth in topic files", () => {
  const count = 400;
  const require = Object.fromEntries(
    Array.from({ length: count }, (_, i) => [
      `requirement-number-${String(i).padStart(3, "0")}`,
      requirement({ prose: `Requirement ${i}.`, required: false }),
    ]),
  );
  const playbooks = Array.from({ length: count }, (_, i) => deployPlaybook(`area-${String(i).padStart(3, "0")}`));
  const result = emit(
    harness({ members: [...reference().members, ...gateHooks(), ...playbooks.flatMap((p) => p.members)], require }),
  );
  const member = referenceOf(result);
  const description = member.fields.find(([key]) => key === "description")?.[1] as string;
  const rendered = `---\nname: harness-map\ndescription: ${JSON.stringify(description)}\n---\n\n${member.body}`;
  assert.ok(
    estimatedTokens(rendered) < SKILL_BUDGET_TOKENS,
    `SKILL.md estimates ${estimatedTokens(rendered)} tokens, past the ${SKILL_BUDGET_TOKENS} budget`,
  );
  assert.match(description, /, and \d+ more\.$/);

  // Every pattern and requirement is indexed exactly once: in SKILL.md or in the overflow topic.
  const overflow = result.members.find((m) => m.kind === "supporting-doc" && m.name === "index");
  assert.ok(overflow, "the lines SKILL.md has no room for move to an index topic");
  assert.match(member.body, /\[index\.md\]\(index\.md\)/);
  const indexed = [member.body, overflow.body]
    .flatMap((body) => body.split("\n"))
    .filter((line) => /^- When you (change|fill)/.test(line));
  assert.equal(indexed.length, count + 1 + count);
  const reached = new Set(result.declarations.mentions.map((row) => row.target));
  assert.ok(reached.has("skill:harness-map/supporting-doc/index"), "SKILL.md reaches its overflow topic by a mention");
  for (const name of Object.keys(require)) {
    assert.equal(indexed.filter((line) => line.includes(`\`${name}\``)).length, 1, name);
  }
  for (let i = 0; i < count; i += 1) {
    const id = `area-${String(i).padStart(3, "0")}`;
    assert.equal(indexed.filter((line) => line.includes(`[pattern-playbook-${id}.md]`)).length, 1, id);
  }
});

test("the declared reference ships as a playbook whose rule loads on the harness's sources and projections and routes to harness-map", () => {
  const map = reference();
  assert.deepEqual(map.members, [map.rule, map.skill]);
  const result = emit(declared(...map.members, ...gateHooks()));
  const routing = result.members.find((m) => m.kind === "rule" && m.name === "harness-map");
  assert.ok(routing, "the reference projects its routing rule as `.claude/rules/harness-map.md`");
  const paths = routing.fields.find(([key]) => key === "paths")?.[1];
  // The program's sources, then every committed kind's locus — the skill's topic files among them.
  assert.deepEqual(paths, [
    "**/.claude/rules/**/*.md",
    "**/.claude/skills/*/*.md",
    "**/.claude/skills/*/SKILL.md",
    ".claude/settings.json",
    ".temper/**",
  ]);
  assert.match(routing.body, /`harness-map` skill/);
  assert.ok(
    result.declarations.mentions.some((row) => row.member === "rule:harness-map" && row.target === "skill:harness-map"),
    "the rule's mention is a typed edge to the skill",
  );
});
