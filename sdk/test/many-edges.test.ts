/**
 * A list-valued edge: an embedded kind declares an edge field `many`, its leaf is a list of
 * addresses, each element resolves (or refuses) as a single edge does, the row carries the
 * list as a list, and a render reads the resolved targets in authored order.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import type { KindDefinition, ResolvedEmbeddedMemberValue } from "../src/index.js";
import { blocks, embeddedMemberValue, extend, harness, kind, requirement, text } from "../src/index.js";
import { emit } from "../src/emit.js";
import { memory, rule } from "../src/claude-code.js";

/** An embedded kind whose `rests` field is a many edge to rules, rendered from its targets. */
function groundedKind(render?: (value: ResolvedEmbeddedMemberValue) => string) {
  return kind<{ says: string; rests: readonly string[] }>(
    {
      name: "grounded",
      locus: { kind: "embedded" },
      unitShape: "file",
      leaves: { says: true, rests: true },
      edgeFields: [{ field: "rests", to: [rule], many: true }],
    },
    render === undefined ? {} : { render },
  );
}

const rules = ["one", "two", "three"].map((name) => rule({ name, paths: [`${name}/**`], prose: text`# Rule` }));

function grounded(rests: readonly string[], render?: (value: ResolvedEmbeddedMemberValue) => string) {
  const kindDef = groundedKind(render);
  return harness({
    members: [
      ...rules,
      memory({ name: "CLAUDE", prose: blocks(embeddedMemberValue({ kind: kindDef, key: "g", leaves: { says: "A claim.", rests } })) }),
    ],
    admit: [{ host: memory, admits: [kindDef] }],
  });
}

test("a render reads a many edge's resolved targets in authored order", () => {
  const listed = (value: ResolvedEmbeddedMemberValue) =>
    `${value.leaves.says} Rests on ${value.targetLists.rests!.map((target) => target.name).join(", ")}.`;
  const out = emit(grounded(["rule:three", "rule:one"], listed));
  assert.equal(out.members.find((m) => m.name === "CLAUDE")!.body, "A claim. Rests on three, one.\n");
});

test("the row carries a many edge as a list leaf, beside the text leaves, and its format placed it", () => {
  const listed = (value: ResolvedEmbeddedMemberValue) => value.targetLists.rests!.map((t) => t.name).join(" ");
  const row = emit(grounded(["rule:one", "rule:two"], listed)).declarations.nested_members.find((r) => r.kind === "grounded")!;
  assert.deepEqual(row.leaves, { says: "A claim.", rests: ["rule:one", "rule:two"] });
  assert.deepEqual(row.placed_edges, ["rests"]);
});

test("the default view writes a many edge as a TOML array", () => {
  const body = emit(grounded(["rule:one", "rule:two"])).members.find((m) => m.name === "CLAUDE")!.body;
  assert.match(body, /rests = \["rule:one", "rule:two"\]/);
});

test("each element resolves as one edge: a dangling element refuses by its own address", () => {
  assert.throws(
    () => emit(grounded(["rule:one", "skill:nowhere"])),
    /edge field `rests` names `skill:nowhere`, which resolves to no composed member/,
  );
});

test("a list on a field not declared many, or one address on a many field, refuses at compose", () => {
  const plain = kind<{ source: string }>({
    name: "plain",
    locus: { kind: "embedded" },
    unitShape: "file",
    leaves: { source: true },
    edgeFields: [{ field: "source", to: [rule] }],
  });
  assert.throws(
    () => embeddedMemberValue({ kind: plain, key: "p", leaves: { source: ["rule:one", "rule:two"] } }),
    /leaf `source` is a list, but only an edge field its kind declares `many` takes one/,
  );
  assert.throws(
    () => embeddedMemberValue({ kind: groundedKind(), key: "g", leaves: { says: "x", rests: "rule:one" } }),
    /edge field `rests` is declared `many` — pass its addresses as a list/,
  );
  assert.throws(
    () => embeddedMemberValue({ kind: groundedKind(), key: "g", leaves: { says: "x", rests: ["rule:one", ""] } }),
    /edge field `rests` element 1 is no address/,
  );
});

/** An adopter kind whose `field` is a many edge to requirements, declaring the enclosing default or not. */
function intentKind(field: string, enclosingSatisfies: boolean) {
  return kind<Record<string, string | readonly string[]>>({
    name: "claimed",
    locus: { kind: "embedded" },
    unitShape: "file",
    leaves: { says: true, [field]: true },
    edgeFields: [{ field, to: [requirement], many: true, ...(enclosingSatisfies ? { enclosingSatisfies: true as const } : {}) }],
  });
}

