/**
 * The block vocabulary: each node renders its own information, headings nest by position,
 * an invariant draws its holder and fix as edges, a summary is derived from what it rolls
 * up, and admission states which host holds which node.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import { blocks, harness, input, mentionOf, text, tool } from "../src/index.js";
import { emit } from "../src/emit.js";
import { memory, rule, skill, supportingDoc } from "../src/claude-code.js";
import {
  admission,
  direct,
  doc,
  factOf,
  intentTrace,
  invariantOf,
  orient,
  playbook,
  procedureAddress,
  procedure,
  procedureOf,
  reviewRemainder,
  sectionOf,
  standard,
  summaryOf,
  vocabularyContracts,
} from "../src/patterns.js";

const body = (h: ReturnType<typeof harness>, name: string) => emit(h).members.find((m) => m.name === name)!.body;
const cargo = tool({ system: "cargo" });

test("headings nest by position: a section's level is its depth, never authored", () => {
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: doc(sectionOf("temper", orient("what", "A type system."), sectionOf("Commands", direct("fmt", "Run `cargo fmt`.")))),
      }),
    ],
    admit: admission(),
  });
  assert.equal(body(h, "CLAUDE"), "# temper\n\nA type system.\n\n## Commands\n\nRun `cargo fmt`.\n");
});

test("a node's words never open a heading: a heading is a section's", () => {
  assert.throws(() => doc(orient("about", "# Area\n\nWhat the area is.")), /opens a markdown heading in its words/);
});

test("an invariant renders its rule, why, tell, holder and fix, under the heading its position gives it", () => {
  const fixIt = procedureOf({ key: "fix-it", outcome: "the tree is flat.", steps: ["Move the module up."], check: "`ls src` shows no directory." });
  const flat = invariantOf({
    key: "flat",
    title: "The tree stays flat",
    rule: "`src/` is a flat module list.",
    why: "A flat list reads at a glance.",
    tell: "a directory under `src/`.",
    held: { review: "review." },
    fix: procedureAddress("area", "fix-it"),
  });
  const area = skill({ name: "area", description: "Use in the area.", prose: blocks() });
  const topic = supportingDoc({ name: "fix-it", host: area, prose: doc(fixIt) });
  const standing = rule({ name: "flat", prose: doc(sectionOf("Code", flat)) });
  const h = harness({ members: [area, topic, standing], admit: admission() });
  assert.equal(
    body(h, "flat"),
    "# Code\n\n## The tree stays flat\n\n`src/` is a flat module list.\n\nA flat list reads at a glance.\n\n" +
      "**Tell:** a directory under `src/`.\n\n**Held by:** review.\n\n**Fix:** [fix-it](../skills/area/fix-it.md).\n",
  );
  assert.equal(flat.value.leaves.held, "review");
});

test("an invariants tell and held by render as separate paragraphs", () => {
  const held = invariantOf({ key: "held", title: "Held", rule: "The rule.", tell: "the tell.", held: { review: "the read." } });
  const out = body(harness({ members: [rule({ name: "held", prose: doc(held) })], admit: admission() }), "held");
  assert.equal(out, "# Held\n\nThe rule.\n\n**Tell:** the tell.\n\n**Held by:** the read.\n");
});

test("a check holder is an edge to the tool that executes the judgment, and its file a path the host claims", () => {
  const pin = input(import.meta.url, "./vocabulary.test.js");
  const pinned = invariantOf({
    key: "pinned",
    title: "Pinned",
    rule: "A fix ships its test.",
    tell: "x.",
    held: { check: cargo, in: pin, says: "the pin." },
  });
  assert.equal(pinned.value.leaves.held, "check");
  assert.equal(pinned.value.leaves.check, "root/tool/cargo");
  assert.deepEqual(pinned.pathClaims, [pin]);
  const none = invariantOf({ key: "free", title: "Free", rule: "Free.", tell: "x.", held: "none" });
  assert.equal(none.value.leaves.held, "none");
  assert.equal(none.value.leaves.check, undefined);
  assert.throws(
    () => invariantOf({ key: "bad", title: "Bad", rule: "Bad.", tell: "x.", held: { check: memory({ name: "m" }), in: pin, says: "y." } }),
    /invariant `bad`: `check` names what executes the judgment/,
  );
  const unfiled = { check: cargo, says: "y." } as unknown as { check: typeof cargo; in: typeof pin; says: string };
  assert.throws(
    () => invariantOf({ key: "unfiled", title: "U", rule: "U.", tell: "x.", held: unfiled }),
    /invariant `unfiled`: a check holder names `in`/,
  );
});

test("a dangling fix edge refuses at emit: an edge's facts are derived, never fabricated", () => {
  const broken = invariantOf({ key: "b", title: "B", rule: "B.", tell: "x.", held: "none", fix: procedureAddress("area", "gone") });
  const standing = rule({ name: "b", prose: doc(broken) });
  assert.throws(() => emit(harness({ members: [standing], admit: admission() })), /edge field `fix` names .*resolves to no composed member/);
});

test("a procedure numbers its steps by position and gives a step's why where one is stated", () => {
  const value = procedureOf({
    key: "ship",
    title: "Ship",
    outcome: "the release is live.",
    steps: ["Run the gate.", { do: "Push the tag.", why: "the tag push publishes." }],
    check: "the registry serves it.",
  });
  assert.deepEqual(
    value.collections.steps!.map((entry) => entry.key),
    ["1", "2"],
  );
  assert.equal(value.leaves.n, undefined);
});

test("a fact renders its claim as its heading, then what it means and its source", () => {
  const nameMax = factOf({
    key: "name-max",
    claim: "Filesystem `NAME_MAX` is 255",
    detail: "Size an identifier that becomes a filename off the tightest consumer.",
    source: "ext4, APFS and NTFS documentation.",
  });
  const area = skill({ name: "area", description: "Use in the area.", prose: blocks() });
  const h = harness({ members: [area, supportingDoc({ name: "name-max", host: area, prose: doc(nameMax) })], admit: admission() });
  assert.equal(
    body(h, "name-max"),
    "# Filesystem `NAME_MAX` is 255\n\nSize an identifier that becomes a filename off the tightest consumer.\n\n**Source:** ext4, APFS and NTFS documentation.\n",
  );
});

test("a blank fact source refuses naming the unverified marker rather than the prefix convention", () => {
  assert.throws(
    () => factOf({ key: "x", claim: "X.", detail: "y.", source: " " }),
    (err: Error) => /fact `x`: `source` is blank/.test(err.message) && /\{ unverified: /.test(err.message) && !/`UNVERIFIED`/.test(err.message),
  );
  assert.throws(() => factOf({ key: "x", claim: "X.", detail: "y.", source: { unverified: " " } }), /fact `x`: `unverified` is blank/);
});

test("an unverified fact renders what is missing as its source", () => {
  const nameMax = factOf({
    key: "name-max",
    claim: "Filesystem `NAME_MAX` is 255",
    detail: "Size an identifier off the tightest consumer.",
    source: { unverified: "the NTFS limit is uncited." },
  });
  assert.equal(nameMax.value.leaves.sourced, "unverified");
  const area = skill({ name: "area", description: "Use in the area.", prose: blocks() });
  const h = harness({ members: [area, supportingDoc({ name: "name-max", host: area, prose: doc(nameMax) })], admit: admission() });
  assert.equal(
    body(h, "name-max"),
    "# Filesystem `NAME_MAX` is 255\n\nSize an identifier off the tightest consumer.\n\n**Source:** unverified — the NTFS limit is uncited.\n",
  );
});

test("an edge's embedded target kind is in play with the kind declaring it, so a harness composing none still resolves the edge", () => {
  const free = invariantOf({ key: "free", title: "Free", rule: "Free.", tell: "x.", held: "none" });
  const { declarations } = emit(harness({ members: [rule({ name: "free", prose: doc(free) })], admit: admission() }));
  assert.ok(declarations.kinds.some((row) => row.name === "invariant"), "the host's node is in play");
  assert.ok(declarations.kinds.some((row) => row.name === "procedure"), "the fix edge's target kind is in play");
});

test("a summary rolls up rules and claims, so it cannot disagree with them", () => {
  const nodes = [
    invariantOf({ key: "a", title: "A", rule: "A first rule.", tell: "x.", held: "none" }),
    factOf({ key: "b", claim: "A fact.", detail: "y.", source: "z." }),
  ];
  const h = harness({ members: [rule({ name: "area", prose: doc(summaryOf("roll-up", nodes)) })], admit: admission() });
  assert.equal(body(h, "area"), "- A first rule.\n- A fact.\n");
});

test("a node carries the fields a summary reads: an invariant its title and rule, a fact its claim", () => {
  const held = invariantOf({ key: "a", title: "Modules are deep", rule: "Few exports.", tell: "x.", held: "none" });
  const fact = factOf({ key: "b", claim: "NAME_MAX is 255.", detail: "y.", source: "z." });
  assert.equal(held.title, "Modules are deep");
  assert.equal(held.rule, "Few exports.");
  assert.equal(fact.claim, "NAME_MAX is 255.");
});

test("a summary maps flume invariant nodes to their bold title and rule from each node's own fields", () => {
  const invariants = [
    invariantOf({ key: "one-home", title: "One job, one home", rule: "Extend the existing surface before adding one.", tell: "x.", held: "none" }),
    invariantOf({ key: "derived", title: "Derived state is computed", rule: "Never store it beside its source.", tell: "y.", held: { review: "the read" } }),
  ];
  const titled = summaryOf("posture", invariants, (i) => `**${i.title}.** ${i.rule}`);
  const h = harness({ members: [rule({ name: "area", prose: doc(titled) })], admit: admission() });
  assert.equal(
    body(h, "area"),
    "- **One job, one home.** Extend the existing surface before adding one.\n- **Derived state is computed.** Never store it beside its source.\n",
  );
});

test("a citation is a mention in a leaf: its text renders from the target", () => {
  const target = skill({ name: "deploy", description: "Use when deploying.", prose: blocks() });
  const h = harness({
    members: [target, memory({ name: "CLAUDE", prose: doc(direct("route", text`Before a deploy, use the \`${mentionOf(target)}\` skill.`)) })],
    admit: admission(),
  });
  assert.equal(body(h, "CLAUDE"), "Before a deploy, use the `deploy` skill.\n");
});

test("admission states the opinion: memory orients, a rule binds with its standards' invariants, a topic teaches with facts and a procedure", () => {
  const byHost = Object.fromEntries(admission().map((entry) => [entry.host.key, entry.admits.map((kind) => kind.key)]));
  assert.deepEqual(byHost, {
    memory: ["section", "orientation", "directive"],
    rule: ["section", "orientation", "directive", "summary", "invariant"],
    skill: ["section", "orientation", "directive", "route", "procedure"],
    "supporting-doc": ["section", "orientation", "directive", "procedure", "fact", "summary"],
  });
});

test("admission admits an invariant in a rule and refuses one in a skill topic", () => {
  const held = invariantOf({ key: "i", title: "I", rule: "I.", tell: "x.", held: "none" });
  assert.equal(body(harness({ members: [rule({ name: "area", prose: doc(held) })], admit: admission() }), "area"), "# I\n\nI.\n\n**Tell:** x.\n\n**Held by:** nothing.\n");
  const area = skill({ name: "area", description: "Use in the area.", prose: blocks() });
  assert.throws(
    () => emit(harness({ members: [area, supportingDoc({ name: "topic", host: area, prose: doc(held) })], admit: admission() })),
    /embedded value `i` is of kind `invariant`, which does not nest within host kind `supporting-doc`/,
  );
});

test("the shipped contracts: an unheld invariant is advisory; the intent trace ships unbound", () => {
  assert.deepEqual(
    vocabularyContracts.map((binding) => [binding.kind.key, binding.clauses.map((c) => [c.predicate, c.severity])]),
    [
      ["invariant", [[{ key: "deny", field: "held", values: ["none"] }, "advisory"]]],
      ["fact", [[{ key: "deny", field: "sourced", values: ["unverified"] }, "advisory"]]],
    ],
  );
  assert.deepEqual(
    intentTrace.map((binding) => binding.kind.key),
    ["invariant", "directive"],
  );
});

/** The `serves` leaf of each nested row emit writes for `h`, by `<host>/<kind>/<key>`. */
const servesRows = (h: ReturnType<typeof harness>) =>
  Object.fromEntries(
    emit(h).declarations.nested_members.map((row) => [`${row.host}/${row.kind}/${row.key}`, row.leaves.serves]),
  );

