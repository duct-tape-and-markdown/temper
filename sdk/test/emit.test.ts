/**
 * Emit — the six-noun face compiled to the seam's JSON pipe.
 * A harness authored in the face (`harness()`, `kind<T>()`,
 * clause values, `needs`, `file()`/`text`/`blocks()`) emits the declaration rows
 * (the lock's six families) and every projected member's erased payload — kind,
 * name, ordered fields, resolved body. The engine is the sole compiler of every
 * projection and the whole lock; the SDK writes neither.
 */

import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { test } from "node:test";

import {
  allowedChars,
  bash,
  capability,
  blocks,
  clause,
  count,
  degree,
  embeddedMemberValue,
  extent,
  file,
  forbiddenKeys,
  harness,
  include,
  input,
  kind,
  maxLen,
  relocate,
  reachable,
  reachedFrom,
  renderText,
  required,
  rootDefaultContract,
  script,
  telemetry,
  text,
  tool,
} from "../src/index.js";
import * as sdk from "../src/index.js";
import type { LeafSet, ResolvedEmbeddedMemberValue } from "../src/index.js";
import type { Rule, Skill, SupportingDoc } from "../src/claude-code.js";
import { buildTapHookDedupeKey, compileDeclarations } from "../src/declarations.js";
import { emit, loadedLocalModules } from "../src/emit.js";
import { agent, command, hook, mcpServer, memory, rule, settings, skill, supportingDoc as builtinSupportingDoc } from "../src/claude-code.js";
import { SDK_COUNSEL } from "../src/counsel.js";
import { clauseRow } from "./common.js";

/** The members the program authored — every emit also carries the synthesized `temper-sdk` counsel rule. */
function authoredMembers<M extends { readonly name: string }>(members: readonly M[]): M[] {
  return members.filter((member) => member.name !== "temper-sdk");
}

function projectedHarness() {
  return harness({
 members: [
      rule({
        name: "rust",
        paths: ["src/**/*.rs"],
        prose: text`
          # Rust conventions

          Errors via miette/thiserror; clippy clean under -D warnings.
        `,
      }),
      skill({
        name: "coordinate",
        description: "Use when driving a complex task across a team of agents.",
        prose: text`
          # Coordinate

          Drive the team.
        `,
      }),
 ],
 });
}

test("emit compiles the projected members and declarations in one pass", () => {
  const result = emit(projectedHarness());

  assert.deepEqual(
    authoredMembers(result.members).map((m) => `${m.kind}:${m.name}`),
    ["rule:rust", "skill:coordinate"],
  );
  const rust = result.members.find((m) => m.name === "rust")!;
  assert.deepEqual(rust.fields, [["paths", ["src/**/*.rs"]]]);
  assert.equal(rust.body, "# Rust conventions\n\nErrors via miette/thiserror; clippy clean under -D warnings.\n");

  const coordinate = result.members.find((m) => m.name === "coordinate")!;
  assert.deepEqual(coordinate.fields, [
    ["name", "coordinate"],
    ["description", "Use when driving a complex task across a team of agents."],
  ]);

  // The declaration rows cover both kinds.
  assert.deepEqual(
    result.declarations.kinds.map((k) => k.name),
    ["rule", "skill"],
  );

  // The JSON pipe carries the same declarations and members, versioned.
  const seam = JSON.parse(result.seam);
  assert.equal(seam.version, 2);
  assert.deepEqual(
    seam.declarations.kinds.map((k: { name: string }) => k.name),
    ["rule", "skill"],
  );
  assert.deepEqual(
    authoredMembers<{ name: string }>(seam.members).map((m) => m.name),
    ["rust", "coordinate"],
  );
});

test("emit is byte-stable across a double pass", () => {
  const a = emit(projectedHarness());
  const b = emit(projectedHarness());
  assert.equal(a.seam, b.seam);
});

test("the payload's module set excludes node_modules", () => {
  // The engine's preload publishes the run's loaded `file:` URLs under this symbol; a
  // stand-in set plays it here. The workspace package reached through a `node_modules`
  // symlink is judged by its real path, so it stays; the installed one does not.
  const dir = realpathSync(mkdtempSync(join(tmpdir(), "temper-modules-")));
  const key = Symbol.for("@dtmd/temper.loaded-modules");
  const scope = globalThis as Record<symbol, unknown>;
  try {
    const program = join(dir, "harness.ts");
    const installed = join(dir, "node_modules", "pkg", "index.js");
    const workspace = join(dir, "packages", "shared", "index.js");
    const linked = join(dir, "node_modules", "shared");
    mkdirSync(join(dir, "node_modules", "pkg"), { recursive: true });
    mkdirSync(join(dir, "packages", "shared"), { recursive: true });
    for (const path of [program, installed, workspace]) {
      writeFileSync(path, "export {};\n");
    }
    symlinkSync(join(dir, "packages", "shared"), linked, "dir");
    scope[key] = new Set([
      pathToFileURL(program).href,
      pathToFileURL(installed).href,
      pathToFileURL(join(linked, "index.js")).href,
      "node:fs",
    ]);

    assert.deepEqual(loadedLocalModules().sort(), [program, workspace].sort());
    assert.deepEqual(emit(projectedHarness()).declarations.modules, [program, workspace].sort());
  } finally {
    delete scope[key];
    rmSync(dir, { recursive: true, force: true });
  }
});

test("emit reports no modules when no engine preload recorded any", () => {
  assert.deepEqual(emit(projectedHarness()).declarations.modules, []);
});

test("a skill and an agent project the grown frontmatter fields, identity first then authored order", () => {
  // The generic fold already carries any typed field; this pins the newly-typed
  // Skill/Agent surface — a sample of the documented optional keys projects in the
  // author's declared order, byte-faithfully, behind the identity field.
  const h = harness({
    members: [
      skill({
        name: "deploy",
        description: "Deploy the service.",
        when_to_use: "when shipping a release",
        "allowed-tools": ["Bash(git *)"],
        model: "inherit",
        effort: "high",
        context: "fork",
        prose: text`# Deploy`,
      }),
      agent({
        name: "reviewer",
        description: "Review a diff.",
        tools: ["Read", "Grep"],
        model: "haiku",
        permissionMode: "plan",
        maxTurns: 12,
        color: "blue",
        prose: text`# Reviewer`,
      }),
    ],
  });

  const result = emit(h);

  assert.deepEqual(result.members.find((m) => m.name === "deploy")!.fields, [
    ["name", "deploy"],
    ["description", "Deploy the service."],
    ["when_to_use", "when shipping a release"],
    ["allowed-tools", ["Bash(git *)"]],
    ["model", "inherit"],
    ["effort", "high"],
    ["context", "fork"],
  ]);
  assert.deepEqual(result.members.find((m) => m.name === "reviewer")!.fields, [
    ["name", "reviewer"],
    ["description", "Review a diff."],
    ["tools", ["Read", "Grep"]],
    ["model", "haiku"],
    ["permissionMode", "plan"],
    ["maxTurns", 12],
    ["color", "blue"],
  ]);
});

// ---------------------------------------------------------------------------
// Declaration rows — the six families, and the `satisfies`/`mentions` join the roster/
// coverage tiers need.
// ---------------------------------------------------------------------------

function fullHarness() {
  return harness({
 members: [
      rule({
        name: "rust",
        paths: ["src/**/*.rs"],
        needs: [bash("git diff")],
        satisfies: ["dev-standards"],
        prose: text`# Rust

See ${{ address: "dev-standards", display: "dev standards" }}.`,
      }),
 ],
    expect: [
 {
        kind: rule,
        clauses: [
          clause(extent("lines", 300), { severity: "advisory" }),
          clause(required("paths"), { severity: "required" }),
 ],
 },
 ],
    require: {
      "dev-standards": {
        prose: "the harness maintains development standards",
        kind: rule,
 required: true,
        verifier: script("tests/dev-standards.test.ts"),
 },
 },
 });
}

test("compileDeclarations produces all eight families, satisfies and mentions included", () => {
  const declarations = compileDeclarations(fullHarness());

  assert.deepEqual(declarations.kinds, [
 {
      name: "rule",
      provider: undefined,
      base: undefined,
      locus_root: ".",
      locus_glob: ["**/.claude/rules/**/*.md"],
      commitment: undefined,
      format: "yaml-frontmatter",
      unit_shape: "file",
      registration: ["paths-match(paths)", "on-read-beneath"],
      templates: undefined,
      content: undefined,
      shape: undefined,
      // The built-in set declares no leaf-set witness, so the column is the absent one
      // here — spelled, because `deepEqual` compares own keys and the row's key set is
      // as much the contract as its values.
      leaves: undefined,
      collection_address: undefined,
      guidance:
        "a rule reaches context on one of two schedules: with no `paths` frontmatter it loads at launch, beside `CLAUDE.md`; with `paths` it loads the first time Read, Write or Edit touches a matching file, once per session. A subdirectory's own `.claude/rules/` loads with that subdirectory's `CLAUDE.md`, the first time Claude reads a file beneath it. So keep a rule to facts Claude should hold whenever the rule is loaded — concrete enough to verify ('use 2-space indentation', not 'format code properly'). If an entry is a multi-step procedure or only matters occasionally, it belongs in a skill, whose body loads only when invoked, rather than a rule, which loads whole once its scope opens. Prefer path-scoped rules when one convention governs scattered paths; prefer per-directory CLAUDE.md when directory owners maintain their own. Treat rules like code: prune them when behavior drifts, and test a change by watching whether Claude's behavior actually shifts.",
      cite: "https://code.claude.com/docs/en/memory (retrieved 2026-11-25); path-rule load timing observed on Claude Code 2.1.332",
      field_guidance: undefined,
 },
  ]);
  assert.deepEqual(declarations.clauses, [
 {
      ...clauseRow("extent", "advisory"),
      kind: "rule",
      // `deepEqual` compares own keys at every depth, so the nested bound keeps
      // its explicit `min` key — the lowering writes one.
      bound: { min: undefined, max: 300 },
      unit: "lines",
 },
 {
      ...clauseRow("required", "required"),
      kind: "rule",
      field: "paths",
 },
    // The root member's own clauses, past the kind-sorted `expect` rows and carrying no
    // `kind` column — the absence `compose::root_contract_from_rows` reads as "the
    // root's". `fullHarness()` declares no `contract`, so these are the shipped default.
 {
      ...clauseRow("reachable", "advisory"),
      guidance: rootDefaultContract[0]!.guidance,
      cite: rootDefaultContract[0]!.cite,
 },
 {
      ...clauseRow("fresh", "advisory"),
      guidance: rootDefaultContract[1]!.guidance,
      cite: rootDefaultContract[1]!.cite,
 },
 {
      ...clauseRow("locus-declared", "advisory"),
      guidance: rootDefaultContract[2]!.guidance,
      cite: rootDefaultContract[2]!.cite,
 },
 {
      ...clauseRow("engine-matches", "advisory"),
      guidance: rootDefaultContract[3]!.guidance,
      cite: rootDefaultContract[3]!.cite,
 },
 {
      ...clauseRow("resolves", "required"),
      guidance: rootDefaultContract[4]!.guidance,
      cite: rootDefaultContract[4]!.cite,
 },
 {
      ...clauseRow("import-backed", "advisory"),
      guidance: rootDefaultContract[5]!.guidance,
      cite: rootDefaultContract[5]!.cite,
 },
 {
      ...clauseRow("listing", "advisory"),
      field: "description+when_to_use",
      guidance: rootDefaultContract[6]!.guidance,
      cite: rootDefaultContract[6]!.cite,
      fields: ["description", "when_to_use"],
      gate: "disable-model-invocation",
      bound: { min: undefined, max: 8000, entry: 1536 },
      values: ["skill", "command"],
 },
 {
   ...clauseRow("when", "advisory"),
   guidance: rootDefaultContract[7]!.guidance,
   cite: rootDefaultContract[7]!.cite,
   values: ["on-demand"],
   guard_predicate: "loads",
   body: [
     {
       ...clauseRow("extent", "advisory"),
       guidance: rootDefaultContract[7]!.when_body![0]!.guidance,
       cite: rootDefaultContract[7]!.when_body![0]!.cite,
       bound: { min: undefined, max: 40000 },
       unit: "characters",
     },
   ],
 },
  ]);
  assert.deepEqual(declarations.requirements, [
 {
      name: "dev-standards",
      kind: "rule",
 required: true,
      clauses: [],
      verifier: { species: "script", path: "tests/dev-standards.test.ts" },
      prose: "the harness maintains development standards",
 },
  ]);
  // The `rule` marker is the harness's one `expect` binding declaring a contract; the
  // root takes none, because `fullHarness()` declares no `contract` of its own.
  assert.deepEqual(declarations.assembly, [
 { fact: "mode", value: "warn" },
 { fact: "contract", from: "rule" },
  ]);
  assert.deepEqual(declarations.satisfies, [{ member: "rule:rust", requirement: "dev-standards" }]);
  assert.deepEqual(declarations.mentions, [{ member: "rule:rust", target: "dev-standards" }]);
  // No member declares a composed-prose include in this harness.
  assert.deepEqual(declarations.includes, []);
  // No member declares a blocks()-composed embedded member in this harness; the one
  // nested member is the declared requirement, the root's.
  assert.deepEqual(declarations.nested_members, [
    { host: "root", kind: "requirement", key: "dev-standards", leaves: {}, collections: {} },
  ]);
});

test("compileDeclarations emits no uncoined `authority` fact, and the root member's declared mode round-trips", () => {
  // The hardcoded `{ fact: "authority", value: "shared" }` the corpus never coined
  // (MODE-ROOT-MEMBER-FIELD) is retired — the root member's own declared `mode`
 // field is the sole source of this row now.
  const defaulted = compileDeclarations(fullHarness());
  assert.ok(
    !defaulted.assembly.some((fact) => fact.fact === "authority"),
    "no uncoined `authority` fact is emitted",
  );
  assert.deepEqual(
    defaulted.assembly.find((fact) => fact.fact === "mode"),
    { fact: "mode", value: "warn" },
  );

  const blocked = harness({ ...fullHarness(), mode: "block" });
  assert.deepEqual(
    compileDeclarations(blocked).assembly.find((fact) => fact.fact === "mode"),
    { fact: "mode", value: "block" },
  );
});

test("a kind's and a member's own enforcement modes lower to `mode` rows beneath the root's", () => {
  const guarded = relocate(rule, { mode: "block" });
  const declared = harness({
    members: [
      skill({ name: "deploy", description: "Deploy the app.", mode: "note", prose: text`Run it.` }),
      guarded({ name: "safety", prose: text`Be safe.` }),
    ],
  });
  assert.deepEqual(
    compileDeclarations(declared).assembly.filter((fact) => fact.fact === "mode"),
    [
      { fact: "mode", value: "warn" },
      { fact: "mode", value: "block", from: "rule" },
      { fact: "mode", value: "note", member: "skill:deploy" },
    ],
  );
  // The framework key never projects as a typed field.
  assert.ok(!declared.members.some((member) => member.fields.some(([key]) => key === "mode")));
});

