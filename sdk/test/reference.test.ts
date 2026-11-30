/**
 * The harness reference — temper's operate skill declared as a member and rendered at
 * emit from the harness that lists it.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import { clause, dial, harness, kind, reference, required, requirement, review, text } from "../src/index.js";
import { emit } from "../src/emit.js";
import { rule, settingsLocal, skill, skillDefaultContract } from "../src/claude-code.js";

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

test("declared reference emits its SKILL.md with the mechanics and one index line per kind and per requirement", () => {
  const result = emit(declared(reference()));
  const skillMember = referenceOf(result);
  const body = skillMember.body;
  assert.ok(body.startsWith("# Operating the temper gate\n"), body);
  assert.match(body, /## Fix the artifact, or challenge the contract/);
  assert.match(body, /`temper check \.`/);

  const lines = body.split("\n");
  const kindLines = lines.filter((line) => line.includes("](kind-"));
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

test("declared reference description names the contracted requirements", () => {
  const description = referenceOf(emit(declared(reference()))).fields.find(([key]) => key === "description")?.[1];
  assert.equal(typeof description, "string");
  assert.match(description as string, /^Use when operating the temper gate/);
  assert.match(description as string, /Its contracted requirements: `conventions`, `release-procedure`\.$/);
});

test("declared reference may declare satisfies and so own its requirement", () => {
  const program = harness({
    members: [reference({ satisfies: ["gate-operation"] })],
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
      reference(),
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
      reference({ satisfies: ["gate-operation"] }),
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
  const result = emit(declared(reference()));
  assert.match(requirementTopicOf(result, "conventions"), /## Owners\n\nNo member fills it yet\.\n$/);
});

test("a contracted requirement's reference topic is titled and named as a requirement, never a domain", () => {
  const result = emit(declared(reference()));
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
      reference(),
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
      reference(),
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
  const result = emit(harness({ members: [reference(), page({ name: "p" }), linked({ name: "a" })] }));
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
    members: [reference()],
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

test("the reference's kind topics are only its committed kinds", () => {
  const program = harness({ members: [reference(), settingsLocal({ name: "settings.local" }), dial({ name: "dial" })] });
  const names = emit(program)
    .members.filter((m) => m.kind === "supporting-doc")
    .map((m) => m.name);
  assert.deepEqual(names, ["kind-skill"]);
});

test("every reference topic is reached by a typed mention, never a hand-typed link", () => {
  const result = emit(
    harness({
      members: [rule({ name: "rust", paths: ["src/**"], satisfies: ["conventions"], prose: text`# Rust` }), reference()],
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