const engineeringPlaybook = (extra: { serves?: string } = {}) =>
  playbook({
    name: "engineering",
    description: "Use before adding code under src/.",
    trigger: { paths: ["src/**"] },
    satisfies: { rule: ["posture"], skill: ["routing"] },
    facts: doc(sectionOf("Engineering", direct("about", "How code enters."), orient("index", "Each line is one rule."))),
    topics: [
      {
        name: "one-job",
        when: "adding code",
        prose: standard({
          invariants: [invariantOf({ key: "one-job", title: "One job", rule: "One home.", tell: "a twin", held: { review: "the read" } })],
          after: [direct("1", "Extend before adding.", extra)],
        }),
      },
      {
        name: "fold",
        when: "folding a duplicate",
        prose: procedure({ title: "Fold", outcome: "one home.", steps: ["Merge the twin."], check: "one surface left." }),
      },
    ],
  });

const playbookHarness = (extra: { serves?: string } = {}) =>
  harness({
    require: { posture: { prose: "code takes the posture" }, routing: { prose: "a session finds the topic" }, own: { prose: "its own intent" } },
    members: [...engineeringPlaybook(extra).members],
    admit: admission(),
  });

test("a direct or orient node with no serves inside a playbook carries serves to the requirement the playbook satisfies on its lock row", () => {
  const rows = servesRows(playbookHarness());
  assert.deepEqual(rows["rule:engineering/directive/about"], ["root/requirement/posture"]);
  assert.deepEqual(rows["rule:engineering/orientation/index"], ["root/requirement/posture"]);
});