test("the declared-contract marker rides every `expect` binding and an authored root contract, and omits itself where the author declared none", () => {
  // Decision 0072's whole mechanism at the writer. An authored empty clause array writes
  // no clause row — identical to a kind the program never bound — so declaredness needs a
  // fact of its own, and this is where it is written.
  const empties = harness({
 members: [],
    expect: [
      { kind: skill, clauses: [] },
      { kind: rule, clauses: [] },
 ],
    contract: [],
 });
  const marked = compileDeclarations(empties);
  assert.deepEqual(
    marked.clauses,
 [],
    "an authored empty contract writes no clause row, per kind or at the root",
 );
  // Kind-sorted like `expect`'s own clause rows, then the root's — `from` absent, that
  // absence being what makes the marker the root's.
  assert.deepEqual(marked.assembly, [
 { fact: "mode", value: "warn" },
 { fact: "contract", from: "rule" },
 { fact: "contract", from: "skill" },
 { fact: "contract" },
  ]);

  // A non-empty authored contract is marked too: the marker states declaredness, never
  // emptiness, so the read side never has to join it against a row count.
  const populated = harness({
 members: [],
    expect: [{ kind: rule, clauses: [clause(required("paths"), { severity: "required" })] }],
    contract: [clause(reachable(), { severity: "advisory" })],
 });
  assert.deepEqual(compileDeclarations(populated).assembly, [
 { fact: "mode", value: "warn" },
 { fact: "contract", from: "rule" },
 { fact: "contract" },
  ]);

  // And the undeclared root omits the marker, which is what leaves `rootDefaultContract`
  // — composed into `harness()`'s own `contract` field — reading as the default it is
  // rather than as an authored copy of it.
  const undeclaredRoot = compileDeclarations(harness({ members: [], expect: [] }));
  assert.deepEqual(undeclaredRoot.assembly, [{ fact: "mode", value: "warn" }]);
  assert.ok(
    undeclaredRoot.clauses.length > 0,
    "the shipped root default's clause rows still land — only the marker is withheld",
 );
  assert.ok(
    undeclaredRoot.clauses.every((row) => row.kind === undefined),
    "and every one of them is the root's",
 );
});

test("clauseRow serializes a node-scope predicate's own argument onto the row", () => {
  // A kind's own `expect` clause carries its predicate's bound/charset/keys/values
  // argument, not identity+severity alone — the row a floor Contract must be
 // reconstructable from.
 const h = harness({
    members: [],
    expect: [
 {
        kind: rule,
        clauses: [
          clause(maxLen("name", 64), { severity: "required" }),
          clause(forbiddenKeys(["globs", "alwaysApply"]), { severity: "required" }),
          clause(allowedChars("name", { ranges: ["a-z"], chars: "-" }), { severity: "required" }),
 ],
 },
 ],
 });

  // The kind's own rows: every `harness()` also lowers the root default's kind-less
  // row, which carries no node-scope argument and is not what this case pins.
  const declarations = compileDeclarations(h).clauses.filter((c) => c.kind === "rule");
  assert.deepEqual(
    declarations.map((c) => c.bound),
    [{ min: undefined, max: 64 }, undefined, undefined],
  );
  assert.deepEqual(
    declarations.map((c) => c.keys),
    [undefined, ["globs", "alwaysApply"], undefined],
  );
  assert.deepEqual(
    declarations.map((c) => c.charset),
    [undefined, undefined, { ranges: ["a-z"], chars: "-" }],
  );
});

test("the root member's contract lowers to kind-less top-level rows, defaulted and authored", () => {
  // The root's clauses are the third source of a clause row, and the `kind` column's
  // absence is their whole discriminator: at the top level it names the root member,
  // and the engine's `compose::root_contract_from_rows` filters on exactly that.

  // Defaulted — `harness()` takes no `contract`, so the shipped `rootDefaultContract`
  // rides every program that never mentions it. This is what puts the root's rows in
  // the embedded built-in lock, so the stranger gate reads the same contract an
  // emitted harness does.
  const defaulted = compileDeclarations(harness({ members: [] })).clauses;
  assert.deepEqual(defaulted, [
    {
      ...clauseRow("reachable", "advisory"),
      guidance: rootDefaultContract[0]!.guidance,
      cite: rootDefaultContract[0]!.cite,
    },
    {
      ...clauseRow("fresh", "advisory"),
      guidance: rootDefaultContract[1]!.guidance,
      cite: rootDefaultContract[1]!.cite,
    },
    {
      ...clauseRow("locus-declared", "advisory"),
      guidance: rootDefaultContract[2]!.guidance,
      cite: rootDefaultContract[2]!.cite,
    },
    {
      ...clauseRow("engine-matches", "advisory"),
      guidance: rootDefaultContract[3]!.guidance,
      cite: rootDefaultContract[3]!.cite,
    },
    {
      ...clauseRow("resolves", "required"),
      guidance: rootDefaultContract[4]!.guidance,
      cite: rootDefaultContract[4]!.cite,
    },
    {
      ...clauseRow("import-backed", "advisory"),
      guidance: rootDefaultContract[5]!.guidance,
      cite: rootDefaultContract[5]!.cite,
    },
    {
      ...clauseRow("listing", "advisory"),
      field: "description+when_to_use",
      guidance: rootDefaultContract[6]!.guidance,
      cite: rootDefaultContract[6]!.cite,
      fields: ["description", "when_to_use"],
      gate: "disable-model-invocation",
      bound: { min: undefined, max: 8000, entry: 1536 },
      values: ["skill", "command"],
    },
    {
      ...clauseRow("when", "advisory"),
      guidance: rootDefaultContract[7]!.guidance,
      cite: rootDefaultContract[7]!.cite,
      values: ["on-demand"],
      guard_predicate: "loads",
      body: [
        {
          ...clauseRow("extent", "advisory"),
          guidance: rootDefaultContract[7]!.when_body![0]!.guidance,
          cite: rootDefaultContract[7]!.when_body![0]!.cite,
          bound: { min: undefined, max: 40000 },
          unit: "characters",
        },
      ],
    },
  ]);
  assert.equal(defaulted.length, rootDefaultContract.length);

  // Authored — override is composing the array, never a merge: the declared clauses are
  // the root's whole contract, and the default's `reachable` row is simply gone.
  const authored = compileDeclarations(
    harness({
      members: [],
      contract: [clause(count({ min: 1 }), { severity: "required" })],
    }),
  ).clauses;
  assert.deepEqual(authored, [
    { ...clauseRow("count", "required"), count: { min: 1, max: Number.MAX_SAFE_INTEGER } },
  ]);
  assert.ok(
    !authored.some((row) =>
      ["reachable", "fresh", "locus-declared"].includes(row.predicate),
    ),
    "an authored root contract replaces the default wholesale",
  );

  // A requirement's nested clauses are kind-less too, and stay nested — the second home
  // of the absent `kind` column, told apart by nesting rather than by a second column.
  const withRequirement = compileDeclarations(
    harness({
      members: [],
      require: {
        "dev-standards": { prose: "the harness maintains development standards", kind: rule },
      },
      contract: [clause(count({ min: 1 }), { severity: "required" })],
    }),
  );
  assert.deepEqual(
    withRequirement.clauses.map((row) => row.predicate),
    ["count"],
    "a requirement's own clauses never surface as top-level rows",
  );
  assert.deepEqual(withRequirement.requirements[0]!.clauses, []);
});

test("a degree clause's filter lands the row's field column, sorted and `+`-joined", () => {
  // A `degree` clause names no field, so the `field` column — what emit stamps the
  // label from — carries the by-incidence filter instead: the one argument that tells
  // two bounds on one kind apart. Sorted, so two spellings of one set are one address;
  // an unfiltered bound adds nothing, being the kind's single whole-incidence bound.
  const h = harness({
    members: [],
    expect: [
      {
        kind: rule,
        clauses: [
          clause(degree({ outgoing: { max: 1 }, fields: ["writes", "clobbers"] }), {
            severity: "required",
          }),
          clause(degree({ outgoing: { max: 1 }, fields: ["reads"] }), { severity: "required" }),
          clause(degree({ incoming: { min: 1 } }), { severity: "advisory" }),
        ],
      },
    ],
  });

  // The kind's own rows, as above: the root default's kind-less row declares no filter.
  const declarations = compileDeclarations(h).clauses.filter((c) => c.kind === "rule");
  assert.deepEqual(
    declarations.map((c) => c.field),
    ["clobbers+writes", "reads", undefined],
  );
  // The synthesis is the label's alone: the `fields` column the engine rebuilds the
  // predicate from keeps the authored order, unsorted.
  assert.deepEqual(
    declarations.map((c) => c.fields),
    [["writes", "clobbers"], ["reads"], undefined],
  );
});

test("a reached-from clause lowers to a row carrying its roots, its via set, and its own address", () => {
  // The predicate the engine judges, spelled from the one surface an adopter imports:
  // the roots land `membership`'s `target` column, the via set `degree`'s shared
  // `fields` column, and the `field` column — what emit stamps the label from — carries
  // the identity the clause has no field to supply.
  const h = harness({
    members: [],
    expect: [
      {
        kind: rule,
        clauses: [
          clause(reachedFrom("entrypoint"), { severity: "advisory" }),
          clause(reachedFrom("entrypoint", ["routes_to"]), { severity: "advisory" }),
        ],
      },
    ],
  });

  const declarations = compileDeclarations(h).clauses.filter((c) => c.kind === "rule");
  assert.deepEqual(
    declarations.map((c) => c.predicate),
    ["reached-from", "reached-from"],
 );
  assert.deepEqual(
    declarations.map((c) => c.target),
    ["entrypoint", "entrypoint"],
 );
  assert.deepEqual(
    declarations.map((c) => c.fields),
    [undefined, ["routes_to"]],
 );
  // Two clauses off one roots requirement, two addresses: the unfiltered closure is the
  // roots name alone, the filtered one qualifies it by the arcs it walks. Folding them
  // onto one label is the malformed lock admissibility refuses.
  assert.deepEqual(
    declarations.map((c) => c.field),
    ["entrypoint", "entrypoint.routes_to"],
 );
});

test("the JSON pipe carries the declaration rows under `declarations` and the pinned version", () => {
  const seam = JSON.parse(emit(fullHarness()).seam);
  assert.equal(seam.version, 2);
  assert.deepEqual(seam.declarations.satisfies, [{ member: "rule:rust", requirement: "dev-standards" }]);
  assert.deepEqual(seam.declarations.mentions, [{ member: "rule:rust", target: "dev-standards" }]);
});

test("a member with no satisfies claim contributes no row", () => {
  const h = harness({ members: [rule({ name: "rust", prose: text`# Rust` })] });
  assert.deepEqual(compileDeclarations(h).satisfies, []);
});

test("a member with no mentions in its prose contributes no mention row", () => {
  const h = harness({ members: [rule({ name: "rust", prose: text`# Rust` })] });
  assert.deepEqual(compileDeclarations(h).mentions, []);
});

test("a composed-prose include contributes an include row with the module-resolved target path", () => {
  const moduleUrl = pathToFileURL("/repo/.temper/rules/rust.ts").href;
  const h = harness({
    members: [
      rule({ name: "rust", prose: text`Intro.\n${include(moduleUrl, "./fragment.md")}\nOutro.` }),
    ],
  });
  assert.deepEqual(compileDeclarations(h).includes, [
    { member: "rule:rust", source_path: "/repo/.temper/rules/fragment.md" },
  ]);
});

test("a declared input contributes an input row with the module-resolved path, moving no byte", () => {
  const moduleUrl = pathToFileURL("/repo/.temper/rules/rust.ts").href;
  const body = text`
    # Rust conventions

    Errors via miette/thiserror.
  `;
  const inputs = [input(moduleUrl, "./schema.json")];
  const declaring = harness({
    members: [rule({ name: "rust", paths: ["src/**/*.rs"], prose: body, inputs })],
  });

  assert.deepEqual(compileDeclarations(declaring).inputs, [
    { member: "rule:rust", source_path: "/repo/.temper/rules/schema.json" },
  ]);

  // An input is fingerprinted, never spliced: the member it rides projects exactly as
  // the same member without it, fields and body alike, and `inputs` never reaches the
  // frontmatter as a typed field.
  const bare = harness({ members: [rule({ name: "rust", paths: ["src/**/*.rs"], prose: body })] });
  const [withInput] = emit(declaring).members;
  const [without] = emit(bare).members;
  assert.deepEqual(withInput!.fields, without!.fields);
  assert.equal(withInput!.body, without!.body);
  assert.deepEqual(compileDeclarations(bare).inputs, []);
});

test("an include leaves its slot in the rendered body for the engine to splice, mentions still resolving", () => {
  const prose = text`Intro. ${{ address: "rule:a", display: "a" }} ${include("file:///m.ts", "./f.md")} tail.`;
  // The mention becomes its display; the include stays a U+0001 slot the engine fills.
  assert.equal(renderText(prose), "Intro. a " + "\u0001" + " tail.");
  assert.equal(prose.includes.length, 1);
  assert.equal(prose.mentions.length, 1);
});

test("mention rows are member-then-target sorted regardless of authoring order", () => {
  const h = harness({
    members: [
      rule({
        name: "b",
        prose: text`See ${{ address: "rule:a", display: "a" }} and ${{ address: "rule:c", display: "c" }}.`,
      }),
      rule({ name: "a", prose: text`See ${{ address: "rule:b", display: "b" }}.` }),
      rule({ name: "c", prose: text`# C` }),
    ],
  });
  assert.deepEqual(compileDeclarations(h).mentions, [
    { member: "rule:a", target: "rule:b" },
    { member: "rule:b", target: "rule:a" },
    { member: "rule:b", target: "rule:c" },
  ]);
});

test("satisfies rows are member-then-requirement sorted regardless of authoring order", () => {
 const h = harness({
 members: [
      rule({ name: "b", prose: text`# B`, satisfies: ["y", "x"] }),
      rule({ name: "a", prose: text`# A`, satisfies: ["z"] }),
 ],
    require: {
      x: { prose: "x" },
      y: { prose: "y" },
      z: { prose: "z" },
 },
 });
  assert.deepEqual(compileDeclarations(h).satisfies, [
    { member: "rule:a", requirement: "z" },
    { member: "rule:b", requirement: "x" },
    { member: "rule:b", requirement: "y" },
  ]);
});

test("needs derive the permission union, deduped and sorted, never authored twice", () => {
  const twoNeeds = harness({
 members: [
      rule({ name: "a", needs: [bash("git status"), bash("git diff")], prose: text`# A` }),
      rule({ name: "b", needs: [bash("git diff")], prose: text`# B` }),
 ],
 });
  const result = emit(twoNeeds);
  assert.deepEqual(result.permissions, { allow: ["Bash(git diff)", "Bash(git status)"], ask: [] });
});

test("an ask need derives the settings permissions.ask list beside allow, deduped and sorted", () => {
  const fenced = harness({
    members: [
      rule({
        name: "a",
        needs: [capability("Edit(/src/**)", { list: "ask" }), bash("git diff"), capability("Edit(/docs/**)", { list: "ask" })],
        prose: text`# A`,
      }),
      rule({ name: "b", needs: [capability("Edit(/src/**)", { list: "ask" })], prose: text`# B` }),
    ],
  });
  assert.deepEqual(emit(fenced).permissions, { allow: ["Bash(git diff)"], ask: ["Edit(/docs/**)", "Edit(/src/**)"] });
});

test("a settings permissions allow that is not an array refuses the derived permission join", () => {
  // `permissions` is an open record, so a string `allow` type-checks; joining into it
  // would replace the author's value with the derived list and no finding naming it.
  const h = harness({
    members: [
      rule({ name: "a", needs: [bash("git diff")], prose: text`# A` }),
      settings({ name: "settings", permissions: { allow: "Bash(git status)", deny: ["Read(.env)"] } }),
    ],
  });
  assert.throws(() => emit(h), /settings `settings`: `permissions\.allow` is authored as a string, not an array/);

  // A well-formed authored list still joins: its entries and order kept, the derived
  // entry it lacks appended, every other key as authored.
  const joins = harness({
    members: [
      rule({ name: "a", needs: [bash("git diff")], prose: text`# A` }),
      settings({ name: "settings", permissions: { allow: ["Bash(git status)"], deny: ["Read(.env)"] } }),
    ],
  });
  assert.deepEqual(emit(joins).members.find((m) => m.kind === "settings")?.fields, [
    ["permissions", { allow: ["Bash(git status)", "Bash(git diff)"], deny: ["Read(.env)"] }],
  ]);
});

test("a settings permissions value that is not an object refuses the derived permission join", () => {
  const h = harness({
    members: [
      rule({ name: "a", needs: [capability("Edit(/src/**)", { list: "ask" })], prose: text`# A` }),
      settings({ name: "settings", permissions: ["Bash(git status)"] as unknown as Record<string, unknown> }),
    ],
  });
  assert.throws(() => emit(h), /settings `settings`: `permissions` is authored as an array, not an object/);
});