function intentRow(field: string, enclosingSatisfies: boolean) {
  const kindDef = intentKind(field, enclosingSatisfies);
  const host = rule({
    name: "posture",
    paths: ["src/**"],
    satisfies: ["posture"],
    prose: blocks(embeddedMemberValue({ kind: kindDef, key: "c", leaves: { says: "A claim." } })),
  });
  const h = harness({ require: { posture: { prose: "code takes the posture" } }, members: [host], admit: [{ host: rule, admits: [kindDef] }] });
  return emit(h).declarations.nested_members.find((row) => row.kind === "claimed")!;
}

test("an adopter kind's requirement edge field declaring the enclosing default takes its host's satisfies on its lock row", () => {
  assert.deepEqual(intentRow("rests", true).leaves.rests, ["root/requirement/posture"]);
});

test("an edge field named serves that declares no enclosing default draws no inherited edge", () => {
  assert.equal(intentRow("serves", false).leaves.serves, undefined);
});

test("an edge field declaring the enclosing default refuses unless it is many over the requirement kind", () => {
  assert.throws(
    () =>
      kind<{ rests: string }>({
        name: "single",
        locus: { kind: "embedded" },
        unitShape: "file",
        leaves: { rests: true },
        edgeFields: [{ field: "rests", to: [rule], many: true, enclosingSatisfies: true }],
      }),
    /edge field `rests` declares `enclosingSatisfies`, so it must be declared `many` with the requirement kind/,
  );
});

/** An embedded base whose `rests` leaf is plain text: a subkind's delta is what makes it an edge. */
type Noted = Record<string, string | readonly string[]>;

const notedBase = kind<Noted>({
  name: "noted",
  locus: { kind: "embedded" },
  unitShape: "file",
  leaves: { says: true, rests: true },
});

test("a subkind adds a many edge field that resolves a list of targets", () => {
  const sub = extend<Noted, Noted>(
    notedBase,
    { name: "noted-many", edgeFields: [{ field: "rests", to: [rule], many: true }] },
  );
  const h = harness({
    members: [
      ...rules,
      memory({ name: "CLAUDE", prose: blocks(embeddedMemberValue({ kind: sub, key: "n", leaves: { says: "A claim.", rests: ["rule:two", "rule:one"] } })) }),
    ],
    admit: [{ host: memory, admits: [sub] }],
  });
  const row = emit(h).declarations.nested_members.find((r) => r.kind === "noted-many")!;
  assert.deepEqual(row.leaves.rests, ["rule:two", "rule:one"]);
  assert.throws(
    () =>
      emit(
        harness({
          members: [
            ...rules,
            memory({ name: "CLAUDE", prose: blocks(embeddedMemberValue({ kind: sub, key: "n", leaves: { says: "x", rests: ["rule:one", "skill:nowhere"] } })) }),
          ],
          admit: [{ host: memory, admits: [sub] }],
        }),
      ),
    /edge field `rests` names `skill:nowhere`, which resolves to no composed member/,
  );
});

test("a subkind adds an edge field that takes its enclosing member's requirements when absent", () => {
  const sub = extend<Noted, Noted>(
    notedBase,
    { name: "noted-intent", edgeFields: [{ field: "rests", to: [requirement], many: true, enclosingSatisfies: true }] },
  );
  const host = rule({
    name: "posture",
    paths: ["src/**"],
    satisfies: ["posture"],
    prose: blocks(embeddedMemberValue({ kind: sub, key: "c", leaves: { says: "A claim." } })),
  });
  const h = harness({ require: { posture: { prose: "code takes the posture" } }, members: [host], admit: [{ host: rule, admits: [sub] }] });
  const row = emit(h).declarations.nested_members.find((r) => r.kind === "noted-intent")!;
  assert.deepEqual(row.leaves.rests, ["root/requirement/posture"]);
});

test("a subkind edge field declaring the enclosing default that is not many over the requirement kind is refused", () => {
  assert.throws(
    () =>
      extend<Noted, Noted>(notedBase, {
        name: "noted-wrong",
        edgeFields: [{ field: "rests", to: [rule], many: true, enclosingSatisfies: true }],
      }),
    /edge field `rests` declares `enclosingSatisfies`, so it must be declared `many` with the requirement kind/,
  );
});

/** An adopter kind whose `next` edges run between its own nodes and declare they never cycle. */
const linked: KindDefinition<Noted> = kind<Noted>({
  name: "linked",
  locus: { kind: "embedded" },
  unitShape: "file",
  leaves: { says: true, next: true },
  edgeFields: [
    {
      field: "next",
      get to() {
        return [linked] as const;
      },
      many: true,
      acyclic: true,
    },
  ],
});

/** `CLAUDE` composing one `node` value per entry of `edges`, each drawing its `next` edges by key. */
function chained(node: KindDefinition<Noted>, field: string, edges: Readonly<Record<string, readonly string[]>>) {
  const values = Object.entries(edges).map(([key, next]) =>
    embeddedMemberValue({ kind: node, key, leaves: { says: key, [field]: next.map((to) => `memory:CLAUDE/${node.key}/${to}`) } }),
  );
  return harness({ members: [memory({ name: "CLAUDE", prose: blocks(...values) })], admit: [{ host: memory, admits: [node] }] });
}