test("a playbook pointer directive carries serves to the requirement its rule satisfies", () => {
  assert.deepEqual(servesRows(playbookHarness())["rule:engineering/directive/pointer"], ["root/requirement/posture"]);
});

test("a node in a skill topic with no serves takes its skill's satisfies", () => {
  const rows = servesRows(playbookHarness());
  assert.deepEqual(rows["skill:engineering/supporting-doc/fold/procedure/fold"], ["root/requirement/routing"]);
});

test("a standard's nodes in the rule with no serves take the rule's satisfies", () => {
  const rows = servesRows(playbookHarness());
  assert.deepEqual(rows["rule:engineering/invariant/one-job"], ["root/requirement/posture"]);
  assert.deepEqual(rows["rule:engineering/directive/1"], ["root/requirement/posture"]);
});

test("a node with an explicit serves keeps its own", () => {
  const rows = servesRows(playbookHarness({ serves: "root/requirement/own" }));
  assert.deepEqual(rows["rule:engineering/directive/1"], ["root/requirement/own"]);
  assert.deepEqual(rows["rule:engineering/invariant/one-job"], ["root/requirement/posture"]);
});

test("a node whose enclosing members satisfy nothing draws no serves, so the trace still reports it", () => {
  const h = harness({ members: [memory({ name: "CLAUDE", prose: doc(direct("fmt", "Run `cargo fmt`.")) })], admit: admission() });
  assert.equal(servesRows(h)["memory:CLAUDE/directive/fmt"], undefined);
});