test("a settings permissions authored as undefined joins the derived permission lists as absent", () => {
  const h = harness({
    members: [
      rule({ name: "a", needs: [bash("git diff")], prose: text`# A` }),
      settings({ name: "settings", permissions: undefined }),
    ],
  });
  assert.deepEqual(emit(h).members.find((m) => m.kind === "settings")?.fields, [["permissions", { allow: ["Bash(git diff)"] }]]);
});

// ---------------------------------------------------------------------------
// Kinds in play — an embedded kind takes a locus-optional kind-fact row only when it
// declares something of its own for one to carry: `guidance`/`cite` (decision 0045) or a
// leaf set (decision 0053). Either way it takes no standalone projection, since its
// members reach the corpus through their host alone.
// ---------------------------------------------------------------------------

/** An embedded-locus kind, built via `kind()` directly — host-free, as every embedded kind is. */
function embeddedKind<T extends object>(name: string) {
  return kind<T>({
    name,
    locus: { kind: "embedded" },
    unitShape: "file",
  });
}

/**
 * The `decision` embedded kind the `blocks()` cases nest under a `memory` host, plus the
 * admission each harness declares to let it compose one (`emit` refuses a value the
 * corpus never admitted over the host kind).
 */
const memoryDecision = embeddedKind<Record<never, never>>("decision");
const admitDecision = { host: memory, admits: [memoryDecision] };

test("an embedded member absent guidance/cite neither projects nor takes a kind-fact row", () => {
  const decisionBlock = embeddedKind<Record<never, never>>("decision-block");
  const mixed = harness({
 members: [
      rule({ name: "rust", prose: text`# Rust` }),
      decisionBlock({ name: "surface-authority" }),
 ],
 });
  const result = emit(mixed);
  // Only the rule projects — the embedded kind lives inside a host document.
  assert.deepEqual(authoredMembers(result.members).map((m) => m.name), ["rust"]);
  // The declaration kinds carry the rule, never the embedded kind (residue inherits through the host).
  assert.deepEqual(result.declarations.kinds.map((k) => k.name), ["rule"]);
});

test("an embedded kind declaring guidance/cite takes a locus-absent kind-fact row, but still no standalone projection", () => {
  const decisionWithGuidance = kind<Record<never, never>>({
    name: "decision-with-guidance",
    locus: { kind: "embedded" },
    unitShape: "file",
    guidance: "State the decision's rationale, not just its verdict.",
    cite: "https://example.com/decisions (retrieved 2026-07-24)",
  });
  const mixed = harness({
    members: [
      rule({ name: "rust", prose: text`# Rust` }),
      decisionWithGuidance({ name: "surface-authority" }),
    ],
  });
  const result = emit(mixed);
  // Its guidance/cite ride a lock row now, but the kind still owns no unit of its own —
  // no standalone projection joins the rule's.
  assert.deepEqual(authoredMembers(result.members).map((m) => m.name), ["rust"]);
  const row = result.declarations.kinds.find((k) => k.name === "decision-with-guidance");
  assert.ok(row, "an embedded kind carrying guidance/cite takes a kind-fact row");
  assert.equal(row?.locus_root, undefined);
  assert.equal(row?.locus_glob, undefined);
  assert.equal(row?.commitment, undefined);
  assert.equal(row?.guidance, "State the decision's rationale, not just its verdict.");
  assert.equal(row?.cite, "https://example.com/decisions (retrieved 2026-07-24)");
});

/**
 * An embedded `decision`'s typed surface — the leaves a block of it carries. Declared
 * out of alphabetical order on purpose: the lowered set is the author's order, never a
 * sorted one.
 */
interface DecisionLeaves {
  readonly verdict: string;
  readonly rationale?: string;
}

test("an embedded kind declaring only a leaf set takes a fact row carrying it in declaration order", () => {
  const decision = kind<DecisionLeaves>({
    name: "decision-with-leaves",
    locus: { kind: "embedded" },
    unitShape: "file",
    leaves: { verdict: true, rationale: true },
  });
  // No member of the kind is in this surface — the adopter's actual moment (decision
  // 0053). The kind is in play through the admission alone, and the leaf set is the only
  // thing it declares of its own: an embedded kind declaring nothing takes no row at all,
  // so without this the column would never reach the lock for the very kinds it exists to
  // teach.
  const declarations = compileDeclarations(
    harness({
      members: [rule({ name: "rust", prose: text`# Rust` })],
      admit: [{ host: rule, admits: [decision] }],
    }),
  );

  const row = declarations.kinds.find((k) => k.name === "decision-with-leaves");
  assert.ok(row, "an embedded kind carrying only a leaf set takes a kind-fact row");
  assert.deepEqual(row?.leaves, ["verdict", "rationale"]);
  // It still owns no unit: the row carries no locus pair, and the kind reaches a host's
  // body through that host's `templates` column as it always did.
  assert.equal(row?.locus_root, undefined);
  assert.deepEqual(declarations.kinds.find((k) => k.name === "rule")!.templates, [
    { kind: "decision-with-leaves" },
  ]);

  // A kind declaring no witness carries no column — and absent on the wire too, so a
  // lock written before the column existed re-reads byte-identically.
  const ruleRow = declarations.kinds.find((k) => k.name === "rule")!;
  assert.equal(ruleRow.leaves, undefined);
  assert.ok(!("leaves" in JSON.parse(JSON.stringify(ruleRow))), "an absent column reaches no wire key");
});

test("a leaf-set witness is exhaustive over the kind's surface — a partial one is a compile error", () => {
  const whole: LeafSet<DecisionLeaves> = { verdict: true, rationale: true };
  // @ts-expect-error a witness omitting one key of the surface does not type-check: the
  // record's stripped optionality is what makes a partial set *unwritable* rather than
  // merely discouraged, which is what keeps it off decision 0053's rejected list (a
  // free-hand leaf schema — a second place to be wrong about the member type).
  const partial: LeafSet<DecisionLeaves> = { verdict: true };
  // Nothing at runtime tells the two apart — the refusal is `tsc`'s alone, and this
  // suite's `tsc -p` pass is where it is held.
  assert.deepEqual(Object.keys(whole), ["verdict", "rationale"]);
  assert.deepEqual(Object.keys(partial), ["verdict"]);
});

test("a host kind's fact row carries the embedded kinds the corpus admits over it as templates", () => {
  const decisionBlock = embeddedKind<Record<never, never>>("decision");
  const mixed = harness({
    members: [rule({ name: "rust", prose: text`# Rust` }), decisionBlock({ name: "surface-authority" })],
    admit: [{ host: rule, admits: [decisionBlock] }],
 });
  const declarations = compileDeclarations(mixed);
  const ruleRow = declarations.kinds.find((k) => k.name === "rule")!;
  assert.deepEqual(ruleRow.templates, [{ kind: "decision" }]);
  // The same kind, admitted nowhere else, leaves every other host's column absent.
  assert.equal(declarations.kinds.find((k) => k.name === "memory")?.templates, undefined);
});

/**
 * A nested-file `supporting-doc` kind — the child a host templates at a path pattern. It
 * governs no glob of its own: the pattern is its host's declared fact, so it can never
 * contend with the host's own locus for a document's position.
 */
const supportingDoc = kind<Record<never, never>>({
  name: "supporting-doc",
  locus: { kind: "nested-file" },
  unitShape: "file",
});

/** A `guide` host declaring one file-child layer: `supporting-doc` units at `*.md`,
 * relative to the host's own unit. */
const guide = kind<Record<never, never>>({
  name: "guide",
  locus: { kind: "at", root: ".claude/guides", glob: "*/GUIDE.md" },
  format: "yaml-frontmatter",
  unitShape: "directory",
  identityField: "name",
  registration: [{ via: "always" }],
  templates: [{ kind: supportingDoc, path: "*.md" }],
});

/** A local-locus kind: its members' documents are per-machine and uncommitted, so the
 * kind is all the program declares of it. Layout content is the class's fence — the
 * document is the governed source the engine reads at check. */
const dial = kind<Record<never, never>>({
  name: "dial",
  locus: { kind: "at", root: ".claude/local", glob: "*.md", commitment: "local" },
  unitShape: "file",
  registration: [{ via: "always" }],
  content: { regions: [{ region: "prose" }] },
});

test("a local locus's commitment class reaches the kind's fact row", () => {
  // The program declares the kind and no member of it: a local member's document is the
  // machine's, never the program's to compose.
  const result = emit(harness({ members: [rule({ name: "rust", prose: text`# Rust` })], expect: [{ kind: dial, clauses: [] }] }));

  const row = result.declarations.kinds.find((k) => k.name === "dial")!;
  assert.equal(row.commitment, "local");
  assert.equal(row.locus_root, ".claude/local");

  // The committed class has no label of its own — it is the absent column, so every
  // kind that declares nothing keeps a byte-identical row.
  const committed = result.declarations.kinds.find((k) => k.name === "rule");
  assert.equal(committed?.commitment, undefined);
});

test("a host's file child emits at its host's unit joined with the template's pattern", () => {
  const gate = guide({ name: "operate-the-gate" });
  const result = emit(
    harness({ members: [gate, supportingDoc({ name: "checklist", host: gate, prose: text`# Checklist` })] }),
  );

  // The child owns a file — its path composed from the host's unit and the `*.md` pattern
  // the host declares, never a glob of its own.
  const child = result.members.find((m) => m.kind === "supporting-doc")!;
  assert.equal(child.host, "guide:operate-the-gate");
  assert.equal(child.body, "# Checklist");

  // The child kind takes a fact row (the engine places its file off one) carrying no
  // locus pair, and no locus it could share with its `guide` host.
  const childRow = result.declarations.kinds.find((k) => k.name === "supporting-doc")!;
  assert.equal(childRow.locus_root, undefined);
  assert.equal(childRow.locus_glob, undefined);
  assert.deepEqual(
    result.declarations.kinds.find((k) => k.name === "guide")!.templates,
    [{ kind: "supporting-doc", path: "*.md" }],
  );
});

/**
 * An embedded kind whose `home` field is an edge to a `supporting-doc` file child, its
 * render spelling the reference off the derived target facts alone — so what the member
 * table keyed the child under is readable as bytes.
 */
function homeCitationKind() {
  return kind<object>(
    {
      name: "home-citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "home", to: [builtinSupportingDoc] }],
    },
    { render: (value) => `See [${value.targets.home.name}](${value.targets.home.path}) at \`${value.targets.home.address}\`.` },
  );
}

test("two hosts each carrying a same-named file child project both, each at its host-qualified address", () => {
  // The inbox reproduction: a file child's identity *is* its `<host-address>/<kind>/<key>`
  // address, so `home` under `alpha` and `home` under `beta` are two members — never one
  // `supporting-doc:home` twice, the collision a corpus-wide keying raised for a corpus
  // that is perfectly well-formed.
  const alpha = guide({ name: "alpha" });
  const beta = guide({ name: "beta" });
  const homeCitation = homeCitationKind();
  const result = emit(
    harness({
      members: [
        alpha,
        beta,
        supportingDoc({ name: "home", host: alpha, prose: text`# Alpha's home` }),
        supportingDoc({ name: "home", host: beta, prose: text`# Beta's home` }),
        memory({
          name: "CLAUDE",
          prose: blocks(
            embeddedMemberValue({
              kind: homeCitation,
              key: "the-home",
              leaves: { home: "guide:beta/supporting-doc/home" },
            }),
          ),
        }),
      ],
      admit: [{ host: memory, admits: [homeCitation] }],
    }),
  );

  // Both children project, each under its own host's unit — neither claims the other's.
  const children = result.members.filter((m) => m.kind === "supporting-doc");
  assert.deepEqual(
    children.map((child) => [child.host, child.body]),
    [
      ["guide:alpha", "# Alpha's home"],
      ["guide:beta", "# Beta's home"],
    ],
  );

  // And each is reachable in the member table at its host-qualified address: the edge
  // above resolves only because the table keyed beta's child under this exact string, and
  // the rendered reference is that address verbatim, pointing at beta's file.
  assert.equal(
    result.members.find((m) => m.name === "CLAUDE")!.body,
    "See [home](.claude/guides/beta/home.md) at `guide:beta/supporting-doc/home`.\n",
  );
});

test("a nested file child names its host, and every other locus names none", () => {
  const gate = guide({ name: "operate-the-gate" });
  assert.throws(
    () => supportingDoc({ name: "checklist" }),
    /composes from its host's unit, so it names the `host` member/,
  );
  assert.throws(() => rule({ name: "rust", host: gate, prose: text`# Rust` }), /its path composes from nobody/);
});

test("a kind's declared file-child template reaches its fact row with no admission in play", () => {
  const h = harness({ members: [guide({ name: "operate-the-gate" })] });
  const guideRow = compileDeclarations(h).kinds.find((k) => k.name === "guide")!;

  // The template is a kind-side fact: no `admit` declaration exists, and a file child
  // could not be admitted anyway — admission is over an embedded body.
  assert.deepEqual(guideRow.templates, [{ kind: "supporting-doc", path: "*.md" }]);
});

test("an admission joins the host's file layer, overriding only the embedded grain", () => {
  const richDoc = embeddedKind<Record<never, never>>("rich-doc");
  const h = harness({
    members: [guide({ name: "operate-the-gate" })],
    admit: [{ host: guide, admits: [richDoc] }],
 });
  const guideRow = compileDeclarations(h).kinds.find((k) => k.name === "guide")!;

  // The admission names a child kind but no path, so it speaks only for the embedded
  // grain. The host's declared `supporting-doc` file layer is a path-carrying template —
  // the host's own fact — and stands, joined with the admitted embedded row rather than
  // wiped by it.
  assert.deepEqual(guideRow.templates, [
    { kind: "supporting-doc", path: "*.md" },
    { kind: "rich-doc" },
  ]);
});

test("a built-in kind's composed body admits a corpus-declared embedded kind", () => {
  // The built-in `skill` names no child kind — admission is the adopting corpus's
  // declaration, so a locally-declared embedded kind composes a shipped kind's body.
  const rubric = embeddedKind<Record<never, never>>("rubric");
  const h = harness({
    members: [
      skill({
        name: "operate-the-gate",
        description: "Use when operating the gate.",
        prose: blocks(
          embeddedMemberValue({ kind: rubric, key: "green-bar", leaves: { check: "every gate passes" } }),
        ),
      }),
    ],
    admit: [{ host: skill, admits: [rubric] }],
 });
  const result = emit(h);
  const member = result.members.find((m) => m.name === "operate-the-gate")!;
  assert.equal(member.body, '```member.rubric green-bar\ncheck = "every gate passes"\n```\n');
  // `skill` ships a `supporting-doc` file layer; admitting `rubric` joins the embedded
  // grain onto it rather than wiping the shipped file layer.
  assert.deepEqual(compileDeclarations(h).kinds.find((k) => k.name === "skill")!.templates, [
    { kind: "supporting-doc", path: "*.md" },
    { kind: "rubric" },
  ]);
  assert.deepEqual(result.declarations.nested_members, [
    {
      host: "skill:operate-the-gate",
      kind: "rubric",
      key: "green-bar",
      leaves: { check: "every gate passes" },
      collections: {},
      rendered_lines: 3,
      rendered_chars: 58,
    },
  ]);
});