test("an adopter kind's edge field declaring acyclic refuses a composition whose edges through it cycle, naming the cycle", () => {
  assert.doesNotThrow(() => emit(chained(linked, "next", { a: ["b"], b: ["c"], c: [] })));
  assert.throws(
    () => emit(chained(linked, "next", { a: ["b"], b: ["c"], c: ["a"] })),
    /`memory:CLAUDE\/linked\/a`: its `next` edges lead back to it \(`memory:CLAUDE\/linked\/a` → `memory:CLAUDE\/linked\/b` → `memory:CLAUDE\/linked\/c` → `memory:CLAUDE\/linked\/a`\)/,
  );
});

/** `CLAUDE` composing one `linked` value per entry of `edges`, each `next` edge spelled as written. */
function chainedAsWritten(edges: Readonly<Record<string, readonly string[]>>) {
  const values = Object.entries(edges).map(([key, next]) => embeddedMemberValue({ kind: linked, key, leaves: { says: key, next } }));
  return harness({ members: [memory({ name: "CLAUDE", prose: blocks(...values) })], admit: [{ host: memory, admits: [linked] }] });
}

test("an acyclic edge field refuses a cycle whose edges name their targets by bare key", () => {
  assert.throws(
    () => emit(chainedAsWritten({ a: ["b"], b: ["linked:c"], c: ["a"] })),
    /`memory:CLAUDE\/linked\/a`: its `next` edges lead back to it \(`memory:CLAUDE\/linked\/a` → `memory:CLAUDE\/linked\/b` → `memory:CLAUDE\/linked\/c` → `memory:CLAUDE\/linked\/a`\)/,
  );
  assert.throws(
    () => emit(chainedAsWritten({ a: ["b"], b: ["memory:CLAUDE/linked/a"] })),
    /`memory:CLAUDE\/linked\/a` → `memory:CLAUDE\/linked\/b` → `memory:CLAUDE\/linked\/a`/,
  );
});

/** A file kind whose `next` edges run between its own members and declare they never cycle. */
const chapter: KindDefinition<{ readonly next?: readonly string[] }> = kind<{ readonly next?: readonly string[] }>({
  name: "chapter",
  locus: { kind: "at", root: "docs", glob: "*.md" },
  format: "yaml-frontmatter",
  unitShape: "file",
  registration: [{ via: "always" }],
  edgeFields: [
    {
      field: "next",
      get to() {
        return [chapter] as const;
      },
      many: true,
      acyclic: true,
    },
  ],
});

/** One `chapter` file member per entry of `edges`, each drawing its `next` edges by name. */
function chapters(edges: Readonly<Record<string, readonly string[]>>) {
  return harness({ members: Object.entries(edges).map(([name, next]) => chapter({ name, next, prose: text`# Chapter` })) });
}

test("an acyclic edge field on a file member's own fields refuses its cycle, naming it", () => {
  assert.doesNotThrow(() => emit(chapters({ a: ["b"], b: ["c"], c: [] })));
  assert.throws(
    () => emit(chapters({ a: ["b"], b: ["c"], c: ["a"] })),
    /`chapter:a`: its `next` edges lead back to it \(`chapter:a` → `chapter:b` → `chapter:c` → `chapter:a`\)/,
  );
});

test("an acyclic edge field admits a chain whose edges name their targets by bare key", () => {
  assert.doesNotThrow(() => emit(chainedAsWritten({ a: ["b"], b: ["linked:c"], c: [] })));
});

test("an edge field declaring acyclic whose target is not its own kind is refused", () => {
  assert.throws(
    () =>
      kind<Noted>({
        name: "outward",
        locus: { kind: "embedded" },
        unitShape: "file",
        leaves: { says: true, rests: true },
        edgeFields: [{ field: "rests", to: [rule], many: true, acyclic: true }],
      }),
    /kind `outward`: edge field `rests` declares `acyclic`, so its one target must be its own kind/,
  );
  assert.throws(
    () => extend<Noted, Noted>(notedBase, { name: "noted-outward", edgeFields: [{ field: "rests", to: [notedBase], many: true, acyclic: true }] }),
    /kind `noted-outward`: edge field `rests` declares `acyclic`, so its one target must be its own kind/,
  );
});

test("a subkind adds an edge field declaring acyclic that refuses its cycle at emit", () => {
  const sub: KindDefinition<Noted> = extend<Noted, Noted>(notedBase, {
    name: "noted-chain",
    edgeFields: [
      {
        field: "rests",
        get to() {
          return [sub] as const;
        },
        many: true,
        acyclic: true,
      },
    ],
  });
  assert.doesNotThrow(() => emit(chained(sub, "rests", { a: ["b"], b: [] })));
  assert.throws(() => emit(chained(sub, "rests", { a: ["b"], b: ["a"] })), /`rests` edges lead back to it/);
});