/** A principle held through two standards, one checked and one unheld, with a review remainder. */
const ladder = () => {
  const checked = invariantOf({
    key: "checked",
    title: "Checked",
    rule: "A check holds this.",
    tell: "x.",
    held: { check: cargo, in: input(import.meta.url, "./vocabulary.test.js"), says: "the pin." },
  });
  const unheld = invariantOf({ key: "unheld", title: "Unheld", rule: "Nothing holds this.", tell: "y.", held: "none" });
  const principle = invariantOf({
    key: "principle",
    title: "Principle",
    rule: "The principle.",
    tell: "z.",
    held: { standards: [checked, unheld], review: "the read for the rest." },
  });
  return { checked, unheld, principle };
};

const ladderHarness = (principle: ReturnType<typeof invariantOf>, extra: readonly ReturnType<typeof invariantOf>[] = []) => {
  const standing = rule({ name: "posture", prose: doc(sectionOf("Posture", principle, ...extra)) });
  return harness({ members: [cargo, standing], admit: admission() });
};

test("a member carrying a check holder's file lowers it to a path-claim row, never an input row", () => {
  const { principle } = ladder();
  const standing = rule({ name: "posture", pathClaims: [...principle.pathClaims], prose: doc(sectionOf("Posture", principle)) });
  const declarations = emit(harness({ members: [cargo, standing], admit: admission() })).declarations;
  assert.deepEqual(declarations.inputs, []);
  assert.equal(declarations.path_claims.length, 1);
  assert.equal(declarations.path_claims[0]!.member, "rule:posture");
  assert.match(declarations.path_claims[0]!.source_path, /vocabulary\.test\.js$/);
});