test("a kind's declared layout lowers into its content row; a file-content kind omits it", () => {
  // A `layout`-content kind exercising all three primitives: an importing prose region,
  // a field section filling a named slot, and a member collection of a named kind.
  const specDoc = kind<{ intent?: string }>({
    name: "spec",
    locus: { kind: "at", root: "specs", glob: "*.md" },
    unitShape: "file",
    registration: [{ via: "always" }],
    content: {
      regions: [
        { region: "prose", import: "specs/intent.md" },
        { region: "field", slot: "intent" },
        { region: "collection", memberKind: "invariant" },
      ],
    },
  });
  const h = harness({
    members: [
      specDoc({ name: "representation", prose: text`# Representation` }),
      rule({ name: "rust", prose: text`# Rust` }),
    ],
  });
  const declarations = compileDeclarations(h);

  // The layout lowers verbatim, `memberKind` spelled as the wire's `member_kind`.
  const specRow = declarations.kinds.find((k) => k.name === "spec")!;
  assert.deepEqual(specRow.content, {
    regions: [
      { region: "prose", import: "specs/intent.md" },
      { region: "field", slot: "intent" },
      { region: "collection", member_kind: "invariant", key: undefined },
    ],
  });

  // The file-content rule declares no layout, so its row omits the column entirely.
  const ruleRow = declarations.kinds.find((k) => k.name === "rule")!;
  assert.equal(ruleRow.content, undefined);
});

// ---------------------------------------------------------------------------
// Embedded-member values — the generic mechanism survives; no prescribed
// ontology ships. `decision`/`law`/`bound`/`Alternative` are gone —
// a corpus that wants them declares its own child kind with `embeddedMemberValue()`.
// ---------------------------------------------------------------------------

test("embeddedMemberValue() composes an author-declared child kind, no built-in ontology needed", () => {
  const value = embeddedMemberValue({
    kind: "ruling",
    key: "unship-prescribed-child-kinds",
    leaves: { statement: "the SDK ships no built-in child-kind ontology" },
    collections: { bounds: [{ key: "scope", leaves: { claim: "sdk/ only" } }] },
 });
  assert.deepEqual(value, {
    kind: "ruling",
    key: "unship-prescribed-child-kinds",
    leaves: { statement: "the SDK ships no built-in child-kind ontology" },
    collections: { bounds: [{ key: "scope", leaves: { claim: "sdk/ only" } }] },
 });
});

test("the names the root must not carry are absent from the SDK's exports", () => {
  const exports = sdk as Record<string, unknown>;
  // The prescribed child-kind constructors, plus the seam's value half: the payload is
  // internal, so its compiler and its version reach a caller only through `emit()`.
  for (const removed of ["decision", "law", "bound", "genre", "genreValue", "compileDeclarations", "SEAM_VERSION"]) {
    assert.equal(exports[removed], undefined, `${removed} should no longer be exported`);
 }
});

// ---------------------------------------------------------------------------
// Body resolution — `file()` assets read in, `text` mentions resolution-checked,
// `blocks()` refused until the fence format lands.
// ---------------------------------------------------------------------------

test("a file() body resolves byte-faithfully", () => {
  const dir = mkdtempSync(join(tmpdir(), "temper-file-"));
  try {
    const content = "# Long rule\n\nBody line one.\nBody line two.\n";
    writeFileSync(join(dir, "long.md"), content);
    const moduleUrl = pathToFileURL(join(dir, "mod.ts")).href;
    const h = harness({
      members: [rule({ name: "long", paths: ["src/**"], prose: file(moduleUrl, "./long.md") })],
    });

    const result = emit(h);
    assert.equal(result.members[0].body, content);
    // Byte-deterministic across a second emit over the unchanged asset.
    assert.equal(result.seam, emit(h).seam);
  } finally {
    rmSync(dir, { recursive: true, force: true });
 }
});

test("a file() body's payload member carries the resolved source path; text does not", () => {
  const dir = mkdtempSync(join(tmpdir(), "temper-file-"));
  try {
    writeFileSync(join(dir, "long.md"), "# Long rule\n");
    const moduleUrl = pathToFileURL(join(dir, "mod.ts")).href;
 const h = harness({
 members: [
        rule({ name: "long", prose: file(moduleUrl, "./long.md") }),
        rule({ name: "short", prose: text`# Short` }),
 ],
 });
    const result = emit(h);
    assert.equal(result.members.find((m) => m.name === "long")!.source_path, join(dir, "long.md"));
    assert.equal(result.members.find((m) => m.name === "short")!.source_path, undefined);
  } finally {
    rmSync(dir, { recursive: true, force: true });
 }
});

test("a missing file() asset is a loud emit error", () => {
  const moduleUrl = pathToFileURL(join(tmpdir(), "mod.ts")).href;
  const h = harness({ members: [rule({ name: "long", prose: file(moduleUrl, "./absent.md") })] });
  assert.throws(() => emit(h), /did not resolve/);
});

test("a resolved mention renders to its declared value's display form", () => {
  const citer = rule({
    name: "citations",
    prose: text`A ${{ address: "rule:rust", display: "rust" }} is declared.`,
 });
  const h = harness({ members: [rule({ name: "rust", prose: text`# Rust` }), citer] });

  const result = emit(h);
  const member = result.members.find((m) => m.name === "citations")!;
  assert.match(member.body, /A rust is declared\./);
});

test("an unresolved mention naming no declared kind is a loud emit error", () => {
  // `widget` is nowhere declared in this harness, so the mention names no discovery
  // locus to defer to — a dangling refusal at emit. (A mention naming a *declared* kind
  // with no composed member defers instead; see `mention.test.ts`.)
  const citer = rule({
    name: "citations",
    prose: text`A ${{ address: "widget:ghost", display: "ghost" }} is declared.`,
 });
  assert.throws(() => emit(harness({ members: [citer] })), /a mention cannot dangle/);
});

test("a blocks() body renders an embedded member as a member.<kind> <key> TOML fence", () => {
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: "decision",
            key: "surface-authority",
            leaves: { chosen: "the composition surface is canonical" },
          }),
        ),
      }),
    ],
    admit: [admitDecision],
  });
  const result = emit(h);
  const member = result.members.find((m) => m.name === "CLAUDE")!;
  assert.equal(
    member.body,
    '```member.decision surface-authority\nchosen = "the composition surface is canonical"\n```\n',
  );
});

test("a kind()'s render hook projects fence-free in place of the default TOML view; a kind() without one keeps its member fence byte-identical", () => {
  const decisionWithRender = kind<object>(
    { name: "decision", locus: { kind: "embedded" }, unitShape: "file" },
    { render: (value) => `${value.key} chose: ${value.leaves.chosen}` },
  );
  const decisionWithoutRender = kind<object>({ name: "decision", locus: { kind: "embedded" }, unitShape: "file" });

  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: decisionWithRender,
            key: "surface-authority",
            leaves: { chosen: "the composition surface is canonical" },
          }),
          embeddedMemberValue({
            kind: decisionWithoutRender,
            key: "second",
            leaves: { chosen: "unchanged" },
          }),
        ),
      }),
    ],
    admit: [{ host: memory, admits: [decisionWithRender, decisionWithoutRender] }],
  });

  const result = emit(h);
  const member = result.members.find((m) => m.name === "CLAUDE")!;
  // The render-hook value projects its hook markdown bare — no `member.decision`
  // fence around it — while the hook-less value keeps its fenced TOML view.
  assert.equal(
    member.body,
    "surface-authority chose: the composition surface is canonical\n" +
      "\n" +
      '```member.decision second\nchosen = "unchanged"\n```\n',
  );
});

test("a kind()'s render hook refuses on a dangling embedded-kind leaf mention, the same as the hook-less default TOML view", () => {
  const decisionWithRender = kind<object>(
    { name: "decision", locus: { kind: "embedded" }, unitShape: "file" },
    { render: (value) => `${value.key} chose: ${value.leaves.chosen}` },
  );

  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: decisionWithRender,
            key: "surface-authority",
            leaves: { chosen: text`See ${{ address: "agent:ghost", display: "ghost" }}.` },
          }),
        ),
      }),
    ],
    admit: [{ host: memory, admits: [decisionWithRender] }],
  });

  assert.throws(() => emit(h), /a mention cannot dangle/);
});

test("a kind()'s render hook receives a resolvable leaf mention already rendered to a plain string, not a Text object", () => {
  const decisionWithRender = kind<object>(
    { name: "decision", locus: { kind: "embedded" }, unitShape: "file" },
    { render: (value) => `${value.key} chose: ${value.leaves.chosen}` },
  );

  const h = harness({
    members: [
      rule({ name: "rust", prose: text`# Rust` }),
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: decisionWithRender,
            key: "surface-authority",
            leaves: { chosen: text`See ${{ address: "rule:rust", display: "rust" }} for the standard.` },
          }),
        ),
      }),
    ],
    admit: [{ host: memory, admits: [decisionWithRender] }],
  });

  const result = emit(h);
  const member = result.members.find((m) => m.name === "CLAUDE")!;
  assert.equal(member.body, "surface-authority chose: See rust for the standard.\n");
});

test("a blocks() body renders a keyed collection entry as its own [collection.entry] table", () => {
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: "decision",
            key: "surface-authority",
            leaves: { chosen: "the composition surface is canonical" },
            collections: {
              rejected: [
                { key: "read-only-lens", leaves: { because: "you cannot compose a harness you only mirror" } },
                { key: "baked-projection", leaves: { because: "a stamping projector breaks law 5" } },
              ],
            },
          }),
        ),
      }),
    ],
    admit: [admitDecision],
  });
  const result = emit(h);
  const member = result.members.find((m) => m.name === "CLAUDE")!;
  // Authored out of alphabetical order (`read-only-lens` before `baked-projection`)
  // — the rendered fence preserves that authored order, not a re-sort.
  assert.equal(
    member.body,
    '```member.decision surface-authority\n' +
      'chosen = "the composition surface is canonical"\n' +
      "\n" +
      "[rejected.read-only-lens]\n" +
      'because = "you cannot compose a harness you only mirror"\n' +
      "\n" +
      "[rejected.baked-projection]\n" +
      'because = "a stamping projector breaks law 5"\n' +
      "```\n",
  );
});

test("multiple blocks() values render as sibling fences, and a leaf's quotes/newlines TOML-escape", () => {
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: "decision",
            key: "one",
            leaves: { chosen: 'a "quoted" word\nand a new line' },
          }),
          embeddedMemberValue({ kind: "decision", key: "two", leaves: { chosen: "second" } }),
        ),
      }),
    ],
    admit: [admitDecision],
  });
  const result = emit(h);
  const member = result.members.find((m) => m.name === "CLAUDE")!;
  assert.equal(
    member.body,
    "```member.decision one\n" +
      'chosen = "a \\"quoted\\" word\\nand a new line"\n' +
      "```\n" +
      "\n" +
      "```member.decision two\n" +
      'chosen = "second"\n' +
      "```\n",
  );
});

test("an empty blocks() body renders no fences", () => {
  const h = harness({
    members: [memory({ name: "CLAUDE", prose: blocks() })],
  });
  const result = emit(h);
  assert.equal(result.members.find((m) => m.name === "CLAUDE")!.body, "\n");
});

test("a Text-valued leaf's mention resolves and renders inline — in the fence and the nested_member row", () => {
  const h = harness({
    members: [
      rule({ name: "rust", prose: text`# Rust` }),
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: "decision",
            key: "surface-authority",
            leaves: { chosen: text`See ${{ address: "rule:rust", display: "rust" }} for the standard.` },
          }),
        ),
      }),
    ],
    admit: [admitDecision],
  });
  const result = emit(h);
  const member = result.members.find((m) => m.name === "CLAUDE")!;
  assert.equal(
    member.body,
    '```member.decision surface-authority\nchosen = "See rust for the standard."\n```\n',
  );
  assert.deepEqual(result.declarations.nested_members, [
    {
      host: "memory:CLAUDE",
      kind: "decision",
      key: "surface-authority",
      leaves: { chosen: "See rust for the standard." },
      collections: {},
      rendered_lines: 3,
      rendered_chars: 78,
    },
  ]);
});

test("an unresolved mention inside a leaf is a loud emit error, mirroring a member-level dangling mention", () => {
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: "decision",
            key: "surface-authority",
            leaves: { chosen: text`See ${{ address: "agent:ghost", display: "ghost" }}.` },
          }),
        ),
      }),
    ],
  });
  assert.throws(() => emit(h), /a mention cannot dangle/);
});

test("a leaf's mention contributes a mention row keyed to the leaf's own structural address", () => {
  const h = harness({
    members: [
      rule({ name: "rust", prose: text`# Rust` }),
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: "decision",
            key: "surface-authority",
            leaves: { chosen: text`See ${{ address: "rule:rust", display: "rust" }}.` },
            collections: {
              rejected: [
                {
                  key: "baked-projection",
                  leaves: { because: text`Breaks ${{ address: "rule:rust", display: "rust" }}.` },
                },
              ],
            },
          }),
        ),
      }),
    ],
    admit: [admitDecision],
  });
  // The head is the host member's own address, never its bare name: the leaf row reads
  // `memberAddress` like every other row site.
  assert.deepEqual(compileDeclarations(h).mentions, [
    { member: "memory:CLAUDE/decision/surface-authority/chosen", target: "rule:rust" },
    { member: "memory:CLAUDE/decision/surface-authority/rejected.baked-projection.because", target: "rule:rust" },
  ]);
});

test("a bare-string leaf is unchanged — no mention row, no resolution check", () => {
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: "decision",
            key: "surface-authority",
            leaves: { chosen: "the composition surface is canonical" },
          }),
        ),
      }),
    ],
    admit: [admitDecision],
  });
  assert.deepEqual(compileDeclarations(h).mentions, []);
});

test("a blocks()-declared embedded member surfaces a matching nested_member row alongside its unchanged rendered fence", () => {
  // The composed value feeds both the rendered fence and, additively, a
  // `nested_member` declaration row carrying the identical facts.
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: "decision",
            key: "surface-authority",
            leaves: { chosen: "the composition surface is canonical" },
            collections: {
              rejected: [
                { key: "read-only-lens", leaves: { because: "you cannot compose a harness you only mirror" } },
                { key: "baked-projection", leaves: { because: "a stamping projector breaks law 5" } },
              ],
            },
          }),
        ),
      }),
    ],
    admit: [admitDecision],
  });

  const result = emit(h);
  const member = result.members.find((m) => m.name === "CLAUDE")!;
  // Authored out of alphabetical order — both the rendered fence and the row
  // preserve it.
  assert.equal(
    member.body,
    '```member.decision surface-authority\n' +
      'chosen = "the composition surface is canonical"\n' +
      "\n" +
      "[rejected.read-only-lens]\n" +
      'because = "you cannot compose a harness you only mirror"\n' +
      "\n" +
      "[rejected.baked-projection]\n" +
      'because = "a stamping projector breaks law 5"\n' +
      "```\n",
  );

  assert.deepEqual(result.declarations.nested_members, [
    {
      host: "memory:CLAUDE",
      kind: "decision",
      key: "surface-authority",
      leaves: { chosen: "the composition surface is canonical" },
      collections: {
        rejected: [
          { key: "read-only-lens", leaves: { because: "you cannot compose a harness you only mirror" } },
          { key: "baked-projection", leaves: { because: "a stamping projector breaks law 5" } },
        ],
      },
      rendered_lines: 9,
      rendered_chars: 247,
    },
  ]);
});

/**
 * An embedded kind whose `source` field is an edge to a `rule`, and whose render hook
 * spells the reference off the derived target facts alone — the instance authors an
 * address and never a word of the rendering.
 */
function citationKind() {
  return kind<object>(
    {
      name: "citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [rule] }],
    },
    {
      render: (value) => {
        const target = value.targets.source;
        return `See [${target.name}](${target.path}) — the ${target.kind} at \`${target.address}\`.`;
      },
    },
  );
}

