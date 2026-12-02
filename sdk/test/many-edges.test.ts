/**
 * A list-valued edge: an embedded kind declares an edge field `many`, its leaf is a list of
 * addresses, each element resolves (or refuses) as a single edge does, the row carries the
 * list as a list, and a render reads the resolved targets in authored order.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import type { ResolvedEmbeddedMemberValue } from "../src/index.js";
import { blocks, embeddedMemberValue, harness, kind, text } from "../src/index.js";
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