test("an invariant held through its standards composes them a heading beneath it and draws a through edge to each", () => {
  const { principle } = ladder();
  const h = ladderHarness(principle);
  const out = body(h, "posture");
  assert.match(out, /^# Posture\n\n## Principle\n\nThe principle\.\n\n\*\*Tell:\*\* z\.\n\n\*\*Held by:\*\* the 2 standards beneath it; the read for the rest\.\n\n### Checked\n/);
  assert.match(out, /### Unheld\n/);
  const row = emit(h).declarations.nested_members.find((r) => r.key === "principle")!;
  const topic = "rule:posture";
  assert.deepEqual(row.leaves.through, [`${topic}/invariant/checked`, `${topic}/invariant/unheld`]);
  assert.equal(row.leaves.held, "standards");
  assert.equal(row.leaves.remainder, "the read for the rest.");
  assert.ok(row.placed_edges?.includes("through"), "the render places the through edges");
  assert.equal(principle.pathClaims.length, 1, "a standard's check file rides on the principle");
});

test("a standard named by value but composed twice refuses at emit as ambiguous", () => {
  const { principle, checked } = ladder();
  // A second host, so the two compositions sit at two addresses rather than one.
  const other = rule({ name: "other", prose: doc(sectionOf("Other", checked)) });
  const h = ladderHarness(principle);
  const twice = harness({ members: [...h.members, other], admit: admission() });
  assert.throws(() => emit(twice), /edge field `through` names `invariant` `checked` by value, which is composed in 2 places/);
});

test("a standard named by value but composed nowhere refuses at emit as dangling", () => {
  const { principle } = ladder();
  // The principle's own value composed bare, without doc() laying its standards beneath it.
  const standing = rule({ name: "posture", prose: blocks(principle.value) });
  assert.throws(() => emit(harness({ members: [standing], admit: admission() })), /by value, which is composed nowhere/);
});

test("a principle whose standards lead back to it refuses at emit", () => {
  const back = invariantOf({
    key: "back",
    title: "Back",
    rule: "Leads back.",
    tell: "x.",
    held: { standards: ["rule:posture/invariant/principle"] },
  });
  const principle = invariantOf({ key: "principle", title: "Principle", rule: "P.", tell: "z.", held: { standards: [back] } });
  assert.throws(() => emit(ladderHarness(principle)), /`through` edges lead back to it/);
});

test("the review remainder ships unbound: it admits every holder but review alone", () => {
  assert.deepEqual(
    reviewRemainder.map((binding) => [binding.kind.key, binding.clauses.map((c) => [c.predicate, c.severity])]),
    [["invariant", [[{ key: "enum", field: "held", values: ["check", "standards", "none"] }, "advisory"]]]],
  );
  assert.ok(!vocabularyContracts.some((binding) => binding.clauses.some((c) => c.predicate.key === "enum")));
});

/** An invariant whose fix names `fixIt` by value, hosted beside wherever `fixIt` is composed. */
const fixByValue = (procedureHosts: number) => {
  const fixIt = procedureOf({ key: "fix-it", outcome: "the tree is flat.", steps: ["Move the module up."], check: "`ls src` is flat." });
  const flat = invariantOf({ key: "flat", title: "Flat", rule: "Flat.", tell: "a directory.", held: { review: "review." }, fix: fixIt });
  const area = skill({ name: "area", description: "Use in the area.", prose: blocks() });
  const topics = Array.from({ length: procedureHosts }, (_, i) => supportingDoc({ name: `fix-${i}`, host: area, prose: doc(fixIt) }));
  const standing = rule({ name: "flat", prose: doc(sectionOf("Code", flat)) });
  return harness({ members: [area, ...topics, standing], admit: admission() });
};

test("an invariant's fix named by value resolves to the address its procedure is composed at", () => {
  const h = fixByValue(1);
  const row = emit(h).declarations.nested_members.find((r) => r.key === "flat")!;
  assert.equal(row.leaves.fix, "skill:area/supporting-doc/fix-0/procedure/fix-it");
  assert.match(body(h, "flat"), /\*\*Fix:\*\* \[fix-it\]\(\.\.\/skills\/area\/fix-0\.md\)\.\n$/);
});

test("a fix named by value but composed nowhere refuses at emit as dangling", () => {
  assert.throws(() => emit(fixByValue(0)), /edge field `fix` names `procedure` `fix-it` by value, which is composed nowhere/);
});

test("a fix named by value but composed twice refuses at emit as ambiguous", () => {
  assert.throws(() => emit(fixByValue(2)), /edge field `fix` names `procedure` `fix-it` by value, which is composed in 2 places/);
});

test("an invariant's fix named by address still resolves", () => {
  const fixIt = procedureOf({ key: "fix-it", outcome: "flat.", steps: ["Move."], check: "flat." });
  const flat = invariantOf({ key: "flat", title: "Flat", rule: "Flat.", tell: "x.", held: { review: "review." }, fix: procedureAddress("area", "fix-it") });
  const area = skill({ name: "area", description: "Use in the area.", prose: blocks() });
  const h = harness({
    members: [area, supportingDoc({ name: "fix-it", host: area, prose: doc(fixIt) }), rule({ name: "flat", prose: doc(flat) })],
    admit: admission(),
  });
  const row = emit(h).declarations.nested_members.find((r) => r.key === "flat")!;
  assert.equal(row.leaves.fix, "skill:area/supporting-doc/fix-it/procedure/fix-it");
});