test("an embedded format spells an edge target off the derived facts — name, address, kind, and a path relative to each host's own projection", () => {
  const citation = citationKind();
  // One authored value, two hosts whose projections land at different depths: the
  // rendered path differs per host, so it is derived from the host's own locus rather
  // than baked into the instance.
  const cite = () =>
    embeddedMemberValue({ kind: citation, key: "the-standard", leaves: { source: "rule:rust" } });

  const h = harness({
    members: [
      rule({ name: "rust", paths: ["src/**/*.rs"], prose: text`# Rust conventions` }),
      memory({ name: "CLAUDE", prose: blocks(cite()) }),
      skill({
        name: "coordinate",
        description: "Use when driving a complex task across a team of agents.",
        prose: blocks(cite()),
      }),
    ],
    admit: [
      { host: memory, admits: [citation] },
      { host: skill, admits: [citation] },
    ],
  });

  const result = emit(h);
  // `CLAUDE.md` sits at the root, so the target's projection is the path itself.
  assert.equal(
    result.members.find((m) => m.name === "CLAUDE")!.body,
    "See [rust](.claude/rules/rust.md) — the rule at `rule:rust`.\n",
  );
  // `.claude/skills/coordinate/SKILL.md` sits two directories down from `.claude/`.
  assert.equal(
    result.members.find((m) => m.name === "coordinate")!.body,
    "See [rust](../../rules/rust.md) — the rule at `rule:rust`.\n",
  );
});

test("a nested skill places back under its subdirectory's skills folder from its declared location", () => {
  // A nested skill is named by its subdirectory's segments ahead of its own directory —
  // `apps/web/.claude/skills/deploy` is `apps:web:deploy` — so the placement splits the
  // prefix back into the directories the `**` spans.
  const citation = kind<object>(
    {
      name: "skill-citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [skill] }],
    },
    { render: (value) => `See [${value.targets.source.name}](${value.targets.source.path}).` },
  );
  const cite = (key: string, target: string) =>
    embeddedMemberValue({ kind: citation, key, leaves: { source: target } });
  const h = harness({
    members: [
      skill({
        name: "apps:web:deploy",
        location: "apps/web/.claude/skills/deploy/SKILL.md",
        description: "Use when deploying the web app.",
        prose: text`# Deploy`,
      }),
      skill({ name: "deploy", description: "Use when deploying.", prose: text`# Deploy` }),
      memory({ name: "CLAUDE", prose: blocks(cite("nested", "skill:apps:web:deploy"), cite("root", "skill:deploy")) }),
    ],
    admit: [{ host: memory, admits: [citation] }],
  });

  const result = emit(h);
  assert.equal(
    result.members.find((m) => m.name === "CLAUDE")!.body,
    "See [apps:web:deploy](apps/web/.claude/skills/deploy/SKILL.md).\n\n" +
      "See [deploy](.claude/skills/deploy/SKILL.md).\n",
  );
});

test("a nested command places back at its path under commands/ from its declared location", () => {
  // A command is named by its path under `commands/`, each `/` a `:`; its declared
  // location places it, so the link a citing member renders lands on the file `check`
  // reads as `command:frontend:component`.
  const citation = kind<object>(
    {
      name: "command-citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [command] }],
    },
    { render: (value) => `See [${value.targets.source.name}](${value.targets.source.path}).` },
  );
  const h = harness({
    members: [
      command({
        name: "frontend:component",
        location: "frontend/component.md",
        description: "Use when scaffolding a component.",
        prose: text`# Component`,
      }),
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({
            kind: citation,
            key: "the-command",
            leaves: { source: "command:frontend:component" },
          }),
        ),
      }),
    ],
    admit: [{ host: memory, admits: [citation] }],
  });

  const result = emit(h);
  assert.equal(
    result.members.find((m) => m.name === "CLAUDE")!.body,
    "See [frontend:component](.claude/commands/frontend/component.md).\n",
  );
  const row = result.declarations.kinds.find((k) => k.name === "command")!;
  assert.deepEqual(row.locus_glob, ["**/*.md"]);
  assert.equal(row.unit_shape, "path");
});

test("a one-element `to` set resolves a bare leaf address within its one kind, identical to the kind-qualified form", () => {
  const citation = citationKind();
  const bare = () =>
    embeddedMemberValue({ kind: citation, key: "the-standard", leaves: { source: "rust" } });
  const qualified = () =>
    embeddedMemberValue({ kind: citation, key: "the-standard", leaves: { source: "rule:rust" } });

  const build = (cite: () => ReturnType<typeof embeddedMemberValue>) =>
    emit(
      harness({
        members: [
          rule({ name: "rust", paths: ["src/**/*.rs"], prose: text`# Rust conventions` }),
          memory({ name: "CLAUDE", prose: blocks(cite()) }),
        ],
        admit: [{ host: memory, admits: [citation] }],
      }),
    );

  // The bare address resolves within the sole `to` kind (`rule`), and the derived facts —
  // and thus the rendered reference — are byte-identical to the kind-qualified spelling:
  // the target member is the same, so its facts are the same.
  const bareBody = build(bare).members.find((m) => m.name === "CLAUDE")!.body;
  assert.equal(bareBody, build(qualified).members.find((m) => m.name === "CLAUDE")!.body);
  assert.equal(bareBody, "See [rust](.claude/rules/rust.md) — the rule at `rule:rust`.\n");
});

test("a multi-element `to` set still demands the kind-qualified address — a bare leaf resolves to nothing", () => {
  const citation = kind<object>(
    {
      name: "citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [rule, skill] }],
    },
    { render: (value) => `See \`${value.targets.source.address}\`.` },
  );
  const build = (source: string) =>
    emit(
      harness({
        members: [
          rule({ name: "rust", paths: ["src/**/*.rs"], prose: text`# Rust conventions` }),
          memory({
            name: "CLAUDE",
            prose: blocks(embeddedMemberValue({ kind: citation, key: "the-standard", leaves: { source } })),
          }),
        ],
        admit: [{ host: memory, admits: [citation] }],
      }),
    );

  // The qualified address resolves; the bare one names no `kind:name` member and refuses,
  // since a two-kind set can never infer which kind a bare name lives in. A bare name is
  // also outside the deferral boundary: it spells no host address, so it names no member a
  // consumer's tree could carry either, and `check` has nothing to be handed.
  assert.equal(build("rule:rust").members.find((m) => m.name === "CLAUDE")!.body, "See `rule:rust`.\n");
  assert.throws(() => build("rust"), /resolves to no composed member/);
});

/**
 * An embedded kind whose `source` field is an edge to another *embedded* kind — the
 * nested-to-nested case. Its render hook spells the reference off the derived facts
 * alone, so what it renders is exactly what the resolver derived.
 */
function nestedCitationKind() {
  return kind<object>(
    {
      name: "citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [invariantKind()] }],
    },
    {
      render: (value) => {
        const target = value.targets.source;
        return `See [${target.name}](${target.path}) — the ${target.kind} at \`${target.address}\`.`;
      },
    },
  );
}

/** The embedded kind the citation targets — a nested member with no file of its own. */
function invariantKind() {
  return kind<object>({
    name: "invariant",
    locus: { kind: "embedded" },
    unitShape: "file",
  });
}

test("an edge field resolves an embedded target by either spelling — the bare key and the full host-qualified address", () => {
  // The target is nested in a `rule`, which owns the file its rendering lands in: an
  // embedded member has no projection of its own, so every path fact is the host's.
  const build = (source: string) => {
    const citation = nestedCitationKind();
    const invariant = invariantKind();
    return emit(
      harness({
        members: [
          rule({
            name: "surface",
            paths: ["src/**/*.rs"],
            prose: blocks(embeddedMemberValue({ kind: invariant, key: "law-5", leaves: {} })),
          }),
          memory({
            name: "CLAUDE",
            prose: blocks(embeddedMemberValue({ kind: citation, key: "the-standard", leaves: { source } })),
          }),
        ],
        admit: [
          { host: rule, admits: [invariant] },
          { host: memory, admits: [citation] },
        ],
      }),
    ).members.find((m) => m.name === "CLAUDE")!.body;
  };

  // `law-5` is the bare key, lifted into `invariant:law-5` by the one-element `to` set;
  // the full spelling composes through the host. Both name the one nested member, so both
  // render the same reference — and the rendered address is the canonical nested one,
  // whichever spelling the leaf authored (decision 0049).
  const rendered = "See [law-5](.claude/rules/surface.md) — the invariant at `rule:surface/invariant/law-5`.\n";
  assert.equal(build("law-5"), rendered);
  assert.equal(build("rule:surface/invariant/law-5"), rendered);

  // Non-vacuity: an unresolvable nested address still refuses, so the two above passed on
  // a real resolution rather than an index that answers everything. A segmented address is
  // outside the deferral boundary whichever segment is wrong — the embedded member it names
  // composes through a host in *this* program, so nothing discovered on disk can supply it,
  // and the refusal stands however deferrable the leading `rule:` reads.
  assert.throws(() => build("rule:surface/invariant/law-6"), /resolves to no composed member/);
  assert.throws(() => build("rule:ghost/invariant/law-5"), /resolves to no composed member/);
});

test("an ambiguous embedded target under two nested hosts names each host by its full address", () => {
  // Each `invariant:law-5` rides a file child keyed `intro` — one under `alpha`, one under
  // `beta` — so the carriers share a kind and a key and only their full addresses differ.
  const alpha = guide({ name: "alpha" });
  const beta = guide({ name: "beta" });
  const citation = nestedCitationKind();
  const invariant = invariantKind();
  const carrying = (host: ReturnType<typeof guide>) =>
    supportingDoc({
      name: "intro",
      host,
      prose: blocks(embeddedMemberValue({ kind: invariant, key: "law-5", leaves: {} })),
    });
  const h = harness({
    members: [
      alpha,
      beta,
      carrying(alpha),
      carrying(beta),
      memory({
        name: "CLAUDE",
        prose: blocks(embeddedMemberValue({ kind: citation, key: "the-standard", leaves: { source: "law-5" } })),
      }),
    ],
    admit: [
      { host: supportingDoc, admits: [invariant] },
      { host: memory, admits: [citation] },
    ],
  });
  assert.throws(
    () => emit(h),
    (error: Error) =>
      error.message.includes("(`guide:alpha/supporting-doc/intro`, `guide:beta/supporting-doc/intro`)"),
  );
});

test("an edge field's leaf still rides the nested_member row as the authored address, never the rendered reference", () => {
  const citation = citationKind();
  const h = harness({
    members: [
      rule({ name: "rust", paths: ["src/**/*.rs"], prose: text`# Rust conventions` }),
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({ kind: citation, key: "the-standard", leaves: { source: "rule:rust" } }),
        ),
      }),
    ],
    admit: [{ host: memory, admits: [citation] }],
  });

  assert.deepEqual(compileDeclarations(h).nested_members, [
    {
      host: "memory:CLAUDE",
      kind: "citation",
      key: "the-standard",
      leaves: { source: "rule:rust" },
      collections: {},
    },
  ]);
});

/**
 * The host for one citation-shaped value, whose render hook is the test's variable —
 * what the format does or does not place is the whole subject.
 */
function citationHarness(
  render: (value: ResolvedEmbeddedMemberValue) => string,
  leaves: Record<string, string> = { source: "rule:rust", note: "the bar" },
) {
  const citation = kind<object>(
    {
      name: "citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [rule] }],
    },
    { render },
  );
  return harness({
    members: [
      rule({ name: "rust", paths: ["src/**/*.rs"], prose: text`# Rust conventions` }),
      memory({
        name: "CLAUDE",
        prose: blocks(embeddedMemberValue({ kind: citation, key: "the-standard", leaves })),
      }),
    ],
    admit: [{ host: memory, admits: [citation] }],
  });
}

test("an embedded kind's declared edge field writes its assembly `edge` fact, though the kind itself takes no kind-fact row", () => {
  const { declarations } = emit(citationHarness((value) => `See \`${value.leaves.source}\`.`));

  // The two halves one kind list once conflated: an embedded kind is filtered out of the
  // kind-fact rows (it reaches the lock through its host's `templates` column alone) and
  // must NOT be filtered out of the assembly edge facts (an edge is a declared
  // relationship at any grain). Pinned apart so a future filter cannot re-merge them and
  // silently strand every embedded edge at zero.
  assert.deepEqual(
    declarations.assembly.filter((fact) => fact.fact === "edge"),
    [{ fact: "edge", from: "citation", field: "source", to: ["rule"] }],
  );
  assert.ok(
    !declarations.kinds.some((row) => row.name === "citation"),
    "an embedded kind still takes no kind-fact row",
  );
});

test("emit records which declared edges an embedded format placed — the fact the engine cannot observe for itself", () => {
  const placing = emit(citationHarness((value) => `See [${value.targets.source.name}](${value.targets.source.path}).`));
  assert.deepEqual(placing.declarations.nested_members[0].placed_edges, ["source"]);

  // The same edge placed off its address leaf rather than the derived facts still
  // represents the reference, so it is still placed.
  const viaLeaf = emit(citationHarness((value) => `See \`${value.leaves.source}\`.`));
  assert.deepEqual(viaLeaf.declarations.nested_members[0].placed_edges, ["source"]);

  // A format that renders only the value's prose never names the edge at all — the case
  // the clause exists for. `[]`, never absent: a format ran and placed nothing.
  const omitting = emit(citationHarness((value) => value.leaves.note));
  assert.deepEqual(omitting.declarations.nested_members[0].placed_edges, []);
});

test("a value leaving a declared edge field unfilled records no placement — an absent edge is nothing to omit", () => {
  const unfilled = emit(citationHarness((value) => value.leaves.note, { note: "the bar" }));
  assert.deepEqual(unfilled.declarations.nested_members[0].placed_edges, undefined);

  // The obligation ranges over what the value fills, so the same format placing nothing
  // does record an omission once the edge is actually carried.
  const filled = emit(citationHarness((value) => value.leaves.note));
  assert.deepEqual(filled.declarations.nested_members[0].placed_edges, []);
});

test("a value whose kind declares no edge field records no placement — an ordinary nested_member row is unchanged", () => {
  const passage = kind<object>(
    { name: "passage", locus: { kind: "embedded" }, unitShape: "file" },
    { render: (value) => value.leaves.body },
  );
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(embeddedMemberValue({ kind: passage, key: "intro", leaves: { body: "Words." } })),
      }),
    ],
    admit: [{ host: memory, admits: [passage] }],
  });

  assert.deepEqual(emit(h).declarations.nested_members, [
    {
      host: "memory:CLAUDE",
      kind: "passage",
      key: "intro",
      leaves: { body: "Words." },
      collections: {},
      rendered_lines: 1,
      rendered_chars: 6,
    },
  ]);
});

test("a composed embedded member's row carries its captured rendered span; a row no render observed carries none", () => {
  // The span an `extent` clause budgets rides the row, captured off the same render `emit`
  // projects. A fence-free render hook makes the projected bytes exactly the leaf body, so
  // the captured span is checkable directly: two lines, seventeen characters.
  const passage = kind<object>(
    { name: "passage", locus: { kind: "embedded" }, unitShape: "file" },
    { render: (value) => value.leaves.body },
  );
  const h = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(embeddedMemberValue({ kind: passage, key: "intro", leaves: { body: "line one\nline two" } })),
      }),
    ],
    admit: [{ host: memory, admits: [passage] }],
  });

  const row = emit(h).declarations.nested_members[0];
  assert.equal(row.rendered_lines, 2);
  assert.equal(row.rendered_chars, 17);

  // Compiled without `emit`'s render pass — the state a member read off a layout host's
  // source reaches its row in — the span columns are absent, never a captured zero: the
  // engine reads that absence as an undecidable extent rather than a zero passing every
  // budget, the placement family's observed-empty vs unobserved-absent distinction.
  const unobserved = compileDeclarations(h).nested_members[0];
  assert.equal(unobserved.rendered_lines, undefined);
  assert.equal(unobserved.rendered_chars, undefined);
});

