/**
 * The block vocabulary: each kind renders its leaves, an invariant records its holders, and
 * a contract is derived from the invariants it rolls up.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import { blocks, harness, input, mentionOf, text } from "../src/index.js";
import { emit } from "../src/emit.js";
import { memory, skill } from "../src/claude-code.js";
import { admitVocabulary, contractOf, direct, invariantContract, invariantOf, orient, steps } from "../src/patterns.js";

const body = (h: ReturnType<typeof harness>, name: string) => emit(h).members.find((m) => m.name === name)!.body;

test("each block renders its words, a procedure's steps numbered in order", () => {
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(orient("about", "# Area\n\nWhat the area is."), direct("ask", "Ask before committing."), ...steps("Run the gate.", "Read its findings.")),
      }),
    ],
    admit: admitVocabulary(memory),
  });
  assert.equal(body(h, "CLAUDE"), "# Area\n\nWhat the area is.\n\nAsk before committing.\n\n1. Run the gate.\n\n2. Read its findings.\n");
});

test("an invariant renders its heading, why, tell and holder; its title heads it where given", () => {
  const titled = invariantOf({
    key: "one-home",
    rule: "One job, one home: extend the existing surface before adding one.",
    title: "One job, one home",
    why: "A second home drifts from the first.",
    tell: "two functions doing one job.",
    holder: { says: "review.", by: ["review"] },
  });
  const bare = invariantOf({ key: "flat", rule: "The tree stays flat", tell: "a nested module.", holder: { says: "nothing yet.", by: ["none"] } });
  const h = harness({ members: [memory({ name: "CLAUDE", prose: blocks(titled.value, bare.value) })], admit: admitVocabulary(memory) });
  assert.equal(
    body(h, "CLAUDE"),
    "# One job, one home\n\nA second home drifts from the first.\n\n**Tell:** two functions doing one job. **Held by:** review.\n\n" +
      "# The tree stays flat\n\n**Tell:** a nested module. **Held by:** nothing yet.\n",
  );
  assert.equal(titled.value.leaves.held, "review");
  assert.equal(bare.value.leaves.held, "none");
});

test("a test or compiler holder is an input the host fingerprints; review and none are not", () => {
  const pin = input(import.meta.url, "./vocabulary.test.js");
  const match = input(import.meta.url, "./emit.test.js");
  const block = invariantOf({
    key: "pinned",
    rule: "Pinned",
    tell: "x.",
    holder: { says: "the pin, the match and review.", by: [{ test: pin }, { compiler: match }, "review"] },
  });
  assert.deepEqual(block.inputs, [pin, match]);
  assert.equal(block.value.leaves.held, "test, compiler, review");
});

test("none stands alone: an invariant cannot be both held and unheld", () => {
  assert.throws(
    () => invariantOf({ key: "both", rule: "Both", tell: "x.", holder: { says: "y.", by: ["review", "none"] } }),
    /invariant `both`: `"none"` says nothing holds it — list it alone/,
  );
});

test("a contract rolls up its invariants' rules, so the summary cannot disagree with them", () => {
  const blocksOf = ["A first rule.", "A second rule."].map((rule, i) =>
    invariantOf({ key: `r${i}`, rule, tell: "x.", holder: { says: "review.", by: ["review"] } }),
  );
  const h = harness({ members: [memory({ name: "CLAUDE", prose: blocks(contractOf("roll-up", blocksOf)) })], admit: admitVocabulary(memory) });
  assert.equal(body(h, "CLAUDE"), "- A first rule.\n- A second rule.\n");
});

test("a citation is a mention in a leaf: its text renders from the target", () => {
  const target = skill({ name: "deploy", description: "Use when deploying.", prose: text`# Deploy` });
  const h = harness({
    members: [target, memory({ name: "CLAUDE", prose: blocks(direct("route", text`Before a deploy, use the \`${mentionOf(target)}\` skill.`)) })],
    admit: admitVocabulary(memory),
  });
  assert.equal(body(h, "CLAUDE"), "Before a deploy, use the `deploy` skill.\n");
});

test("the invariant contract is one advisory clause denying an unheld invariant", () => {
  assert.equal(invariantContract.kind.key, "invariant");
  assert.deepEqual(
    invariantContract.clauses.map((c) => [c.predicate, c.severity]),
    [[{ key: "deny", field: "held", values: ["none"] }, "advisory"]],
  );
});