test("each composed value's placement and extent land on its own row, routed by the whole nested address", () => {
  // Every placement and extent assertion above reads `nested_members[0]`, so a single-value
  // harness cannot see a row taking a sibling's record. Each segment of the
  // `(host, kind, key)` address earns a distinguishing pair here: one host carrying two keys
  // of one kind, and one `(kind, key)` pair carried by two hosts.
  const citation = kind<{ source: string; cite: string }>(
    {
      name: "citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [rule] }],
    },
    // Spells the edge only where the value asks for it, and otherwise projects the value's
    // own key: sibling rows then differ in both placement and span, so a swap is visible.
    { render: (value) => (value.leaves.cite === "yes" ? `See \`${value.leaves.source}\`.` : value.key) },
  );
  const cited = (key: string, cite: string) =>
    embeddedMemberValue({ kind: citation, key, leaves: { source: "rule:rust", cite } });

  const rows = emit(
    harness({
      members: [
        rule({ name: "rust", paths: ["src/**/*.rs"], prose: text`# Rust conventions` }),
        skill({
          name: "operate-the-gate",
          description: "Use when operating the gate.",
          prose: blocks(cited("alpha", "no")),
        }),
        memory({ name: "CLAUDE", prose: blocks(cited("alpha", "yes"), cited("beta", "no")) }),
      ],
      admit: [
        { host: skill, admits: [citation] },
        { host: memory, admits: [citation] },
      ],
    }),
  ).declarations.nested_members;
  assert.equal(rows.length, 3, "three composed values, else this pin judges nothing");
  const row = (host: string, key: string) => rows.find((r) => r.host === host && r.key === key)!;
  const span = (host: string, key: string) => ({
    placed: row(host, key).placed_edges,
    lines: row(host, key).rendered_lines,
    chars: row(host, key).rendered_chars,
  });

  // `skill:operate-the-gate/citation/alpha` shares its kind and key with
  // `memory:CLAUDE/citation/alpha` and differs from it in the host segment alone.
  assert.deepEqual(span("skill:operate-the-gate", "alpha"), { placed: [], lines: 1, chars: 5 });
  assert.deepEqual(span("memory:CLAUDE", "alpha"), { placed: ["source"], lines: 1, chars: 16 });
  assert.deepEqual(span("memory:CLAUDE", "beta"), { placed: [], lines: 1, chars: 4 });
});

test("a composed body interleaves prose spans and embedded values in authored order, byte-identical to a wrapper-kind narrative", () => {
  // A passage-style wrapper: an embedded kind whose render hook projects a leaf
  // verbatim, fence-free — the exhibit the native interleave retires.
  const passage = kind<object>(
    { name: "passage", locus: { kind: "embedded" }, unitShape: "file" },
    { render: (value) => value.leaves.body },
  );
  const decisionValue = embeddedMemberValue({
    kind: "decision",
    key: "surface-authority",
    leaves: { chosen: "the composition surface is canonical" },
  });

  // The narrative rides natively — text spans interleaved with the embedded value.
  const native = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          text`Intro narrative before the record.`,
          decisionValue,
          text`Closing narrative after the record.`,
        ),
      }),
    ],
    admit: [admitDecision],
  });

  // The same narrative carried by wrapper passages minted to hold it.
  const wrapped = harness({
    members: [
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({ kind: passage, key: "intro", leaves: { body: "Intro narrative before the record." } }),
          decisionValue,
          embeddedMemberValue({ kind: passage, key: "outro", leaves: { body: "Closing narrative after the record." } }),
        ),
      }),
    ],
    admit: [{ host: memory, admits: [memoryDecision, passage] }],
  });

  const nativeBody = emit(native).members.find((m) => m.name === "CLAUDE")!.body;
  const wrappedBody = emit(wrapped).members.find((m) => m.name === "CLAUDE")!.body;

  assert.equal(
    nativeBody,
    "Intro narrative before the record.\n" +
      "\n" +
      '```member.decision surface-authority\nchosen = "the composition surface is canonical"\n```\n' +
      "\n" +
      "Closing narrative after the record.\n",
  );
  // The narrative needs no wrapper kind to ride in a composed body.
  assert.equal(nativeBody, wrappedBody);

  // A prose span mints no nested member — only the embedded value does. The wrapper
  // variant, by contrast, mints one nested member per passage plus the decision.
  assert.deepEqual(
    emit(native).declarations.nested_members.map((row) => `${row.kind}:${row.key}`),
    ["decision:surface-authority"],
  );
  assert.deepEqual(
    emit(wrapped).declarations.nested_members.map((row) => `${row.kind}:${row.key}`),
    ["decision:surface-authority", "passage:intro", "passage:outro"],
  );
});

// ---------------------------------------------------------------------------
// Registration members — a fields-only hook/mcp-server erases into a manifest
// write fact, never a standalone projection.
// ---------------------------------------------------------------------------

test("a hook and an mcp-server member each erase into a registration write fact — name-keyed at their collection address, fields folded", () => {
  const h = harness({
    members: [
      hook({ event: "SessionStart", hooks: [{ type: "command", command: "temper reporter", timeout: 5 }] }),
      mcpServer({ name: "gmail", type: "stdio", command: "npx", args: ["gmail-mcp"] }),
    ],
  });

  const result = emit(h);

  // Neither surfaces as a standalone projection — a fields-only registration member
  // owns no artifact of its own, so it never rides the projected-member payload.
  assert.deepEqual(authoredMembers(result.members), []);

  // Each erases into a write fact carrying its name (key), collection address, and
  // folded fields — the shape a manifest write face reads back. Kind-then-key sorted,
  // so `hook` precedes `mcp-server`.
  assert.deepEqual(result.registrations, [
    {
      kind: "hook",
      key: "SessionStart",
      collectionAddress: { manifest: "settings.json", keyPath: "hooks.<Event>" },
      // One group, one handler: the handler's own keys ride the `hooks` array, never the
      // group's field list — a matcher group's only own field is its `matcher`.
      fields: [["hooks", [{ type: "command", command: "temper reporter", timeout: 5 }]]],
    },
    {
      kind: "mcp-server",
      key: "gmail",
      collectionAddress: { manifest: ".mcp.json", keyPath: "mcpServers.*" },
      fields: [
        ["type", "stdio"],
        ["command", "npx"],
        ["args", ["gmail-mcp"]],
      ],
    },
  ]);
});

test("the assembly's residual settings erase into settings.json residue rows, key-sorted, carried beside the hooks segment", () => {
  const h = harness({
    members: [hook({ event: "SessionStart", hooks: [{ type: "command", command: "temper reporter" }] })],
    settings: { worktree: true, autoMemoryEnabled: false },
  });

  const result = emit(h);

  // Each authored settings key erases into a `settings.json` residue row — key-sorted, so
  // `autoMemoryEnabled` precedes `worktree` regardless of authoring order.
  assert.deepEqual(result.settings, [
    { manifest: "settings.json", key: "autoMemoryEnabled", value: false },
    { manifest: "settings.json", key: "worktree", value: true },
  ]);

  // The same rows ride the seam's `settings` declaration family — the one source the
  // `EmitResult` sibling also maps from, so they cannot disagree.
  const seam = JSON.parse(result.seam);
  assert.deepEqual(seam.declarations.settings, [
    { manifest: "settings.json", key: "autoMemoryEnabled", value: false },
    { manifest: "settings.json", key: "worktree", value: true },
  ]);

  // The hook still erases into its own registration write fact — the two families are
  // carried side by side, never one at the other's expense.
  assert.deepEqual(
    result.registrations.map((r) => r.key),
    ["SessionStart"],
  );
});

test("a settings member's residue lowers to top-level settings.json keys, after its typed fields and key-sorted", () => {
  const h = harness({
    members: [
      settings({
        name: "settings",
        permissions: { allow: ["Bash(cargo test:*)"] },
        autoMemoryEnabled: false,
        residue: { worktree: { bgIsolation: "none" }, alwaysThinkingEnabled: true },
      }),
    ],
  });

  const result = emit(h);

  // The member projects the whole file, so its residue is not a `settings` residue row —
  // it is flat top-level fields of the member itself, in the author's declared order for
  // what the surface types and key order for what it merely carries.
  const member = result.members.find((m) => m.kind === "settings");
  assert.deepEqual(member?.fields, [
    ["permissions", { allow: ["Bash(cargo test:*)"] }],
    ["autoMemoryEnabled", false],
    ["alwaysThinkingEnabled", true],
    ["worktree", { bgIsolation: "none" }],
  ]);

  // The seam carries the same flat pairs — the wire never learned a residue shape, which
  // is why the engine's write face needs no change to render them.
  const seam = JSON.parse(result.seam);
  assert.deepEqual(
    seam.members.find((m: { kind: string }) => m.kind === "settings").fields,
    [
      ["permissions", { allow: ["Bash(cargo test:*)"] }],
      ["autoMemoryEnabled", false],
      ["alwaysThinkingEnabled", true],
      ["worktree", { bgIsolation: "none" }],
    ],
  );

  // The harness-level residue family is untouched: this member authored none of it.
  assert.deepEqual(result.settings, []);
});

test("no member's projected fields carry one key twice, residue-bearing members included", () => {
  // The wire is a pair list, but the engine's writer collects it into a map — so a key
  // projected twice is not an ordering question, it is the earlier value dropped in
  // silence. Nothing the authoring face emits can carry one: the residue splice is the
  // only way two halves of a member reach the same list, and it refuses a collision at
  // the constructor.
  const h = harness({
    members: [
      ...projectedHarness().members,
      settings({
        name: "settings",
        model: "opus",
        residue: { worktree: { bgIsolation: "none" }, alwaysThinkingEnabled: true },
      }),
    ],
  });

  const result = emit(h);

  for (const member of result.members) {
    const keys = member.fields.map(([key]) => key);
    assert.deepEqual([...new Set(keys)].sort(), [...keys].sort(), `\`${member.name}\` projects a key twice`);
  }

  // And the non-colliding bag is untouched by the check: still flat and key-sorted
  // behind the typed field, never reordered or dropped.
  assert.deepEqual(result.members.find((m) => m.kind === "settings")!.fields, [
    ["model", "opus"],
    ["alwaysThinkingEnabled", true],
    ["worktree", { bgIsolation: "none" }],
  ]);
});

test("a harness with no residual settings carries an empty settings family", () => {
  const result = emit(projectedHarness());
  assert.deepEqual(result.settings, []);
  assert.deepEqual(JSON.parse(result.seam).declarations.settings, []);
});

// ---------------------------------------------------------------------------
// Telemetry — a requirement's telemetry verifier synthesizes deduped tap
// `hooks.<Event>` registrations, one per lifecycle event, matcher + command cited.
// ---------------------------------------------------------------------------

test("a telemetry verifier projects one tap hook per lifecycle event, deduped across verifiers naming the same event", () => {
  const h = harness({
    members: [
      rule({
        name: "rust",
        paths: ["src/**/*.rs"],
        prose: text`
          # Rust conventions

          The house standards.
        `,
        requires: {
          // A second verifier naming the same \`SkillInvoked\` event: its hook dedupes against the
          // assembly's, so the shared \`PostToolUse\`/\`Skill\` registration stays one row.
          "skill-fires": { prose: "the coordinate skill fires", verifier: telemetry(["SkillInvoked"]) },
        },
      }),
    ],
    require: {
      "rules-load": {
        prose: "the rust rules load and the coordinate skill fires",
        verifier: telemetry(["InstructionsLoaded", "SkillInvoked"]),
      },
    },
  });

  const result = emit(h);

  // One dumb registration per (lifecycle event, matcher) any verifier names — \`SkillInvoked\`
  // surfaces under \`PostToolUse\` with the tool-name matcher, \`InstructionsLoaded\` under its
  // own event with the load-reason matcher — deduped across the two verifiers naming \`SkillInvoked\`.
  assert.deepEqual(result.registrations, [
    {
      kind: "hook",
      key: "InstructionsLoaded",
      collectionAddress: { manifest: "settings.json", keyPath: "hooks.<Event>" },
      fields: [
        ["matcher", ".*"],
        ["hooks", [{ type: "command", "temper:tap-tool": null, "temper:tap-declaration": "rules-load" }]],
      ],
    },
    {
      kind: "hook",
      key: "PostToolUse",
      collectionAddress: { manifest: "settings.json", keyPath: "hooks.<Event>" },
      fields: [
        ["matcher", "Skill"],
        ["hooks", [{ type: "command", "temper:tap-tool": null, "temper:tap-declaration": "rules-load" }]],
      ],
    },
  ]);

  // The same synthesized rows ride the seam's `registration` declaration family — the one
  // source the `EmitResult` sibling maps from, so the two cannot disagree, and the engine
  // projects them through its existing registration loop, no engine change.
  const seam = JSON.parse(result.seam);
  assert.deepEqual(
    seam.declarations.registrations.map((r: { kind: string; key: string }) => `${r.kind}:${r.key}`),
    ["hook:InstructionsLoaded", "hook:PostToolUse"],
  );
});

test("a telemetry verifier naming every documented event synthesizes each event's tap hook", () => {
  const h = harness({
    members: [],
    require: {
      "full-tap": {
        prose: "the tap records every documented lifecycle event",
        verifier: telemetry(["InstructionsLoaded", "SkillInvoked", "UserPromptExpansion", "ToolUse"]),
      },
    },
  });

  // \`SkillInvoked\` and \`ToolUse\` both ride the \`PostToolUse\` event but with distinct matchers
  // (the Skill tool vs every tool), so each keeps its own registration.
  assert.deepEqual(
    emit(h).registrations.map((r) => [r.key, r.fields.find(([f]) => f === "matcher")?.[1]]),
    [
      ["InstructionsLoaded", ".*"],
      ["PostToolUse", ".*"],
      ["PostToolUse", "Skill"],
      ["UserPromptExpansion", ".*"],
    ],
  );
});

test("a telemetry requirement naming a tool is that tool's runner on a runs row", () => {
  const script = tool({ file: "scripts/tap.sh" });
  const h = harness({
    members: [script],
    require: {
      "skill-fires": { prose: "the skill fires", verifier: telemetry(["SkillInvoked"], { tool: script }) },
      "rules-load": { prose: "the rules load", verifier: telemetry(["InstructionsLoaded"]) },
    },
  });

  assert.deepEqual(JSON.parse(emit(h).seam).declarations.runs, [
    { member: "root/requirement/skill-fires", tool: "root/tool/tap.sh" },
  ]);
});

test("a script requirement naming a tool is that tool's runner on a runs row", () => {
  const runner = tool({ file: "scripts/verify.sh" });
  const h = harness({
    members: [runner],
    require: {
      "verified": { prose: "the script passes", verifier: script("scripts/verify.sh", { tool: runner }) },
      "unrun": { prose: "the test passes", verifier: script("tests/it.rs") },
    },
  });

  const declarations = JSON.parse(emit(h).seam).declarations;
  assert.deepEqual(declarations.runs, [{ member: "root/requirement/verified", tool: "root/tool/verify.sh" }]);
  assert.deepEqual(
    declarations.requirements.map((row: { verifier: unknown }) => row.verifier),
    [{ species: "script", path: "tests/it.rs" }, { species: "script", path: "scripts/verify.sh" }],
  );
});

test("script rejects a tool that is not a tool(...) member", () => {
  assert.throws(() => script("scripts/verify.sh", { tool: { kind: "skill" } as never }), /tool\(\.\.\.\)/);
});

test("a telemetry declaration's tap row carries the tool it reaches across the seam", () => {
  // The declaration reaches a tool; the engine renders the anchored command from it
  // (`src/drift.rs`), so the row carries the tool's address, never a command string.
  const workspaceTemper = tool({ package: "@dtmd/temper", bin: "temper", name: "workspace-temper" });
  const h = harness({
    members: [workspaceTemper],
    require: {
      "rules-load": {
        prose: "the rules load and the skill fires",
        verifier: telemetry(["InstructionsLoaded", "SkillInvoked"], { tool: workspaceTemper }),
      },
      "skill-fires": { prose: "the skill fires", verifier: telemetry(["SkillInvoked"], { tool: workspaceTemper }) },
    },
  });

  const seam = JSON.parse(emit(h).seam);
  const address = "root/tool/workspace-temper";
  assert.deepEqual(
    seam.declarations.registrations.map((r: { key: string; fields: [string, unknown][] }) => [
      r.key,
      Object.fromEntries(r.fields).hooks,
    ]),
    [
      ["InstructionsLoaded", [{ type: "command", "temper:tap-tool": address, "temper:tap-declaration": "rules-load" }]],
      ["PostToolUse", [{ type: "command", "temper:tap-tool": address, "temper:tap-declaration": "rules-load" }]],
    ],
  );
});

test("telemetry declarations sharing a tap but reaching different tools each carry theirs, named, to the engine", () => {
  // Whether a declared tool and an undeclared one agree is the engine's rendering, so the
  // SDK neither refuses nor picks: one handler per distinct tool, each named for the first
  // declaration reaching it, and the engine merges or refuses (`src/drift.rs`).
  const script = tool({ file: "bin/temper" });
  const h = harness({
    members: [script],
    require: {
      a: { prose: "a", verifier: telemetry(["SkillInvoked"], { tool: script }) },
      b: { prose: "b", verifier: telemetry(["SkillInvoked"]) },
      c: { prose: "c", verifier: telemetry(["SkillInvoked"]) },
    },
  });
  const seam = JSON.parse(emit(h).seam);
  assert.deepEqual(
    seam.declarations.registrations.map((r: { key: string; fields: [string, unknown][] }) => [
      r.key,
      Object.fromEntries(r.fields).hooks,
    ]),
    [
      [
        "PostToolUse",
        [
          { type: "command", "temper:tap-tool": "root/tool/temper", "temper:tap-declaration": "a" },
          { type: "command", "temper:tap-tool": null, "temper:tap-declaration": "b" },
        ],
      ],
    ],
  );
});

test("a telemetry declaration reaching a tool the harness does not compose is refused at emit", () => {
  const stray = tool({ system: "temper" });
  const h = harness({
    members: [],
    require: { a: { prose: "a", verifier: telemetry(["SkillInvoked"], { tool: stray }) } },
  });
  assert.throws(() => emit(h), /does not compose/);
});

test("a hook() carrying two handlers is one registration row — one call, one matcher group", () => {
  // The group is the member grain (0075): however many handlers a group fires, it is one
  // row at one address, and the handlers are its `hooks` array keyed by position.
  const h = harness({
    members: [
      hook({
        event: "PostToolUse",
        matcher: "Edit|Write",
        hooks: [
          { type: "command", command: "cargo fmt --quiet" },
          { type: "command", command: "temper check ." },
        ],
      }),
    ],
  });

  assert.deepEqual(emit(h).registrations, [
    {
      kind: "hook",
      key: "PostToolUse",
      collectionAddress: { manifest: "settings.json", keyPath: "hooks.<Event>" },
      fields: [
        ["matcher", "Edit|Write"],
        [
          "hooks",
          [
            { type: "command", command: "cargo fmt --quiet" },
            { type: "command", command: "temper check ." },
          ],
        ],
      ],
    },
  ]);
});

test("a tap hook joins an authored group at the same (event, matcher) as a further handler, never a second row", () => {
  // 0075's second consequence. `SkillInvoked` taps `PostToolUse`/`Skill`; the program
  // already authors a group at exactly that pair, so the synthesized handler appends to it
  // — one group on the wire, two handlers — while the `InstructionsLoaded` tap, whose pair
  // nothing claims, still mints a row of its own.
  const h = harness({
    members: [
      hook({ event: "PostToolUse", matcher: "Skill", hooks: [{ type: "command", command: "note the skill" }] }),
    ],
    require: {
      "skills-fire": {
        prose: "the coordinate skill fires and the rules load",
        verifier: telemetry(["SkillInvoked", "InstructionsLoaded"]),
      },
    },
  });

  const result = emit(h);
  assert.deepEqual(result.registrations, [
    {
      kind: "hook",
      key: "PostToolUse",
      collectionAddress: { manifest: "settings.json", keyPath: "hooks.<Event>" },
      fields: [
        ["matcher", "Skill"],
        [
          "hooks",
          [
            { type: "command", command: "note the skill" },
            { type: "command", "temper:tap-tool": null, "temper:tap-declaration": "skills-fire" },
          ],
        ],
      ],
    },
    {
      kind: "hook",
      key: "InstructionsLoaded",
      collectionAddress: { manifest: "settings.json", keyPath: "hooks.<Event>" },
      fields: [
        ["matcher", ".*"],
        ["hooks", [{ type: "command", "temper:tap-tool": null, "temper:tap-declaration": "skills-fire" }]],
      ],
    },
  ]);

  // The seam payload carries the joined rows, not a second `PostToolUse` group — the
  // public view and the wire read one merged home (`declarations.ts`).
  const seam = JSON.parse(result.seam);
  assert.deepEqual(
    seam.declarations.registrations.map((r: { key: string; fields: [string, unknown][] }) => [
      r.key,
      (Object.fromEntries(r.fields).hooks as unknown[]).length,
    ]),
    [
      ["PostToolUse", 2],
      ["InstructionsLoaded", 1],
    ],
  );

  // Emitting the same harness twice is byte-identical: the join copies the authored array
  // rather than appending into the composing program's own value.
  assert.deepEqual(emit(h).registrations, result.registrations);
});

test("two matcher groups on one event are two members at one collection key", () => {
  // 0074's split. The group is the member, and one event keys every group under it, so
  // the member's name joins the matcher's authored bytes onto the event while the row
  // keeps keying `hooks.<Event>` — where the group still writes. On the bare-event name
  // these two were one address twice.
  const onWrite = hook({
    event: "PostToolUse",
    matcher: "Edit|Write",
    hooks: [{ type: "command", command: "cargo fmt --quiet" }],
  });
  const onShell = hook({
    event: "PostToolUse",
    matcher: "Bash",
    hooks: [{ type: "command", command: "temper guard ." }],
  });
  const onOpen = hook({ event: "SessionStart", hooks: [{ type: "command", command: "temper check ." }] });

  assert.deepEqual(
    [onWrite.name, onShell.name, onOpen.name],
    ["PostToolUse:Edit|Write", "PostToolUse:Bash", "SessionStart"],
    "the matcher rides the name verbatim; a group binding none keeps the bare event",
  );

  // The rows key the event, and the two `PostToolUse` groups stay in authored order —
  // the order Claude Code loads the event's array in.
  const result = emit(harness({ members: [onWrite, onShell, onOpen] }));
  assert.deepEqual(
    result.registrations.map((r) => [r.key, r.fields.find(([f]) => f === "matcher")?.[1]]),
    [
      ["PostToolUse", "Edit|Write"],
      ["PostToolUse", "Bash"],
      ["SessionStart", undefined],
    ],
  );
});

test("hook() refuses a matcher carrying the address grammar's separator", () => {
  // The name is the first segment of every address beneath the member, so a `/` in the
  // matcher re-seats the group's handlers under an address naming something else.
  assert.throws(
    () =>
      hook({
        event: "PostToolUse",
        matcher: "Edit/Write",
        hooks: [{ type: "command", command: "cargo fmt --quiet" }],
      }),
    /matcher `Edit\/Write` carries a `\//,
  );
  // A `/`-free matcher is untouched — `|` and `,` are ordinary bytes in a name.
  assert.equal(
    hook({ event: "PostToolUse", matcher: "Edit, Write", hooks: [{ type: "command", command: "x" }] }).name,
    "PostToolUse:Edit, Write",
  );
});

test("a script verifier synthesizes no tap hook", () => {
  const result = emit(fullHarness());
  assert.deepEqual(result.registrations, []);
});

test("tap hook dedup key is collision-safe: distinct (event, matcher) pairs produce distinct keys", () => {
  // Two distinct pairs that would alias under bare string concatenation
  // (e.g., "Foo" + "BarBaz" → "FooBarBaz" vs "FooBar" + "Baz" → "FooBarBaz")
  // must produce different keys under the JSON.stringify construction.
  const key1 = buildTapHookDedupeKey("Foo", "BarBaz");
  const key2 = buildTapHookDedupeKey("FooBar", "Baz");
  assert.notEqual(key1, key2, "Distinct (event, matcher) pairs must produce distinct dedup keys");

  // Additional cases to confirm the construction is collision-safe.
  const key3 = buildTapHookDedupeKey("A", "BC");
  const key4 = buildTapHookDedupeKey("AB", "C");
  assert.notEqual(key3, key4, "Additional pair should also produce distinct keys");

  // Same pair should always produce the same key.
  const key5 = buildTapHookDedupeKey("Test", ".*");
  const key6 = buildTapHookDedupeKey("Test", ".*");
  assert.equal(key5, key6, "Identical pairs should produce identical keys");
});

// ---------------------------------------------------------------------------
// Memory — a frontmatterless kind carries an empty fields list.
// ---------------------------------------------------------------------------

test("a module-carried memory member carries no frontmatter fields", () => {
  const claudeBody = "# Project\n\nThe house rules Claude reads each session.\n";
 const h = harness({
 members: [
      memory({
        name: "CLAUDE",
        prose: text`
          # Project

          The house rules Claude reads each session.
        `,
      }),
 ],
 });

  const result = emit(h);
  assert.deepEqual(authoredMembers(result.members).map((m) => m.name), ["CLAUDE"]);
  const member = result.members[0]!;
  assert.equal(member.body, claudeBody);
  assert.deepEqual(member.fields, []);
});

test("a duplicate kind:name across composed members refuses loud", () => {
  // Two members sharing the same kind and name is a collision — the identity
  // index must be unique. The emit must throw naming the colliding key.
  const h = harness({
    members: [
      rule({
        name: "rust",
        paths: ["src/**/*.rs"],
        prose: text`
          # Rust conventions

          Clippy clean.
        `,
      }),
      rule({
        name: "rust",
        paths: ["benches/**/*.rs"],
        prose: text`
          # Rust (benches)

          Also clippy clean.
        `,
      }),
    ],
  });

  assert.throws(
    () => emit(h),
    /duplicate identity key `rule:rust`/,
    "emit must refuse loud on duplicate kind:name, naming the key",
  );
});

test("two hook members on one event share an address and both emit — a registration address is a group key, not a file", () => {
  // Claude Code admits any number of matcher groups per event, so a harness
  // authoring two `PostToolUse` hooks is the documented shape, not a collision.
  // 0.0.16 refused it at the identity table; the table refuses projected
  // members only (a duplicate file), and a registration address keeps its
  // last composed member (the `(hook-member-identity)` fork owns the rest).
  const h = harness({
    members: [
      hook({ event: "PostToolUse", matcher: "Edit|Write", hooks: [{ type: "command", command: "cargo fmt" }] }),
      hook({ event: "PostToolUse", matcher: "Bash", hooks: [{ type: "command", command: "temper check ." }] }),
    ],
  });

  const result = emit(h);

  assert.deepEqual(authoredMembers(result.members), []);
  assert.deepEqual(
    result.registrations.map((row) => [row.kind, row.key, Object.fromEntries(row.fields).matcher]),
    // Kind-then-key sorted, and rows sharing a key keep their authored order.
    [
      ["hook", "PostToolUse", "Edit|Write"],
      ["hook", "PostToolUse", "Bash"],
    ],
  );
});

// ---------------------------------------------------------------------------
// Guidance rules — a guided corpus kind's counsel projects as a path-scoped rule over its
// locus, synthesized like the tap hooks; a shipped built-in the program only imports
// projects none.
// ---------------------------------------------------------------------------

const SPEC_COUNSEL = "State one claim per section; cite the decision that settled it.";

const specDoc = kind<{ readonly title?: string }>({
  name: "spec-doc",
  locus: { kind: "at", root: "specs", glob: "**/*.md" },
  format: "yaml-frontmatter",
  unitShape: "file",
  registration: [{ via: "always" }],
  guidance: SPEC_COUNSEL,
});

function guidanceRuleMembers(result: ReturnType<typeof emit>) {
  return result.members.filter((member) => member.kind === "rule" && member.name.startsWith("temper-guidance-"));
}

test("a guided custom kind emits one rule whose paths are its locus and whose body is its guidance", () => {
  const result = emit(harness({ members: [specDoc({ name: "intent", prose: text`# Intent` })] }));

  const rules = guidanceRuleMembers(result);
  assert.equal(rules.length, 1);
  assert.equal(rules[0]!.name, "temper-guidance-spec-doc");
  assert.deepEqual(rules[0]!.fields, [["paths", ["specs/**/*.md"]]]);
  assert.equal(rules[0]!.body, SPEC_COUNSEL);
  // The rule reaches the lock as a member of the built-in `rule` kind, which is now in play.
  assert.ok(result.declarations.kinds.some((row) => row.name === "rule"));
});

test("a guided kind with no member yet still projects its rule — the counsel teaches before the first document", () => {
  const result = emit(harness({ members: [], expect: [{ kind: specDoc, clauses: [] }] }));
  assert.deepEqual(
    guidanceRuleMembers(result).map((member) => member.name),
    ["temper-guidance-spec-doc"],
  );
});

test("importing a built-in unrelocated emits no guidance rule, though the built-in carries guidance", () => {
  assert.ok(rule.facts.guidance !== undefined && memory.facts.guidance !== undefined);
  const result = emit(
    harness({
      members: [
        rule({ name: "rust", prose: text`# Rust` }),
        memory({ name: "root", prose: text`# Root` }),
        skill({ name: "coordinate", description: "Coordinate the work.", prose: text`# Coordinate` }),
      ],
    }),
  );
  assert.deepEqual(guidanceRuleMembers(result), []);
});

test("a relocated built-in projects the guidance its relocation declares over its locus", () => {
  const counsel = "Lead with the trigger; a skill nobody invokes is dead weight.";
  const guidedSkill = relocate<Skill>(skill, {
    guidance: counsel,
    fieldGuidance: { description: "Say when to use it and when not to." },
  });
  const result = emit(
    harness({
      members: [guidedSkill({ name: "coordinate", description: "Coordinate the work.", prose: text`# Coordinate` })],
    }),
  );
  const rules = guidanceRuleMembers(result);
  assert.deepEqual(
    rules.map((member) => member.name),
    ["temper-guidance-skill"],
  );
  assert.deepEqual(rules[0]!.fields, [["paths", ["**/.claude/skills/*/SKILL.md"]]]);
  // The relocation's counsel alone — never the built-in's own shipped guidance.
  assert.ok(skill.facts.guidance !== undefined && !rules[0]!.body.includes(skill.facts.guidance));
  assert.equal(rules[0]!.body, `${counsel}\n\n## Fields\n\n- \`description\`: Say when to use it and when not to.`);
});

test("a relocation declaring no guidance projects none of its built-in's shipped counsel", () => {
  assert.ok(rule.facts.guidance !== undefined);
  const decisionRule = relocate<Rule>(rule, { locus: { root: "decisions", glob: "*.md" } });
  const result = emit(harness({ members: [decisionRule({ name: "0001-pick", prose: text`# Pick` })] }));
  assert.deepEqual(guidanceRuleMembers(result), []);
});

test("a relocation adding exclusions to a built-in replaces it beside a member built from the built-in", () => {
  const scopedRule = relocate<Rule>(rule, { exclude: [".claude/rules/fixtures"] });
  // Either arrival order: the member names the built-in, the binding the relocation.
  for (const program of [
    harness({
      members: [rule({ name: "style", prose: text`# Style` })],
      expect: [{ kind: scopedRule, clauses: [] }],
    }),
    harness({
      members: [scopedRule({ name: "style", prose: text`# Style` })],
      expect: [{ kind: rule, clauses: [] }],
    }),
  ]) {
    const result = emit(program);
    assert.deepEqual(
      authoredMembers(result.members).map((member) => [member.kind, member.name]),
      [["rule", "style"]],
    );
    // The one `rule` row is the relocation's: its exclusion governs the member.
    const rows = result.declarations.kinds.filter((row) => row.name === "rule");
    assert.equal(rows.length, 1);
    assert.deepEqual(rows[0]!.exclude, [".claude/rules/fixtures"]);
  }
});

test("two relocations of one built-in excluding different paths still refuse", () => {
  const fixturesRule = relocate<Rule>(rule, { exclude: [".claude/rules/fixtures"] });
  const vendorRule = relocate<Rule>(rule, { exclude: [".claude/rules/vendor"] });
  assert.throws(
    () =>
      emit(
        harness({
          members: [fixturesRule({ name: "style", prose: text`# Style` })],
          expect: [{ kind: vendorRule, clauses: [] }],
        }),
      ),
    /two relocations of kind `rule` are in play/,
  );
});

test("an embedded guided kind's rule scopes over the loci of the hosts that admit it, stated once", () => {
  const counsel = "A decision states its rationale, not just its verdict.";
  const guidedDecision = kind<Record<never, never>>({
    name: "guided-decision",
    locus: { kind: "embedded" },
    unitShape: "file",
    guidance: counsel,
  });
  const result = emit(
    harness({
      members: [],
      expect: [
        { kind: memory, clauses: [] },
        { kind: specDoc, clauses: [] },
      ],
      admit: [
        { host: memory, admits: [guidedDecision] },
        { host: specDoc, admits: [guidedDecision] },
      ],
    }),
  );
  const rule = guidanceRuleMembers(result).find((member) => member.name === "temper-guidance-guided-decision");
  assert.ok(rule, "the embedded kind's counsel projects one rule");
  assert.deepEqual(rule.fields, [["paths", ["**/AGENTS.md", "**/CLAUDE.md", "specs/**/*.md"]]]);
  assert.equal(rule.body, counsel);
});

test("an embedded guided kind nothing hosts projects no rule — it has no locus to scope one over", () => {
  const orphan = kind<Record<never, never>>({
    name: "orphan",
    locus: { kind: "embedded" },
    unitShape: "file",
    guidance: "Never reaches a document.",
  });
  const result = emit(harness({ members: [], expect: [{ kind: orphan, clauses: [] }] }));
  assert.deepEqual(guidanceRuleMembers(result), []);
});

test("every emit carries the temper-sdk rule, scoped over the program directory, whose body is the SDK counsel", () => {
  for (const program of [harness({ members: [] }), harness({ members: [specDoc({ name: "intent" })] })]) {
    const counsel = emit(program).members.filter((member) => member.name === "temper-sdk");
    assert.equal(counsel.length, 1);
    assert.equal(counsel[0]!.kind, "rule");
    assert.deepEqual(counsel[0]!.fields, [["paths", [".temper/**"]]]);
    assert.equal(counsel[0]!.body, SDK_COUNSEL);
  }
});

test("the SDK counsel stays within about 1k tokens", () => {
  // Four bytes a token is the conventional English estimate.
  assert.ok(Buffer.byteLength(SDK_COUNSEL) <= 4096, `${Buffer.byteLength(SDK_COUNSEL)} bytes`);
});

test("an authored rule at the SDK counsel rule's name refuses loud", () => {
  const h = harness({ members: [rule({ name: "temper-sdk", prose: text`# Mine` })] });
  assert.throws(() => emit(h), /rule `temper-sdk`: the name is the SDK counsel rule temper synthesizes/);
});

test("an authored rule at a synthesized guidance rule's name refuses loud", () => {
  const h = harness({
    members: [specDoc({ name: "intent" }), rule({ name: "temper-guidance-spec-doc", prose: text`# Mine` })],
  });
  assert.throws(() => emit(h), /rule `temper-guidance-spec-doc`: the name is the guidance rule temper synthesizes/);
});

test("a kind's field guidance rides its guidance rule beside the kind's own counsel, in authored order", () => {
  const guidedSpec = kind<{ readonly title?: string; readonly status?: string }>({
    name: "guided-spec",
    locus: { kind: "at", root: "specs", glob: "**/*.md" },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [{ via: "always" }],
    guidance: SPEC_COUNSEL,
    fieldGuidance: {
      title: "Name the claim, not the topic.",
      status: "Draft until a decision cites it.",
    },
  });
  const result = emit(harness({ members: [guidedSpec({ name: "intent" })] }));
  const rule = guidanceRuleMembers(result).find((member) => member.name === "temper-guidance-guided-spec");
  assert.ok(rule, "the guided kind projects its rule");
  assert.equal(
    rule.body,
    `${SPEC_COUNSEL}\n\n## Fields\n\n` +
      "- `title`: Name the claim, not the topic.\n" +
      "- `status`: Draft until a decision cites it.",
  );
});

test("a kind carrying only field guidance still projects its rule", () => {
  const fieldOnly = kind<{ readonly title?: string }>({
    name: "field-only",
    locus: { kind: "at", root: "docs", glob: "*.md" },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [{ via: "always" }],
    fieldGuidance: { title: "Name the claim, not the topic." },
  });
  const result = emit(harness({ members: [], expect: [{ kind: fieldOnly, clauses: [] }] }));
  const rules = guidanceRuleMembers(result);
  assert.deepEqual(
    rules.map((member) => member.name),
    ["temper-guidance-field-only"],
  );
  assert.deepEqual(rules[0]!.fields, [["paths", ["docs/*.md"]]]);
  assert.equal(rules[0]!.body, "## Fields\n\n- `title`: Name the claim, not the topic.");
});

test("field guidance naming a field the kind's surface lacks does not type-check", () => {
  const facts = {
    name: "mistyped",
    locus: { kind: "at", root: "docs", glob: "*.md" },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [{ via: "always" }],
  } as const;
  kind<{ readonly title?: string }>({
    ...facts,
    // @ts-expect-error `titel` is not a field of the surface — counsel binds to a field that exists.
    fieldGuidance: { titel: "Never compiles." },
  });
  kind<Record<never, never>>({
    ...facts,
    // @ts-expect-error a surface with no fields admits no field counsel at all.
    fieldGuidance: { title: "Never compiles." },
  });
});

test("a guidance rule carries the requirements and edge intent at both endpoint kinds' loci", () => {
  const standard = kind<{ readonly owner?: string }>({
    name: "standard",
    locus: { kind: "at", root: "standards", glob: "*.md" },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [{ via: "always" }],
    edgeFields: [{ field: "owner", to: [skill] }],
    fieldGuidance: { owner: "The skill that keeps this standard current." },
  });
  const result = emit(
    harness({
      members: [
        skill({
          name: "standards",
          description: "Use when touching code standards.",
          prose: text`# Standards`,
          satisfies: ["code-standards"],
        }),
        standard({ name: "naming", owner: "standards" }),
      ],
      require: {
        "code-standards": { prose: "One skill owns the code standards.", kind: skill },
        "release-notes": { prose: "A skill writes the release notes.", kind: skill, required: false },
      },
    }),
  );
  const rules = guidanceRuleMembers(result);
  assert.deepEqual(
    rules.map((member) => member.name),
    ["temper-guidance-skill", "temper-guidance-standard"],
  );
  const [skillRule, standardRule] = rules;
  // An imported built-in's rule carries the program's contracts alone — none of its shipped counsel.
  assert.equal(
    skillRule!.body,
    "## Edges\n\n" +
      "- `standard`.`owner` → here: The skill that keeps this standard current.\n\n" +
      "## Requirements\n\n" +
      "- `code-standards` (kind `skill`): One skill owns the code standards.\n" +
      "  Satisfied by `skill:standards`.\n" +
      "- `release-notes` (kind `skill`): A skill writes the release notes.\n" +
      "  No member satisfies it yet.",
  );
  assert.equal(
    standardRule!.body,
    "## Edges\n\n- `owner` → `skill`: The skill that keeps this standard current.",
  );
  assert.deepEqual(standardRule!.fields, [["paths", ["standards/*.md"]]]);
});

test("extend(skill, { template: topic }) lowers: the host names the nested subkind as its file child", () => {
  const topic = sdk.extend<SupportingDoc, SupportingDoc>(builtinSupportingDoc, {
    name: "topic",
    guidance: "one step of a procedure",
  });
  const procedure = sdk.extend<Skill, Skill>(skill, { name: "procedure", template: topic });
  const deploy = procedure({ name: "deploy", description: "Use when deploying." });
  const result = emit(harness({ members: [deploy, topic({ name: "steps", host: deploy, prose: text`# Steps` })] }));

  const hostRow = result.declarations.kinds.find((k) => k.name === "procedure")!;
  assert.equal(hostRow.base, "skill");
  assert.deepEqual(hostRow.templates, [{ kind: "topic", path: "*.md" }]);
  // The subkind child governs no locus: its host's template is its whole placement.
  const childRow = result.declarations.kinds.find((k) => k.name === "topic")!;
  assert.equal(childRow.base, "supporting-doc");
  assert.equal(childRow.locus_root, undefined);
  assert.equal(childRow.locus_glob, undefined);
  assert.equal(childRow.guidance, "one step of a procedure");
  const child = result.members.find((m) => m.kind === "topic")!;
  assert.equal(child.host, "procedure:deploy");
  assert.equal(child.body, "# Steps");
  // The built-in skill keeps its own supporting-doc layer.
  assert.equal(skill.facts.templates?.[0]?.kind, builtinSupportingDoc);

  // Named by its host's template, the subkind is in play with no member of its own.
  const bare = compileDeclarations(harness({ members: [deploy] }));
  assert.equal(bare.kinds.find((k) => k.name === "topic")?.base, "supporting-doc");
});

test("a nested subkind declares no locus, and a host's template names a subkind of a layer it templates", () => {
  assert.throws(
    () =>
      sdk.extend<SupportingDoc, SupportingDoc>(builtinSupportingDoc, {
        name: "topic",
        locus: { root: ".claude/skills", glob: "*/*.md" },
      }),
    /placed by its host's template, so its subkind declares no locus/,
  );
  const topic = sdk.extend<SupportingDoc, SupportingDoc>(builtinSupportingDoc, { name: "topic" });
  assert.throws(
    () => sdk.extend<Rule, Rule>(rule, { name: "standard", template: topic }),
    /the host templates no `supporting-doc` layer/,
  );
  assert.throws(
    () => sdk.extend<Skill, Skill>(skill, { name: "procedure", template: builtinSupportingDoc }),
    /extends no kind/,
  );
});

test("extend accepts an embedded base named by an extended host", () => {
  const invariant = embeddedKind<Record<never, never>>("invariant");
  const charter = kind<Record<never, never>>({
    name: "charter",
    locus: { kind: "at", root: "specs", glob: "*.md" },
    unitShape: "file",
    registration: [{ via: "always" }],
    content: { regions: [{ region: "prose" }, { region: "collection", memberKind: "invariant" }] },
  });
  const strictInvariant = sdk.extend<Record<never, never>, Record<never, never>>(invariant, {
    name: "strict-invariant",
  });
  assert.equal(strictInvariant.facts.locus.kind, "embedded");
  assert.equal(strictInvariant.facts.base, "invariant");
  const strictCharter = sdk.extend<Record<never, never>, Record<never, never>>(charter, {
    name: "strict-charter",
    locus: { root: "specs", glob: "strict-*.md" },
    template: strictInvariant,
  });
  const declarations = compileDeclarations(
    harness({ members: [strictCharter({ name: "strict-core", prose: text`# Core` })] }),
  );

  // The extended host names the subkind where its base named `invariant`.
  const hostRow = declarations.kinds.find((k) => k.name === "strict-charter")!;
  assert.equal(hostRow.base, "charter");
  assert.deepEqual(hostRow.content?.regions, [
    { region: "prose", import: undefined },
    { region: "collection", member_kind: "strict-invariant", key: undefined },
  ]);
  assert.deepEqual(hostRow.templates, [{ kind: "strict-invariant", path: undefined }]);
  // Declaring nothing of its own beyond its base, the subkind still takes a row: the
  // engine binds it to its base off that row alone.
  const childRow = declarations.kinds.find((k) => k.name === "strict-invariant")!;
  assert.equal(childRow.base, "invariant");
  assert.equal(childRow.locus_root, undefined);
  assert.equal(childRow.locus_glob, undefined);
  // The base host keeps its own collection.
  assert.equal(charter.facts.content?.regions[1]?.region === "collection" && charter.facts.content.regions[1].memberKind, "invariant");

  assert.throws(
    () =>
      sdk.extend<Record<never, never>, Record<never, never>>(invariant, {
        name: "loose-invariant",
        locus: { root: "specs", glob: "*.md" },
      }),
    /placed by its host's template, so its subkind declares no locus/,
  );
  assert.throws(
    () => sdk.extend<Rule, Rule>(rule, { name: "standard", template: strictInvariant }),
    /the host templates no `invariant` layer/,
  );
});

test("a two-template locus lists both templates and places each member at the template its name fits", () => {
  // A kind of its own at two any-depth templates; a citation from one memory member
  // renders where each member of it lands.
  const memo = kind<object>({
    name: "memo",
    locus: { kind: "at", root: ".", glob: ["**/CLAUDE.md", "**/AGENTS.md"] },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [],
  });
  const citation = kind<object>(
    {
      name: "memo-citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [memo] }],
    },
    { render: (value) => `See ${value.targets.source.path}.` },
  );
  const h = harness({
    members: [
      memo({ name: "apps:web:AGENTS", location: "apps/web/AGENTS.md", prose: text`# Web` }),
      memory({
        name: "CLAUDE",
        prose: blocks(
          embeddedMemberValue({ kind: citation, key: "web", leaves: { source: "memo:apps:web:AGENTS" } }),
        ),
      }),
    ],
    admit: [{ host: memory, admits: [citation] }],
  });

  const result = emit(h);
  assert.equal(result.members.find((m) => m.name === "CLAUDE")!.body, "See apps/web/AGENTS.md.\n");
  const row = result.declarations.kinds.find((k) => k.name === "memo")!;
  assert.deepEqual(row.locus_glob, ["**/CLAUDE.md", "**/AGENTS.md"]);
});

test("a nested member places at its declared location and carries it on its payload row", () => {
  const citation = kind<object>(
    {
      name: "located-citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [skill] }],
    },
    { render: (value) => `See ${value.targets.source.path}.` },
  );
  const location = "apps/web/.claude/skills/deploy/SKILL.md";
  const h = harness({
    members: [
      skill({ name: "apps:web:deploy", location, description: "Use when deploying the web app.", prose: text`# Deploy` }),
      memory({ name: "CLAUDE", prose: blocks(embeddedMemberValue({ kind: citation, key: "web", leaves: { source: "skill:apps:web:deploy" } })) }),
    ],
    admit: [{ host: memory, admits: [citation] }],
  });

  const result = emit(h);
  assert.equal(result.members.find((m) => m.name === "CLAUDE")!.body, `See ${location}.\n`);
  const nested = result.members.find((m) => m.name === "apps:web:deploy")!;
  assert.equal(nested.location, location);
  // The frontmatter name is the name less the prefix the location spells.
  assert.deepEqual(nested.fields[0], ["name", "deploy"]);
});

test("a member no template can place whole without a declared location is refused at emit", () => {
  const citation = kind<object>(
    {
      name: "unplaced-citation",
      locus: { kind: "embedded" },
      unitShape: "file",
      edgeFields: [{ field: "source", to: [memory] }],
    },
    { render: (value) => `See ${value.targets.source.path}.` },
  );
  const h = harness({
    members: [
      memory({ name: "apps:web:CLAUDE", prose: text`# Web` }),
      memory({ name: "CLAUDE", prose: blocks(embeddedMemberValue({ kind: citation, key: "web", leaves: { source: "memory:apps:web:CLAUDE" } })) }),
    ],
    admit: [{ host: memory, admits: [citation] }],
  });
  assert.throws(() => emit(h), /declares no location and no template places its name whole/);
});

test("a location that does not spell the name's prefix is refused at construction", () => {
  assert.throws(
    () => skill({ name: "apps:api:deploy", location: "apps/web/.claude/skills/deploy/SKILL.md", description: "Use when deploying.", prose: text`# Deploy` }),
    /spells the identity prefix `apps:web`/,
  );
});
