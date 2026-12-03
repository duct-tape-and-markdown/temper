/**
 * The built-in default contracts: every default contract exported from `claude-code.ts` is a
 * well-formed clause array, and every clause carries guidance and a dated `cite` — the
 * auditability guarantee a maintained default contract exists to keep. The provider face's
 * non-kind exports are pinned present here too, the gate commands included.
 */

import assert from "node:assert/strict";
import { test } from "node:test";

import type { Clause, Harness, Prose } from "../src/index.js";
import { blocks, embeddedMemberValue, extend, harness, kind, relocate, requirement, span } from "../src/index.js";
import { emit } from "../src/emit.js";
import { compileDeclarations } from "../src/declarations.js";
import type { KindFacts, Member } from "../src/kind.js";
import { manifestOf } from "../src/kind.js";
// The provider face's own tap-registration builder — internal to the SDK (`tapHookRows`
// is its one caller), so the test reaches the module rather than the public subpath.
import { tapHookRegistration } from "../src/builtins.js";
import type { Handler, Hook, Memory, Rule, Skill } from "../src/claude-code.js";
import {
  tool,
  toolDefaultContract,
  agent,
  agentDefaultContract,
  command,
  commandDefaultContract,
  gateHook,
  handler,
  handlerDefaultContract,
  hook,
  hookDefaultContract,
  installedPlugin,
  installedPluginDefaultContract,
  knownMarketplace,
  knownMarketplaceDefaultContract,
  marketplace,
  marketplaceDefaultContract,
  mcp,
  mcpDefaultContract,
  mcpServer,
  mcpServerDefaultContract,
  memory,
  memoryDefaultContract,
  memoryLocal,
  memoryLocalDefaultContract,
  outputStyle,
  outputStyleDefaultContract,
  pluginManifest,
  pluginManifestDefaultContract,
  rule,
  ruleDefaultContract,
  settings,
  settingsDefaultContract,
  settingsLocal,
  settingsLocalDefaultContract,
  skill,
  skillDefaultContract,
  supportingDoc,
  supportingDocDefaultContract,
  text,
} from "../src/claude-code.js";

/**
 * Every shipped default contract, derived from the built-in kinds rather than listed: each
 * kind value either face exports (anything carrying `facts`) pairs with its
 * `<export>DefaultContract`, so a kind added without one fails here, and so does one whose
 * contract this file forgot to name. The root's is the one contract no kind carries.
 */
async function shippedContracts(): Promise<ReadonlyArray<readonly [string, readonly Clause[]]>> {
  const faces: ReadonlyArray<Record<string, unknown>> = [
    await import("../src/claude-code.js"),
    await import("../src/index.js"),
  ];
  const exported = (name: string): unknown => faces.find((face) => name in face)?.[name];
  const kinds = new Set<string>();
  for (const face of faces) {
    for (const [name, value] of Object.entries(face)) {
      if (typeof value === "function" && "facts" in value) kinds.add(name);
    }
  }
  assert.ok(kinds.size >= 21, `found only ${kinds.size} built-in kinds`);
  const contracts: Array<readonly [string, readonly Clause[]]> = [];
  for (const name of [...kinds].sort()) {
    const label = `${name}DefaultContract`;
    const contract = exported(label);
    assert.ok(Array.isArray(contract), `built-in kind \`${name}\` exports no \`${label}\``);
    contracts.push([label, contract as readonly Clause[]]);
  }
  const { rootDefaultContract } = await import("../src/index.js");
  contracts.push(["rootDefaultContract", rootDefaultContract]);
  return contracts;
}

/** Every clause of a contract, a `when` clause's body included. */
function* clausesOf(contract: readonly Clause[]): Generator<Clause> {
  for (const entry of contract) {
    yield entry;
    if (entry.when_body) yield* clausesOf(entry.when_body);
  }
}

const RETRIEVED = /retrieved (\d{4}-\d{2}-\d{2})/g;

test("every shipped default contract is a well-formed clause array", async () => {
  for (const [, contract] of await shippedContracts()) {
    for (const entry of clausesOf(contract)) {
      assert.ok(entry.predicate && typeof entry.predicate.key === "string" && entry.predicate.key.length > 0);
      assert.ok(entry.severity === "required" || entry.severity === "advisory");
    }
  }
});

test("every shipped clause carries guidance and a cite dated by its retrieval", async () => {
  const today = new Date().toISOString().slice(0, 10);
  for (const [label, contract] of await shippedContracts()) {
    for (const [position, entry] of [...clausesOf(contract)].entries()) {
      const at = `${label}[${position}] \`${entry.predicate.key}\`${entry.predicate.field ? ` on \`${entry.predicate.field}\`` : ""}`;
      assert.ok(typeof entry.guidance === "string" && entry.guidance.trim().length > 0, `${at} carries no guidance`);
      assert.ok(typeof entry.cite === "string" && entry.cite.length > 0, `${at} is uncited`);
      const dates = [...entry.cite.matchAll(RETRIEVED)].map((match) => match[1]);
      assert.ok(dates.length > 0, `${at}'s cite names no \`retrieved YYYY-MM-DD\` date: ${entry.cite}`);
      for (const date of dates) {
        const parsed = new Date(`${date}T00:00:00Z`);
        assert.ok(
          !Number.isNaN(parsed.getTime()) && parsed.toISOString().slice(0, 10) === date,
          `${at}'s cite carries an impossible date \`${date}\``,
        );
        assert.ok(date <= today, `${at}'s cite is dated in the future: \`${date}\``);
      }
    }
  }
});

test("the provider face exports no gate-command string: a gate hook reaches its tool", async () => {
  // A gate hook member is `gateHook(...)`; the engine renders its command, so a command
  // string is never an author surface.
  const face = await import("../src/claude-code.js");
  for (const retired of ["GUARD_COMMAND", "SESSION_START_COMMAND"]) {
    assert.equal(retired in face, false, `\`${retired}\` is still exported`);
  }
  const root = await import("../src/index.js");
  for (const retired of ["GUARD_COMMAND", "SESSION_START_COMMAND"]) {
    assert.equal(retired in root, false, `\`${retired}\` is still exported from the root`);
  }
});

test("skillDefaultContract carries the skill kind's decidable clauses, name-first", () => {
  assert.equal(skillDefaultContract.length, 16);
  assert.equal(skillDefaultContract[0].predicate.key, "required");
  assert.equal(skillDefaultContract[0].predicate.field, "name");
  assert.deepEqual(
    skillDefaultContract.map((c) => c.predicate.key),
    [
      "required",
      "min-len",
      "allowed-chars",
      "max-len",
      "shape",
      "deny",
      "name-matches-dir",
      "required",
      "min-len",
      "max-len",
      "shape",
      "max-len",
      "extent",
      "forbidden-keys",
      "glob-valid",
      "mention-reachable",
    ],
  );
  // The `mention-reachable` clause ranges over the `paths` scope.
  assert.equal(skillDefaultContract[15].predicate.key, "mention-reachable");
  assert.equal(skillDefaultContract[15].predicate.field, "paths");
});

test("the root contract judges skills and commands against one listing budget", async () => {
  const { rootDefaultContract } = await import("../src/index.js");
  assert.equal(
    skillDefaultContract.some((c) => c.predicate.key === "listing"),
    false,
    "the budget spans two kinds, so no one kind's contract carries it",
  );
  const budget = rootDefaultContract.find((c) => c.predicate.key === "listing");
  assert.ok(budget, "the root contract carries a listing clause");
  assert.equal(budget.severity, "advisory");
  // The listing joins description and when_to_use, cuts each entry at 1,536 characters,
  // sums skills and commands together against the 8,000-character fallback budget, and
  // skips a member that disables model invocation.
  assert.deepEqual(budget.predicate.fields, ["description", "when_to_use"]);
  assert.deepEqual(budget.predicate.args, { entry: 1536, max: 8000 });
  assert.equal(budget.predicate.gate, "disable-model-invocation");
  assert.deepEqual(budget.predicate.values, ["skill", "command"]);
  assert.match(budget.cite ?? "", /skill-descriptions-are-cut-short/);
});

test("commandDefaultContract is empty — command frontmatter is entirely optional", () => {
  // A command is a lone markdown file whose frontmatter is entirely optional. All
  // command frontmatter is optional (code.claude.com/docs/en/slash-commands, retrieved
  // 2026-07-22), so the command kind requires no field — the forgiving legacy
  // placement. Identity comes from the file's path (not from a `name` field), and any
  // fields present are extracted as context; nothing gates the check.
  assert.deepEqual(commandDefaultContract, []);
});

test("command claims every markdown file under .claude/commands, named by its path", () => {
  // A command in a subdirectory is named by its path under `commands/`, each `/` a `:`
  // (code.claude.com/docs/en/skills, retrieved 2026-11-25) — the `path` unit shape over an
  // any-depth glob, never the stem-only `file` shape.
  assert.deepEqual(command.facts.locus, { kind: "at", root: ".claude/commands", glob: "**/*.md" });
});

test("skill claims every subdirectory's own .claude/skills folder", () => {
  // A skill nested under a subdirectory's own `.claude/skills/` loads once Claude works
  // there (code.claude.com/docs/en/skills, "Load skills in monorepos and subdirectories",
  // retrieved 2026-11-25), so the locus is any-depth from the harness root.
  assert.deepEqual(skill.facts.locus, { kind: "at", root: ".", glob: "**/.claude/skills/*/SKILL.md" });
  assert.equal(skill.facts.unitShape, "directory");
});

test("an exclude-only relocation of skill fences the fixture tree its any-depth locus reaches", () => {
  const row = skillKindRow(relocate<Skill>(skill, { exclude: ["tests/fixtures/extract_equivalence"] }));
  assert.deepEqual(row.locus_glob, ["**/.claude/skills/*/SKILL.md"]);
  assert.deepEqual(row.exclude, ["tests/fixtures/extract_equivalence"]);
});

test("the mention reachable paths guidance names a simple shell read as opening a path gate", () => {
  const clauses = [skillDefaultContract, ruleDefaultContract].map((contract) =>
    contract.find((c) => c.predicate.key === "mention-reachable"),
  );
  for (const c of clauses) {
    const guidance = c?.guidance ?? "";
    // The probed forms that open a gate, the probed forms that open none, and the
    // blind spot — never a generalized rule, and never the retired "opens none" claim.
    assert.match(guidance, /so does a simple shell read of one matching file \(`cat <path>`, `sed -n <range> <path>`\)/);
    assert.match(guidance, /a pipeline \(`cat <path> \| head`\) and a search \(`grep … <path>`\) open none/);
    assert.match(guidance, /cannot see reads made any other way/);
    assert.doesNotMatch(guidance, /shell read of a matching path, or a search tool's, opens none/);
  }
});

test("the paths gate cite carries the 2.1.333 shell read probe", () => {
  const cites = [skillDefaultContract, ruleDefaultContract].flatMap((contract) =>
    contract
      .filter((c) => c.predicate.key === "mention-reachable" || c.predicate.key === "trigger-agrees")
      .map((c) => c.cite ?? ""),
  );
  assert.equal(cites.length, 3);
  for (const cite of cites) {
    assert.match(cite, /simple single-file shell read .* opens a path gate/);
    assert.match(cite, /probed on Claude Code 2\.1\.333, 2026-12-01/);
    assert.doesNotMatch(cite, /2\.1\.281/);
  }
});

test("ruleDefaultContract forbids Cursor keys, validates path globs, budgets body size, and gates mentions", () => {
  assert.deepEqual(
    ruleDefaultContract.map((c) => c.predicate.key),
    ["forbidden-keys", "glob-valid", "when", "when", "mention-reachable", "trigger-agrees"],
  );
  assert.deepEqual(ruleDefaultContract[0].predicate.keys, ["description", "globs", "alwaysApply"]);
  // The `glob-valid` clause ranges over the one documented rules key, `paths`.
  assert.equal(ruleDefaultContract[1].predicate.field, "paths");
  // Both ends of `mention-reachable` are `paths`: the rule's own scope is the source,
  // the mentioned member's is the gate. Advisory — literal containment can be wrong, so
  // it must not block.
  assert.equal(ruleDefaultContract[4].predicate.field, "paths");
  assert.equal(ruleDefaultContract[4].predicate.gate, "paths");
  assert.equal(ruleDefaultContract[4].severity, "advisory");
  // `trigger-agrees` reads the same pair the other way: the skill's gate inside the
  // rule's scope. Advisory for the same sampled containment.
  assert.equal(ruleDefaultContract[5].predicate.field, "paths");
  assert.equal(ruleDefaultContract[5].predicate.gate, "paths");
  assert.equal(ruleDefaultContract[5].severity, "advisory");
});

test("the rule contract judges only a launch-loaded rule against the 200-line target", () => {
  // A path-scoped or nested rule loads on demand, so it is paid only where it registers.
  const budget = ruleDefaultContract[2];
  assert.equal(budget.severity, "advisory");
  assert.equal(budget.when_guard?.key, "loads");
  assert.deepEqual(budget.when_guard?.values, ["launch"]);
  assert.equal(budget.when_body?.length, 1);
  const body = budget.when_body![0];
  assert.equal(body.predicate.key, "extent");
  assert.equal(body.predicate.unit, "lines");
  assert.deepEqual(body.predicate.args, { max: 200 });
});

test("the rule contract judges an on-demand rule against the per-file truncation limit", () => {
  // Guarded on the load moment: a path-scoped or nested rule loads on demand, so only it is cut.
  const sized = ruleDefaultContract[3];
  assert.equal(sized.severity, "advisory");
  assert.equal(sized.when_guard?.key, "loads");
  assert.deepEqual(sized.when_guard?.values, ["on-demand"]);
  assert.equal(sized.when_body?.length, 1);
  const body = sized.when_body![0];
  // The smallest documented window's limit, so a passing rule is whole on every window.
  assert.equal(body.predicate.key, "extent");
  assert.equal(body.predicate.unit, "characters");
  assert.deepEqual(body.predicate.args, { max: 40_000 });
  assert.equal(body.severity, "advisory");
  assert.match(body.cite ?? "", /code\.claude\.com\/docs\/en\/memory/);
});

test("memoryDefaultContract is the size target and the on-demand per-file limit", () => {
  assert.equal(memoryDefaultContract.length, 2);
  assert.equal(memoryDefaultContract[0].predicate.key, "extent");
  assert.equal(memoryDefaultContract[0].severity, "advisory");
  const sized = memoryDefaultContract[1];
  assert.equal(sized.severity, "advisory");
  assert.equal(sized.when_guard?.key, "loads");
  assert.deepEqual(sized.when_guard?.values, ["on-demand"]);
  assert.deepEqual(sized.when_body?.[0].predicate.args, { max: 40_000 });
});

test("mcpServer is a fields-only manifest kind at the mcpServers.* collection address", () => {
  assert.equal(mcpServer.facts.shape, "fields");
  assert.equal(mcpServer.facts.unitShape, "file");
  assert.equal(mcpServer.facts.format, undefined);
  assert.deepEqual(mcpServer.facts.locus, { kind: "at", root: ".", glob: ".mcp.json" });
  assert.deepEqual(mcpServer.facts.registration, [{ via: "connection" }]);
  assert.deepEqual(mcpServer.facts.collectionAddress, {
    keyPath: "mcpServers.*",
    entryShape: "object",
  });
});

test("mcp is the committed json-document container of the mcpServers collection address", () => {
  assert.deepEqual(mcp.facts.locus, { kind: "at", root: ".", glob: ".mcp.json" });
  // No `commitment` at all is the committed class — the default, and what makes this file
  // an emit target rather than a read-in-place overlay.
  assert.equal("commitment" in mcp.facts.locus, false);
  // The whole-file JSON format routes it to the document reader, like the settings pair.
  assert.equal(mcp.facts.format, "json-document");
  // A singleton at the repository root: identity is the file stem, so no declared key names it.
  assert.equal(mcp.facts.unitShape, "file");
  assert.equal(mcp.facts.identityField, undefined);
  // It is the *container* of the `mcpServers` collection address, not a member at it — so it
  // declares no collection address of its own, and it reaches the model on no channel:
  // configuration the harness reads, the connections surfacing as `mcp-server` members.
  assert.equal(mcp.facts.collectionAddress, undefined);
  assert.equal(mcp.facts.shape, undefined);
  assert.deepEqual(mcp.facts.registration, []);
  // Same file, two faces: the container governs the document, `mcpServer` keys inside it.
  assert.equal(mcp.facts.locus.glob, manifestOf(mcpServer.facts));
});

test("registration kinds name the manifest once — in their starless locus, never their address", () => {
  const surfaces: [typeof hook.facts | typeof mcpServer.facts, string][] = [
    [hook.facts, "settings.json"],
    [mcpServer.facts, ".mcp.json"],
    [installedPlugin.facts, "settings.json"],
    [knownMarketplace.facts, "settings.json"],
  ];
  for (const [facts, manifest] of surfaces) {
    assert.equal("manifest" in (facts.collectionAddress ?? {}), false, facts.name);
    assert.equal(manifestOf(facts), manifest, facts.name);
  }
  // The registration rows still name the manifest — read off the locus, never the address.
  const declarations = compileDeclarations(
    harness({ members: [mcpServer({ name: "github", type: "http", url: "https://example.com/mcp" })] }),
  );
  const row = declarations.kinds.find((k) => k.name === "mcp-server");
  assert.deepEqual(row?.collection_address, { key_path: "mcpServers.*", entry_shape: "object" });
  assert.equal(declarations.registrations.find((r) => r.kind === "mcp-server")?.manifest, ".mcp.json");
});

test("a collection address keys inside one manifest — a starred locus is refused at the keystroke", () => {
  assert.throws(
    () =>
      kind({
        name: "wide-hook",
        locus: { kind: "at", root: ".claude", glob: "*.json" },
        unitShape: "file",
        registration: [],
        shape: "fields",
        collectionAddress: { keyPath: "hooks.<Event>", entryShape: "object" },
      }),
    /names no single file/,
  );
});

test("mcpDefaultContract is empty by construction — the one documented key is a collection address", () => {
  // `.mcp.json` documents exactly one top-level key, `mcpServers`
  // (code.claude.com/docs/en/mcp, retrieved 2026-09-29), and that key is `mcpServer`'s
  // collection address — contracted server by server by that kind, never twice here. So the
  // container has nothing decidable left to range over: empty is a declared design choice,
  // the honest encoding of a format that documents almost no contract.
  assert.deepEqual(mcpDefaultContract, []);
  assert.ok(mcpServerDefaultContract.length > 0, "the mcpServers segment is contracted by its own kind");
  // And no `closedKeys()`: the remainder is opaque residue, named rather than indicted, so a
  // key upstream adds leaves a valid committed manifest valid.
  assert.equal(
    mcpDefaultContract.some((c: Clause) => c.predicate.key === "forbidden-keys"),
    false,
  );
  // The residue channel is opened by the surface's own type — spelled flat and key-sorted
  // behind a typed half that is deliberately empty.
  const manifest = mcp({ name: ".mcp", residue: { $schema: "https://example.com/mcp.json" } });
  assert.deepEqual(manifest.fields, [["$schema", "https://example.com/mcp.json"]]);
});

test("installedPlugin is a fields-only manifest kind at the enabledPlugins.* collection address", () => {
  assert.equal(installedPlugin.facts.shape, "fields");
  assert.equal(installedPlugin.facts.unitShape, "file");
  assert.equal(installedPlugin.facts.format, undefined);
  assert.deepEqual(installedPlugin.facts.locus, { kind: "at", root: ".claude", glob: "settings.json" });
  // The entry's own presence is the channel, and the field names the gate.
  assert.deepEqual(installedPlugin.facts.registration, [{ via: "enablement", field: "enabled" }]);
  assert.deepEqual(installedPlugin.facts.collectionAddress, {
    keyPath: "enabledPlugins.*",
    entryShape: "scalar(enabled)",
  });
});

test("installedPluginDefaultContract ships empty — an assertion, not an omission", () => {
  // The format documents no gateable schema: an entry is one scalar under a key that is
  // the member's identity rather than a declared field, so an almost-empty format earns
  // an almost-empty contract rather than a clause resting on an unsettled fact.
  assert.deepEqual(installedPluginDefaultContract, []);
});

test("knownMarketplace is a fields-only manifest kind at the extraKnownMarketplaces.* collection address", () => {
  assert.equal(knownMarketplace.facts.shape, "fields");
  assert.equal(knownMarketplace.facts.unitShape, "file");
  assert.equal(knownMarketplace.facts.format, undefined);
  assert.deepEqual(knownMarketplace.facts.locus, { kind: "at", root: ".claude", glob: "settings.json" });
  // The registry entry's own presence is the channel — fieldless, and never provably dead,
  // as a connection's is.
  assert.deepEqual(knownMarketplace.facts.registration, [{ via: "registry" }]);
  assert.deepEqual(knownMarketplace.facts.collectionAddress, {
    keyPath: "extraKnownMarketplaces.*",
    entryShape: "object",
  });
});

test("knownMarketplaceDefaultContract ships empty — an assertion, not an omission", () => {
  // The `source` union and `autoUpdate` boolean are the type's to hold; the key is the
  // marketplace name, an identity rather than a declared field, so no decidable clause
  // survives that the type does not already enforce.
  assert.deepEqual(knownMarketplaceDefaultContract, []);
});

test("mcpServerDefaultContract gates the transport type and per-transport required fields via when clauses", () => {
  assert.deepEqual(
    mcpServerDefaultContract.map((c) => c.predicate.key),
    ["enum", "when", "when"],
  );

  const [typeClause, stdioWhen, remoteWhen] = mcpServerDefaultContract;

  // First clause: type must be in the documented set.
  assert.equal(typeClause.predicate.field, "type");
  assert.deepEqual(typeClause.predicate.values, [
    "stdio",
    "http",
    "streamable-http",
    "sse",
    "ws",
  ]);
  assert.equal(typeClause.severity, "required");

  // Second clause: when type is stdio, command is required.
  assert.equal(stdioWhen.predicate.key, "when");
  assert.equal(stdioWhen.when_guard?.key, "enum");
  assert.equal(stdioWhen.when_guard?.field, "type");
  assert.deepEqual(stdioWhen.when_guard?.values, ["stdio"]);
  assert.equal(stdioWhen.when_body?.length, 1);
  assert.deepEqual(stdioWhen.when_body?.[0]?.predicate, { key: "required", field: "command" });
  // Guidance claims what fires: a `type`-less entry is judged stdio, so a url-only
  // server draws this finding and is told to declare its remote `type`.
  assert.match(stdioWhen.when_body?.[0]?.guidance ?? "", /no `type` is a stdio server/);
  assert.match(stdioWhen.when_body?.[0]?.guidance ?? "", /`url` needs its remote `type`/);

  // Third clause: when type is a remote transport, url is required.
  assert.equal(remoteWhen.predicate.key, "when");
  assert.equal(remoteWhen.when_guard?.key, "enum");
  assert.equal(remoteWhen.when_guard?.field, "type");
  assert.deepEqual(remoteWhen.when_guard?.values, ["http", "streamable-http", "sse", "ws"]);
  assert.equal(remoteWhen.when_body?.length, 1);
  assert.deepEqual(remoteWhen.when_body?.[0]?.predicate, { key: "required", field: "url" });

  // All clauses are required severity.
  assert.ok(mcpServerDefaultContract.every((c) => c.severity === "required"));
});

test("the default contracts ride alongside their kinds through the claude-code subpath", () => {
  assert.equal(typeof agent, "function");
  assert.equal(typeof skill, "function");
  assert.equal(typeof command, "function");
  assert.equal(typeof rule, "function");
  assert.equal(typeof memory, "function");
  assert.equal(typeof supportingDoc, "function");
  assert.equal(typeof mcp, "function");
});

test("skill templates one file-child layer of supporting-doc at the directory's markdown", () => {
  assert.equal(skill.facts.templates?.length, 1);
  const [reference] = skill.facts.templates ?? [];
  // The child travels by import, never by string — the template holds the kind value.
  assert.equal(reference.kind, supportingDoc);
  assert.equal(reference.kind.key, "supporting-doc");
  // A file layer, so it carries the path its children sit at relative to the skill's
  // own unit: the documented `my-skill/reference.md` placement. A supporting file of
  // another type matches nothing here and stays unmodeled rather than mis-typed.
  assert.equal(reference.path, "*.md");
});

test("supporting-doc is a nested-file kind: fields-free, prose-only, channel-less, identity from the filename", () => {
  assert.deepEqual(supportingDoc.facts.locus, { kind: "nested-file" });
  // Frontmatterless — no declared format, so the whole file is body.
  assert.equal(supportingDoc.facts.format, undefined);
  // A lone file whose identity is its stem: no identityField carries the name.
  assert.equal(supportingDoc.facts.unitShape, "file");
  assert.equal(supportingDoc.facts.identityField, undefined);
  // Channel-less: it reaches the world only through the skill that references it.
  assert.equal(supportingDoc.facts.registration, undefined);
  // Fields-free, but still body-bearing — never the fields-only registration shape.
  assert.equal(supportingDoc.facts.shape, undefined);
  const member = supportingDoc({ name: "reference", host: skill({ name: "demo", description: "A host." }) });
  assert.deepEqual(member.fields, []);
});

test("handler is an embedded kind under hook's template — fields-only, channel-less, cited", () => {
  // The embedded locus, not `supporting-doc`'s `nested-file` one: the two no-glob
  // spellings `specs/model/representation.md`'s "locus" separates. A handler owns no file
  // at all; a supporting doc owns one whose path composes from its host's unit.
  assert.deepEqual(handler.facts.locus, { kind: "embedded" });
  assert.notDeepEqual(handler.facts.locus, supportingDoc.facts.locus);
  // Channel-less: a handler reaches the world only through the hook whose event fires it.
  assert.equal(handler.facts.registration, undefined);
  // Fields-only — no body slot, like its host hook.
  assert.equal(handler.facts.shape, "fields");
  // No declared artifact format: a handler is a JSON object inside its host's manifest,
  // never a document of its own.
  assert.equal(handler.facts.format, undefined);
  assert.equal(handler.facts.unitShape, "file");
  // And it cites, which is also what earns it a kind-fact row at emit: an embedded kind
  // reaches the lock only where it declares `guidance`, `cite` or `leaves`
  // (`declarations.ts`'s `kindFactKindsInPlay`).
  assert.equal(handler.facts.cite, "https://code.claude.com/docs/en/hooks (retrieved 2026-09-29)");
});

test("hook templates one embedded layer of handler — no path, unlike skill's file child", () => {
  assert.equal(hook.facts.templates?.length, 1);
  const [entry] = hook.facts.templates ?? [];
  // The child travels by import, never by string.
  assert.equal(entry.kind, handler);
  assert.equal(entry.kind.key, "handler");
  // An embedded layer carries no `path`: its children live in the host's body and own no
  // unit. `skill`'s `*.md` supporting-doc layer is the file-child counter-example.
  assert.equal(entry.path, undefined);
  assert.equal(skill.facts.templates?.[0]?.path, "*.md");
});

test("hook() mints one matcher group however many handlers it fires — the group's field beside its array", () => {
  // One call, one group: the `matcher` is the group's own key and the handlers are
  // its ordered `hooks` array, so a two-handler group is one member with two positions
  // rather than two members at one address.
  const guard = hook({
    event: "PreToolUse",
    matcher: "Write|Edit",
    hooks: [
      { type: "command", command: "temper guard ." },
      { type: "http", url: "https://example.com/audit", timeout: 5 },
    ],
  });

  assert.deepEqual(guard.fields, [
    ["matcher", "Write|Edit"],
    [
      "hooks",
      [
        { type: "command", command: "temper guard ." },
        { type: "http", url: "https://example.com/audit", timeout: 5 },
      ],
    ],
  ]);

  // A group needs no matcher — an event carrying no tool filters nothing — and the array
  // is the whole member then.
  assert.deepEqual(hook({ event: "SessionStart", hooks: [{ type: "command", command: "temper check ." }] }).fields, [
    ["hooks", [{ type: "command", command: "temper check ." }]],
  ]);
});

test("gateHook constructor defaults the tool and carries the tool it reaches across the seam", () => {
  // The member reaches a tool, never a command: its one handler spells none, and the
  // registration row carries the tool's address under the seam's reserved key for the
  // engine to render from — `null` where none is declared, so the temper package's bin is
  // the engine's one spelling of the default.
  const workspaceTemper = tool({ package: "@dtmd/temper", bin: "temper", name: "workspace-temper" });
  const sessionStart = gateHook({ event: "SessionStart" });
  const guard = gateHook({ event: "PreToolUse", matcher: "Write|Edit|MultiEdit", tool: workspaceTemper });
  assert.equal(sessionStart.kind, "hook");
  assert.equal(guard.name, "PreToolUse:Write|Edit|MultiEdit");
  assert.deepEqual(sessionStart.fields, [["hooks", [{ type: "command" }]]]);

  const h = harness({ members: [sessionStart, guard, workspaceTemper] });
  const declarations = compileDeclarations(h);
  assert.deepEqual(
    declarations.registrations.map((row) => [row.key, row.fields]),
    [
      ["PreToolUse", [["matcher", "Write|Edit|MultiEdit"], ["hooks", [{ type: "command" }]], ["temper:gate-tool", "root/tool/workspace-temper"]]],
      ["SessionStart", [["hooks", [{ type: "command" }]], ["temper:gate-tool", null]]],
    ],
  );
  // The gate handler reaches its tool by the `runs` edge the lock records.
  assert.deepEqual(declarations.runs, [
    { member: "hook:PreToolUse:Write|Edit|MultiEdit/handler/0", tool: "root/tool/workspace-temper" },
  ]);

  // An ordinary hook carries no gate fact at all.
  const plain = hook({ event: "Stop", hooks: [{ type: "command", command: "true" }] });
  const [plainRow] = compileDeclarations(harness({ members: [plain] })).registrations;
  assert.deepEqual(plainRow?.fields, [["hooks", [{ type: "command", command: "true" }]]]);

  // A tool the harness does not compose is an edge to nothing.
  assert.throws(
    () => compileDeclarations(harness({ members: [gateHook({ event: "SessionStart", tool: workspaceTemper })] })),
    /does not compose/,
  );
  // Only a tool member is something to run.
  assert.throws(() => gateHook({ event: "SessionStart", tool: hook({ event: "Stop", hooks: [] }) }), /pass a `tool\(\.\.\.\)` member/);
});

test("a gate hook declaring satisfies fills its requirement", () => {
  // A gate hook is an ordinary hook member, so it speaks every member's `satisfies` edge:
  // the claim rides the member and reaches the seam as its satisfies row.
  const sessionStart = gateHook({ event: "SessionStart", satisfies: ["session-gate"] });
  assert.deepEqual(sessionStart.satisfies, ["session-gate"]);
  const h = harness({
    members: [sessionStart],
    require: { "session-gate": requirement({ prose: "the gate reports at session open", kind: hook }) },
  });
  assert.deepEqual(compileDeclarations(h).satisfies, [{ member: "hook:SessionStart", requirement: "session-gate" }]);
  // The requirement is declared, so the join is live and emit compiles.
  assert.doesNotThrow(() => emit(h));
  // Absent, a gate hook claims nothing.
  assert.deepEqual(gateHook({ event: "SessionStart" }).satisfies, []);
});

test("a requirement's fill leaf lowers onto its row, and an unset fill lowers none", () => {
  const h = harness({
    members: [],
    require: {
      tenet: requirement({ prose: "a principle nodes carry", fill: "edges" }),
      plain: requirement({ prose: "a demand members fill" }),
    },
  });
  const rows = compileDeclarations(h).requirements;
  assert.equal(rows.find((row) => row.name === "tenet")?.fill, "edges");
  assert.equal(rows.find((row) => row.name === "plain")?.fill, undefined);
});

test("tapHookRegistration composes the tap's one command handler inside its matcher group", () => {
  // The provider fact `tapHookRows` fills: a synthesized tap hook is an ordinary matcher
  // group, so its `type`/`command` sit inside the single handler and only the `matcher`
  // lifts — the same shape an authored `hook()` builds, which is what lets the join in
  // `declarations.ts` merge one into the other.
  const { keyPath, fields } = tapHookRegistration([{ tool: "root/tool/temper", named: "a" }], "Skill");
  assert.equal(keyPath, "hooks.<Event>");
  assert.deepEqual(fields, [
    ["matcher", "Skill"],
    ["hooks", [{ type: "command", "temper:tap-tool": "root/tool/temper", "temper:tap-declaration": "a" }]],
  ]);
});

test("supportingDocDefaultContract is one advisory reach clause — the format's one decidable fact", () => {
  // The format documents no frontmatter schema, no required field and no cap, so the
  // only clause is the one that ranges over the graph rather than the file's bytes.
  assert.equal(supportingDocDefaultContract.length, 1);
  const [reach] = supportingDocDefaultContract;
  // An incoming-degree floor: at least one resolved edge must reach the document.
  // Locus-agnostic — any edge from the host skill counts, a mention included — so the
  // bound names no field and leaves the outgoing direction unconstrained.
  assert.deepEqual(reach.predicate, { key: "degree", args: { incoming_min: 1 } });
  // Advisory: a shipped coverage clause enters advisory, and escalation is the
  // adopting corpus's declared act, never this default's.
  assert.equal(reach.severity, "advisory");
  assert.match(reach.guidance ?? "", /never points at/);
  assert.equal(reach.cite, "https://code.claude.com/docs/en/skills (retrieved 2026-07-16)");
});

test("plugin-manifest is a json-document file kind identified by its name key, owning its file", () => {
  assert.deepEqual(pluginManifest.facts.locus, { kind: "at", root: ".claude-plugin", glob: "plugin.json" });
  // The one built-in at the whole-artifact JSON format — never frontmatter over a body.
  assert.equal(pluginManifest.facts.format, "json-document");
  // Identity from the document's own key: every manifest's stem is `plugin`, so the
  // named-field mode is the only one that tells two apart.
  assert.equal(pluginManifest.facts.unitShape, "named-field");
  assert.equal(pluginManifest.facts.identityField, "name");
  // It *is* the manifest rather than surfacing inside one, so it owns its file: no
  // collection address, and never the fields-only registration shape.
  assert.equal(pluginManifest.facts.collectionAddress, undefined);
  assert.equal(pluginManifest.facts.shape, undefined);
  // Channel-less: distribution metadata reaches the installer, never the model.
  assert.deepEqual(pluginManifest.facts.registration, []);
});

test("pluginManifestDefaultContract gates the --strict profile", () => {
  // `name`'s presence, emptiness and charset; the experimental deny-list slice; every
  // wrong-typed field — `keywords`' and `experimental`'s single kinds and the eight
  // component paths' documented unions, which a `type` over a set reaches; and the closed key set, which is the rest
  // of `--strict`: the `optional` rows declare every other documented key and
  // `closedKeys()` reads them as the allow-list.
  assert.deepEqual(
    [...new Set(pluginManifestDefaultContract.map((entry) => entry.predicate.key))],
    ["required", "min-len", "allowed-chars", "forbidden-keys", "type", "optional", "closed-keys"],
  );
  // Every clause is an error: `--strict` is the portable bar, so nothing here is a note.
  assert.ok(pluginManifestDefaultContract.every((entry) => entry.severity === "required"));

  const [presence, empty, charset, experimental, keywordsType] = pluginManifestDefaultContract;
  assert.deepEqual(presence.predicate, { key: "required", field: "name" });
  assert.deepEqual(empty.predicate, { key: "min-len", field: "name", args: { min: 1 } });
  // Kebab-case, no spaces — the charset is the whole rule the docs state.
  assert.deepEqual(charset.predicate, {
    key: "allowed-chars",
    field: "name",
    charset: { ranges: ["a-z", "0-9"], chars: "-" },
  });
  assert.deepEqual(experimental.predicate, { key: "forbidden-keys", keys: ["themes", "monitors"] });
  // The declared kinds ride their own field, not the shared `args` bag — the lattice
  // names the engine decodes, in the one spelling that crosses the lock. A single-kind
  // check is the one-element set, no second spelling for it.
  assert.deepEqual(keywordsType.predicate, { key: "type", field: "keywords", value_type: ["list"] });

  // The eight component-path fields, each gated over the whole union its documentation
  // states: declaring a subset would reject a documented form, so the set is the clause.
  // `experimental` is the one object-only container among them.
  assert.deepEqual(
    pluginManifestDefaultContract
      .map((entry) => entry.predicate)
      .filter((predicate) => predicate.key === "type" && predicate.field !== "keywords")
      .map((predicate) => [predicate.field, predicate.value_type]),
    [
      ["skills", ["string", "list"]],
      ["commands", ["string", "list", "map"]],
      ["agents", ["string", "list"]],
      ["hooks", ["string", "list", "map"]],
      ["mcpServers", ["string", "list", "map"]],
      ["lspServers", ["string", "list", "map"]],
      ["outputStyles", ["string", "list"]],
      ["workflows", ["string", "list"]],
      ["experimental", ["map"]],
    ],
  );
  // The runtime divergence rides the guidance, the one channel that can carry it: the
  // clause decides the key's presence, never which world the reader is validating in.
  assert.match(experimental.guidance ?? "", /--strict/);
  assert.match(charset.guidance ?? "", /displayName/);
  // The one clause here the forgiving runtime does not wave through, so its guidance is
  // where the reader learns a type mismatch fails plain validation, not only `--strict`.
  assert.match(keywordsType.guidance ?? "", /type mismatch/);

  // Cited and dated, every one — the audit trail a maintained default contract exists
  // for. Two sources appear: the reference page, and the published schema for the
  // `settings` key, which is declared by the schema alone.
  for (const entry of pluginManifestDefaultContract) {
    assert.match(
      entry.cite ?? "",
      /^https:\/\/(code\.claude\.com\/docs\/en\/plugins-reference#\S+|json\.schemastore\.org\/claude-code-plugin-manifest\.json) \(retrieved 2026-\d\d-\d\d\)/,
    );
  }
  const settingsRow = pluginManifestDefaultContract.find(
    (entry) => entry.predicate.key === "optional" && entry.predicate.field === "settings",
  );
  assert.match(settingsRow?.cite ?? "", /json\.schemastore\.org\/claude-code-plugin-manifest\.json \(retrieved 2026-07-16\)$/);
});

test("pluginManifestDefaultContract's closed key set is the union of both documented sources", () => {
  // The allow-list `closedKeys()` consumes, stated here as the key set rather than read
  // back from the clause order: a documented key dropped from the rows above becomes a
  // finding against every manifest that carries it, which is the one failure this
  // widening can produce.
  const declared = pluginManifestDefaultContract
    .map((entry) => entry.predicate)
    .filter((predicate) => predicate.key === "required" || predicate.key === "optional")
    .map((predicate) => predicate.field);

  assert.deepEqual(
    [...declared].sort(),
    [
      "$schema",
      "agents",
      "author",
      "channels",
      "commands",
      "defaultEnabled",
      "dependencies",
      "description",
      "displayName",
      "documentationUrl",
      "engines",
      "experimental",
      "homepage",
      "hooks",
      "icon",
      "keywords",
      "license",
      "lspServers",
      "mcpServers",
      "metadata",
      "monitors",
      "name",
      "network",
      "outputStyles",
      "privacyPolicyUrl",
      "repository",
      "settings",
      "skills",
      "supportUrl",
      "termsOfServiceUrl",
      "themes",
      "types",
      "userConfig",
      "version",
      "workflows",
    ],
  );

  // `themes`/`monitors` are declared *and* denied: the format recognizes them at the top
  // level and warns about the placement, so the deny-list clause carries that migration
  // and `closedKeys()` stays silent. Dropping them from the allow-list would have it call
  // a documented key unrecognized — a second finding, and a false one.
  const denied = pluginManifestDefaultContract.find((entry) => entry.predicate.key === "forbidden-keys");
  for (const key of denied?.predicate.keys ?? []) {
    assert.ok(declared.includes(key), `\`${key}\` is denied at the top level but still a recognized key`);
  }
});

test("marketplace is a json-document file kind at a glob its plugin-manifest sibling never contends for", () => {
  assert.deepEqual(marketplace.facts.locus, {
    kind: "at",
    root: ".claude-plugin",
    glob: "marketplace.json",
  });
  assert.equal(marketplace.facts.format, "json-document");
  // Identity from the document's own key: every catalog's stem is `marketplace`.
  assert.equal(marketplace.facts.unitShape, "named-field");
  assert.equal(marketplace.facts.identityField, "name");
  // It owns its file, exactly as its sibling does.
  assert.equal(marketplace.facts.collectionAddress, undefined);
  assert.equal(marketplace.facts.shape, undefined);
  // Channel-less: a catalog is read by the installer, never surfaced to the model.
  assert.deepEqual(marketplace.facts.registration, []);
  // The two `.claude-plugin` kinds share a root and are told apart by their globs, so a
  // manifest and a catalog never contend for the same file.
  assert.deepEqual(pluginManifest.facts.locus, {
    kind: "at",
    root: ".claude-plugin",
    glob: "plugin.json",
  });
});

test("marketplaceDefaultContract gates the reserved-names deny list and the per-source-form requirements", () => {
  // `name`'s presence, emptiness, charset and the reserved deny list, then the two
  // required objects and the rules *inside* them the addressing subset reaches, then the
  // source requirement and its per-form when guards with their bodies.
  assert.deepEqual(
    marketplaceDefaultContract.map((entry) => entry.predicate.key),
    [
      "required", // name presence
      "min-len", // name min length
      "allowed-chars", // name charset
      "deny", // name reserved list
      "required", // owner presence
      "required", // owner.name presence
      "required", // plugins presence
      "required", // plugins[*].name presence
      "required", // plugins[*].source presence
      "when", // source string form → leading-dot-slash
      "when", // source.source === "github" → repo
      "when", // source.source === "url" → url
      "when", // source.source === "git-subdir" → url and path
      "when", // source.source === "npm" → package
    ],
  );
  // Every top-level clause is an error: each is a documented rule that stops a catalog loading.
  assert.ok(
    marketplaceDefaultContract.every((entry) => entry.severity === "required"),
    "every top-level clause is required severity",
  );

  const [presence, empty, charset, reserved, owner, ownerName, plugins, entryName, entrySource, ...whenClauses] =
    marketplaceDefaultContract;
  assert.deepEqual(presence.predicate, { key: "required", field: "name" });
  assert.deepEqual(empty.predicate, { key: "min-len", field: "name", args: { min: 1 } });
  assert.deepEqual(charset.predicate, {
    key: "allowed-chars",
    field: "name",
    charset: { ranges: ["a-z", "0-9"], chars: "-" },
  });
  assert.deepEqual(owner.predicate, { key: "required", field: "owner" });
  assert.deepEqual(plugins.predicate, { key: "required", field: "plugins" });

  // The three the addressing subset bought: a name segment walks into `owner`, and `[*]`
  // grains over the catalog so each entry is judged on its own.
  assert.deepEqual(ownerName.predicate, { key: "required", field: "owner.name" });
  assert.deepEqual(entryName.predicate, { key: "required", field: "plugins[*].name" });
  assert.deepEqual(entrySource.predicate, { key: "required", field: "plugins[*].source" });

  // The deny list is the load-bearing clause: it is the documented reserved set entire,
  // transcribed from the page rather than sampled, and every name is kebab-case so each
  // is a value the charset clause above would otherwise pass.
  assert.equal(reserved.predicate.key, "deny");
  assert.equal(reserved.predicate.field, "name");
  assert.deepEqual(reserved.predicate.values, [
    "claude-code-marketplace",
    "claude-code-plugins",
    "claude-plugins-official",
    "claude-plugins-community",
    "claude-community",
    "anthropic-marketplace",
    "anthropic-plugins",
    "agent-skills",
    "anthropic-agent-skills",
    "knowledge-work-plugins",
    "life-sciences",
    "claude-for-legal",
    "claude-for-financial-services",
    "financial-services-plugins",
    "first-party-plugins",
    "healthcare",
  ]);
  // The impersonation rule is real and undecidable, so it can only ride the guidance —
  // a clause that guessed at it would fire on true negatives.
  assert.match(reserved.guidance ?? "", /impersonate/);
  // And the guidance carries why the clause outranks a lint: the list is re-checked on
  // every load, so a name that *becomes* reserved strands users who already added you.
  assert.match(reserved.guidance ?? "", /every load/);

  // The per-source-form requirements now ride when guards.
  assert.equal(whenClauses.length, 5, "five when clauses for source forms");
  const [stringWhen, githubWhen, urlWhen, gitsubdirWhen, npmWhen] = whenClauses;

  // String form: relative path must use leading-dot-slash.
  assert.equal(stringWhen.predicate.key, "when");
  assert.equal(stringWhen.when_guard?.key, "type");
  assert.deepEqual(stringWhen.when_body?.[0]?.predicate.key, "shape");
  assert.equal(stringWhen.when_body?.[0]?.predicate.field, "plugins[*].source");

  // GitHub source: repo required.
  assert.equal(githubWhen.predicate.key, "when");
  assert.equal(githubWhen.when_guard?.key, "enum");
  assert.deepEqual(githubWhen.when_body?.[0]?.predicate, { key: "required", field: "source.repo" });

  // URL source: url required.
  assert.equal(urlWhen.predicate.key, "when");
  assert.equal(urlWhen.when_guard?.key, "enum");
  assert.deepEqual(urlWhen.when_body?.[0]?.predicate, { key: "required", field: "source.url" });

  // Git-subdir source: url and path required.
  assert.equal(gitsubdirWhen.predicate.key, "when");
  assert.equal(gitsubdirWhen.when_guard?.key, "enum");
  assert.equal(gitsubdirWhen.when_body?.length, 2);
  assert.deepEqual(gitsubdirWhen.when_body?.[0]?.predicate, { key: "required", field: "source.url" });
  assert.deepEqual(gitsubdirWhen.when_body?.[1]?.predicate, { key: "required", field: "source.path" });

  // NPM source: package required.
  assert.equal(npmWhen.predicate.key, "when");
  assert.equal(npmWhen.when_guard?.key, "enum");
  assert.deepEqual(npmWhen.when_body?.[0]?.predicate, { key: "required", field: "source.package" });

  // Cited and dated, every one.
  for (const entry of marketplaceDefaultContract) {
    assert.match(
      entry.cite ?? "",
      /^https:\/\/code\.claude\.com\/docs\/en\/plugin-marketplaces#.* \(retrieved 2026-07-1[67]\)$/,
    );
  }
});

test("settings-local is a local-locus json-document file kind owning .claude/settings.local.json", () => {
  assert.deepEqual(settingsLocal.facts.locus, {
    kind: "at",
    root: ".claude",
    glob: "settings.local.json",
    commitment: "local",
  });
  // The whole-file JSON format routes it to the document reader, like plugin-manifest.
  assert.equal(settingsLocal.facts.format, "json-document");
  // A singleton at a fixed path: identity is the file stem, so no declared key names it.
  assert.equal(settingsLocal.facts.unitShape, "file");
  assert.equal(settingsLocal.facts.identityField, undefined);
  // It owns its file rather than surfacing inside a manifest, and reaches the model on no
  // channel of its own — machine configuration read by the harness.
  assert.equal(settingsLocal.facts.collectionAddress, undefined);
  assert.equal(settingsLocal.facts.shape, undefined);
  assert.deepEqual(settingsLocal.facts.registration, []);
});

test("settingsLocalDefaultContract types the structural container keys and leaves the rest opaque", () => {
  // Near-empty by design: the residue stays opaque, so no closed-keys clause — only
  // the three documented object-valued keys are gated, each as a `map`.
  assert.deepEqual(
    settingsLocalDefaultContract.map((c) => c.predicate.key),
    ["type", "type", "type"],
  );
  assert.deepEqual(
    settingsLocalDefaultContract.map((c) => [c.predicate.field, c.predicate.value_type]),
    [
      ["permissions", ["map"]],
      ["env", ["map"]],
      ["hooks", ["map"]],
    ],
  );
  assert.ok(settingsLocalDefaultContract.every((c) => c.severity === "required"));
  // A hook registered here is opaque residue, never a modeled member — the guidance says so.
  const hooks = settingsLocalDefaultContract.find((c) => c.predicate.field === "hooks");
  assert.match(hooks?.guidance ?? "", /opaque residue/);
  // Cited and dated, every one — to the live settings docs.
  for (const entry of settingsLocalDefaultContract) {
    assert.match(entry.cite ?? "", /^https:\/\/code\.claude\.com\/docs\/en\/settings#\S+ \(retrieved 2026-07-16\)$/);
  }
});

test("memory-local is a local-locus memory kind owning CLAUDE.local.md at any depth", () => {
  assert.equal(memoryLocal.facts.name, "memory-local");
  assert.deepEqual(memoryLocal.facts.locus, {
    kind: "at",
    root: ".",
    glob: "**/CLAUDE.local.md",
    commitment: "local",
    exclude: [".claude/agents", ".claude/commands", ".claude/output-styles", ".claude/skills"],
  });
  // Frontmatterless markdown, loaded as its directory's CLAUDE.md is.
  assert.equal(memoryLocal.facts.format, undefined);
  assert.equal(memoryLocal.facts.unitShape, "file");
  assert.deepEqual(memoryLocal.facts.registration, memory.facts.registration);
  // `memory` stays the committed class.
  assert.equal(memory.facts.locus.kind === "at" && "commitment" in memory.facts.locus, false);
});

test("memoryLocalDefaultContract carries memory's size target and the on-demand per-file limit as advisories", () => {
  assert.deepEqual(
    memoryLocalDefaultContract.map((c) => [c.predicate.key, c.severity]),
    [
      ["extent", "advisory"],
      ["when", "advisory"],
    ],
  );
  const onDemand = memoryLocalDefaultContract[1];
  assert.equal(onDemand?.when_guard?.key, "loads");
  assert.deepEqual(onDemand?.when_guard?.values, ["on-demand"]);
  assert.deepEqual(onDemand?.when_body?.[0]?.predicate.args, { max: 40_000 });
  assert.match(memoryLocalDefaultContract[0]?.cite ?? "", /code\.claude\.com\/docs\/en\/memory/);
});

test("settings is a committed-class json-document file kind owning .claude/settings.json", () => {
  assert.deepEqual(settings.facts.locus, {
    kind: "at",
    root: ".claude",
    glob: "settings.json",
  });
  // No `commitment` at all is the committed class — the default, and what makes this file
  // an emit target where `settings-local`'s overlay is read-in-place only.
  assert.equal("commitment" in settings.facts.locus, false);
  // The whole-file JSON format routes it to the document reader, like settings-local.
  assert.equal(settings.facts.format, "json-document");
  // A singleton at a documented path: identity is the file stem, so no declared key names it.
  assert.equal(settings.facts.unitShape, "file");
  assert.equal(settings.facts.identityField, undefined);
  // It is the *container* of the three registration collection addresses, not a member at
  // one of them — so it declares no collection address of its own, and it reaches the model
  // on no channel: configuration the harness reads.
  assert.equal(settings.facts.collectionAddress, undefined);
  assert.equal(settings.facts.shape, undefined);
  assert.deepEqual(settings.facts.registration, []);
});

test("settingsDefaultContract types the committed file's structural keys and cedes hooks to its kind", () => {
  // The residue stays opaque, so no closed-keys clause — only the documented object-valued
  // keys a committed team file carries are gated, each as a `map`.
  assert.deepEqual(
    settingsDefaultContract.map((c) => c.predicate.key),
    ["type", "type", "type"],
  );
  assert.deepEqual(
    settingsDefaultContract.map((c) => [c.predicate.field, c.predicate.value_type]),
    [
      ["permissions", ["map"]],
      ["env", ["map"]],
      ["attribution", ["map"]],
    ],
  );
  assert.ok(settingsDefaultContract.every((c) => c.severity === "required"));
  // `hooks` is absent by ownership, not by opacity: the committed file's `hooks` object is
  // the `hook` kind's collection address, so its shape is that kind's contract to hold —
  // the one place settings-local's guidance does not transfer.
  assert.equal(
    settingsDefaultContract.some((c) => c.predicate.field === "hooks"),
    false,
  );
  // The `hook` kind holds it, and its contract is the group's own event clause and nothing
  // else: a hook member is its whole matcher group, and the six handler-level clauses bind
  // under `handler` alone — the members whose fields they judge.
  assert.equal(hookDefaultContract.length, 1);
  assert.equal(hookDefaultContract[0].predicate.field, "event");
  assert.equal(handlerDefaultContract.length, 6);
  // The split is exhaustive: no handler-level clause is left behind under `hook`, and no
  // event clause leaked into `handler`.
  assert.equal(
    handlerDefaultContract.some((c) => c.predicate.field === "event"),
    false,
  );
  assert.deepEqual(
    handlerDefaultContract.map((c) => c.predicate.key),
    ["required", "enum", "when", "when", "when", "when"],
  );
  // Cited and dated, every one — to the live settings reference.
  for (const entry of settingsDefaultContract) {
    assert.match(
      entry.cite ?? "",
      /^https:\/\/code\.claude\.com\/docs\/en\/settings-reference#\S+ \(retrieved 2026-09-22\)$/,
    );
  }
});

test("handlerDefaultContract guards every documented handler kind with that kind's required fields", () => {
  // The compile-time half. A `Record` keyed by the union demands a row per handler kind
  // and refuses one that is not a kind, so widening `Handler["type"]` without widening the
  // contract fails `tsc` here — in TypeScript's own suite, not only in the Rust matrix.
  const documentedHandlerKinds: Record<NonNullable<Handler["type"]>, true> = {
    command: true,
    http: true,
    mcp_tool: true,
    prompt: true,
    agent: true,
  };
  const handlerKinds = Object.keys(documentedHandlerKinds).sort();

  // `Hook` spells no handler union of its own: a group authors the handlers it fires, so
  // `Handler` is the union's one home and `tsc` pins the group's array to that exact type
  // — a second spelling of the union on `Hook` could not satisfy this annotation.
  const groupCarriesHandlers: Hook["hooks"][number] extends Handler
    ? Handler extends Hook["hooks"][number]
      ? true
      : never
    : never = true;
  assert.equal(groupCarriesHandlers, true);

  // The enum ranges over exactly those kinds — one allowlist, not two transcriptions.
  const handlerEnum = handlerDefaultContract.find(
    (c) => c.predicate.key === "enum" && c.predicate.field === "type",
  );
  assert.deepEqual([...(handlerEnum?.predicate.values ?? [])].sort(), handlerKinds);

  // The two clauses over one field, pinned together: the enum settles which values are
  // legal, the presence clause that a value is there at all. `type` is documented required
  // with no default, so an absent one is dead configuration the enum alone cannot see —
  // an allowlist has nothing to refuse when the field is missing.
  const handlerPresence = handlerDefaultContract.find(
    (c) => c.predicate.key === "required" && c.predicate.field === "type",
  );
  assert.ok(handlerPresence, "`type` is presence-gated beside its enum");
  assert.equal(handlerPresence?.severity, "required");
  assert.ok((handlerPresence?.guidance ?? "").length > 0, "the presence clause teaches");
  for (const overType of [handlerEnum, handlerPresence]) {
    assert.ok((overType?.cite ?? "").length > 0, "each clause over `type` carries its own cite");
  }

  // The runtime half: each kind is guarded exactly once, and its body is the required
  // fields the docs name for it.
  const requiredByKind = new Map<string, readonly string[]>();
  const guards = handlerDefaultContract.filter((c) => c.predicate.key === "when");
  for (const guarded of guards) {
    assert.equal(guarded.when_guard?.key, "enum");
    assert.equal(guarded.when_guard?.field, "type");
    const body = (guarded.when_body ?? []).map((c) => {
      assert.equal(c.predicate.key, "required", "a handler guard's body requires fields");
      assert.ok((c.cite ?? "").length > 0, "a body clause carries its own cite");
      return c.predicate.field as string;
    });
    for (const value of guarded.when_guard?.values ?? []) {
      assert.equal(requiredByKind.has(value), false, `\`${value}\` is guarded exactly once`);
      requiredByKind.set(value, body);
    }
  }
  assert.deepEqual([...requiredByKind.keys()].sort(), handlerKinds);
  assert.deepEqual(requiredByKind.get("command"), ["command"]);
  assert.deepEqual(requiredByKind.get("http"), ["url"]);
  assert.deepEqual(requiredByKind.get("mcp_tool"), ["server", "tool"]);
  // One table in the docs, one guard here — so the two read the same body object.
  assert.deepEqual(requiredByKind.get("prompt"), ["prompt"]);
  assert.deepEqual(requiredByKind.get("agent"), ["prompt"]);
});

test("the settings kinds open a `residue` channel — the untyped remainder spells, a near-miss of a typed key still refuses", () => {
  // The channel is a named bag, spliced flat behind the typed fields and key-sorted —
  // `alwaysThinkingEnabled` precedes `worktree` regardless of authoring order.
  const committed = settings({
    name: "settings",
    permissions: { allow: ["Bash(cargo test:*)"] },
    residue: { worktree: { bgIsolation: "none" }, alwaysThinkingEnabled: true },
  });
  assert.deepEqual(committed.fields, [
    ["permissions", { allow: ["Bash(cargo test:*)"] }],
    ["alwaysThinkingEnabled", true],
    ["worktree", { bgIsolation: "none" }],
  ]);

  const local = settingsLocal({
    name: "settings.local",
    model: "opus",
    residue: { statusLine: { type: "command" } },
  });
  assert.deepEqual(local.fields, [
    ["model", "opus"],
    ["statusLine", { type: "command" }],
  ]);

  // The channel widens nothing: a misspelling of a key the surface *does* type is still an
  // unknown key, refused at the keystroke. Only `tsc` tells these calls apart — this
  // suite's `tsc -p` pass is where the refusal is held, and a refusal that stopped firing
  // would fail it on the unused directive alone.
  const misspelled = settings({
    name: "settings",
    // @ts-expect-error `permisions` is not the residue channel — the bag is named, so a
    // near-miss of a governed key can never slip in as opaque remainder.
    permisions: { allow: [] },
  });
  const misspelledLocal = settingsLocal({
    name: "settings.local",
    // @ts-expect-error the same refusal on the overlay half.
    autoMemoryEnabld: true,
  });
  assert.deepEqual(misspelled.fields, [["permisions", { allow: [] }]]);
  assert.deepEqual(misspelledLocal.fields, [["autoMemoryEnabld", true]]);
});

test("a residue key the surface also types is refused — the bag is the remainder, never a second spelling", () => {
  // `builtins.md` partitions the file's key space: documented keys typed, the
  // unschematized remainder residue. A key in both is a mis-spelling, and a silent one
  // left to emit — the engine's writer collects the field pairs into a map, so the
  // residue half, spliced last, would take the typed value's place.

  // The front door is the bag's type, narrowed against the surface's own keys. Only
  // `tsc` tells this call from a legal one — this suite's `tsc -p` pass is where the
  // refusal is held, and a refusal that stopped firing would fail it on the unused
  // directive alone. Nothing throws here: `model` is spelled once, in the wrong half.
  const shadowed = settings({
    name: "settings",
    // @ts-expect-error `model` is a key this surface types — it is spelled as that field.
    residue: { model: "opus" },
  });
  assert.deepEqual(shadowed.fields, [["model", "opus"]]);

  const shadowedLocal = settingsLocal({
    name: "settings.local",
    // @ts-expect-error the same refusal on the overlay half.
    residue: { outputStyle: "explanatory" },
  });
  assert.deepEqual(shadowedLocal.fields, [["outputStyle", "explanatory"]]);

  // The narrowing cannot be the only half: a bag the program computed reaches the same
  // splice with its keys erased, so the constructor refuses again over what it holds.
  const computed: Readonly<Record<string, unknown>> = { permissions: { allow: [] } };
  assert.throws(
    () => settings({ name: "settings", permissions: { allow: ["Bash(cargo test:*)"] }, residue: computed }),
    /`residue` key `permissions` is already a field this member projects/,
  );
});

test("the residue channel is opt-in by type — a closed-frontmatter kind still refuses the key", () => {
  // `residue` is reserved framework-wide, so the *mechanics* are kindless: any init
  // carrying the bag splices it. What keeps the channel from silently widening every
  // closed-frontmatter kind is the surface type alone — `Rule` declares no `residue`, so
  // the key is as unknown here as any other, and only `tsc` says so.
  const closed = rule({
    name: "rust",
    // @ts-expect-error the channel is opened by the kind's surface, never by the framework.
    residue: { anything: true },
    prose: text`# Rust`,
  });
  assert.deepEqual(closed.fields, [["anything", true]]);
});

test("command is a path-shaped unit with no identityField, unlike the directory-shaped skill", () => {
  assert.equal(command.facts.unitShape, "path");
  assert.equal(command.facts.identityField, undefined);
  assert.equal(skill.facts.unitShape, "directory");
  assert.equal(skill.facts.identityField, "name");
});

test("agent is a named-field unit whose identity comes from its own name field", () => {
  assert.equal(agent.facts.unitShape, "named-field");
  assert.equal(agent.facts.identityField, "name");
  assert.equal(agent.facts.format, "yaml-frontmatter");
  assert.deepEqual(agent.facts.locus, { kind: "at", root: ".claude/agents", glob: "**/*.md" });
});

test("output-style is a lenient markdown file named by its name field, else its stem", () => {
  assert.equal(outputStyle.facts.name, "output-style");
  assert.deepEqual(outputStyle.facts.locus, { kind: "at", root: ".", glob: "**/.claude/output-styles/*.md" });
  assert.equal(outputStyle.facts.format, "yaml-frontmatter");
  assert.deepEqual("leniency" in outputStyle.facts && outputStyle.facts.leniency, ["malformed-yaml"]);
  assert.equal(outputStyle.facts.unitShape, "named-field-or-file");
  assert.equal(outputStyle.facts.identityField, "name");
  assert.deepEqual(outputStyle.facts.registration, [{ via: "selected", field: "outputStyle" }]);
  assert.deepEqual(
    outputStyleDefaultContract.map((c) => [c.predicate.key, c.severity]),
    [["unshadowed", "advisory"]],
  );

  const result = emit(
    harness({
      members: [
        outputStyle({ name: "terse", "keep-coding-instructions": true, prose: text`Be brief.` }),
        outputStyle({ name: "apps:web:terse", location: "apps/web/.claude/output-styles/terse.md", prose: text`Be briefer.` }),
      ],
    }),
  );
  const row = result.declarations.kinds.find((k) => k.name === "output-style")!;
  assert.equal(row.unit_shape, "named-field-or-file(name)");
  const styles = result.members.filter((m) => m.kind === "output-style");
  const root = styles.find((m) => m.name === "terse")!;
  const nested = styles.find((m) => m.name === "apps:web:terse")!;
  assert.deepEqual(root.fields, [
    ["name", "terse"],
    ["keep-coding-instructions", true],
  ]);
  // A nested style's frontmatter carries the leaf; its placement spells the prefix.
  assert.deepEqual(nested.fields, [["name", "terse"]]);
});

test("tool is a root-hosted embedded kind carried as nested rows and projected nowhere", () => {
  assert.equal(tool.key, "tool");
  assert.deepEqual(tool.facts.locus, { kind: "embedded" });
  assert.equal(tool.facts.shape, "fields");
  assert.equal(toolDefaultContract.length, 1);
  assert.deepEqual(toolDefaultContract[0].predicate, { key: "degree", args: { incoming_min: 1 } });
  assert.equal(toolDefaultContract[0].severity, "advisory");

  const result = emit(
    harness({
      members: [
        tool(),
        tool({ system: "jq" }),
        tool({ file: "scripts/check.sh" }),
        tool({ name: "tsc", package: "typescript", bin: "tsc" }),
      ],
    }),
  );
  assert.deepEqual(
    result.declarations.nested_members.map((row) => [row.host, row.kind, row.key, row.leaves]),
    [
      ["root", "tool", "check.sh", { file: "scripts/check.sh" }],
      ["root", "tool", "jq", { system: "jq" }],
      ["root", "tool", "temper", { package: "@dtmd/temper", bin: "temper" }],
      ["root", "tool", "tsc", { package: "typescript", bin: "tsc" }],
    ],
  );
  assert.equal(result.members.filter((m) => m.kind === "tool").length, 0, "a tool projects no file");
  assert.equal(result.registrations.length, 0, "a tool registers nothing");
  const row = result.declarations.kinds.find((k) => k.name === "tool")!;
  assert.deepEqual(row.leaves, ["package", "bin", "project", "file", "system"]);
});

test("a tool states exactly one non-blank variant", () => {
  assert.throws(() => tool({ system: "" }), /`system` is blank/);
  assert.throws(
    () => tool({ system: "jq", file: "x.sh" } as unknown as Parameters<typeof tool>[0]),
    /exactly one of/,
  );
});

test("only a package tool names a project", () => {
  assert.throws(
    () => tool({ system: "jq", project: "app" } as unknown as Parameters<typeof tool>[0]),
    /`project` names where/,
  );
  assert.throws(() => tool({ package: "vitest", bin: "vitest", project: " " }), /`project` is blank/);
});

test("skill/command register on both documented invocation channels, skill on its paths listing too; rule on its placement too; agent/memory carry a singleton set", () => {
  assert.deepEqual(skill.facts.registration, [
    { via: "user-invoked" },
    { via: "description-trigger", field: "description" },
    { via: "paths-listing", field: "paths" },
  ]);
  assert.deepEqual(command.facts.registration, [
    { via: "user-invoked" },
    { via: "description-trigger", field: "description" },
  ]);
  assert.deepEqual(agent.facts.registration, [{ via: "description-trigger", field: "description" }]);
  assert.deepEqual(rule.facts.registration, [
    { via: "paths-match", field: "paths" },
    { via: "on-read-beneath" },
  ]);
  assert.deepEqual(memory.facts.registration, [{ via: "on-read-beneath" }]);
});

test("the six builtin kinds carry their promoted authoring notes as guidance facts", () => {
  // plugin-manifest
  assert.ok(pluginManifest.facts.guidance);
  assert.match(pluginManifest.facts.guidance, /leave `version` unset/);
  assert.match(pluginManifest.facts.guidance, /defaultEnabled.*false/);

  // marketplace
  assert.ok(marketplace.facts.guidance);
  assert.match(marketplace.facts.guidance, /relative-path.*source.*resolves/);
  assert.match(marketplace.facts.guidance, /github.*url.*npm/);

  // skill
  assert.ok(skill.facts.guidance);
  assert.match(skill.facts.guidance, /gerund or noun-phrase names/);
  assert.match(skill.facts.guidance, /disable-model-invocation/);

  // rule
  assert.ok(rule.facts.guidance);
  assert.match(rule.facts.guidance, /keep a rule to facts Claude/);
  assert.match(rule.facts.guidance, /Treat rules like code/);

  // memory
  assert.ok(memory.facts.guidance);
  assert.match(memory.facts.guidance, /paths.*frontmatter block/);
  assert.match(memory.facts.guidance, /CLAUDE.local.md/);

  // hook
  assert.ok(hook.facts.guidance);
  assert.match(hook.facts.guidance, /type.*command.*http.*mcp_tool/);
  assert.match(hook.facts.guidance, /UserPromptSubmit.*Stop/);
});

test("skill kind guidance says to lead the description with its trigger", () => {
  // Description wording is undecidable, so the front-load rides the counsel, never a clause:
  // the listing cuts each entry at 1,536 characters and drops the least-used descriptions
  // first (code.claude.com/docs/en/skills, "Skill descriptions are cut short", retrieved 2026-11-30).
  assert.match(skill.facts.guidance ?? "", /Lead the description with its distinctive trigger word or phrase/);
  assert.match(skill.facts.guidance ?? "", /1,536 characters/);
  assert.match(skill.facts.guidance ?? "", /least-used skills first/);
  assert.match(skill.facts.cite ?? "", /skill-descriptions-are-cut-short \(retrieved 2026-11-30\)/);
  assert.equal(skillDefaultContract.length, 16);
});

test("each instruction-bearing builtin kind's guidance states what reaches context and when, cited", () => {
  // rule: unscoped at launch, path-scoped on the first file-tool touch — never "always-on".
  assert.match(rule.facts.guidance ?? "", /no `paths` frontmatter it loads at launch/);
  assert.match(rule.facts.guidance ?? "", /first time Read, Write or Edit touches a matching file/);
  assert.doesNotMatch(rule.facts.guidance ?? "", /always-on/);
  assert.match(rule.facts.cite ?? "", /code\.claude\.com\/docs\/en\/memory/);
  // skill: description listed, body on invocation, paths-gated listing on touch.
  assert.match(skill.facts.guidance ?? "", /`description` is listed from session start/);
  assert.match(skill.facts.guidance ?? "", /body loads only when the skill is invoked/);
  assert.match(skill.facts.guidance ?? "", /`paths` list withholds even the listing/);
  assert.match(skill.facts.cite ?? "", /code\.claude\.com\/docs\/en\/skills/);
  // command: the skill's load semantics at the legacy placement.
  assert.match(command.facts.guidance ?? "", /body reaches context only when invoked/);
  assert.match(command.facts.cite ?? "", /code\.claude\.com\/docs\/en\/skills/);
  // supporting-doc: only when the host body sends Claude there.
  assert.match(supportingDoc.facts.guidance ?? "", /only when its skill's body sends Claude to it/);
  assert.match(supportingDoc.facts.cite ?? "", /code\.claude\.com\/docs\/en\/skills/);
  for (const k of [rule, skill, command, supportingDoc, memory]) {
    assert.doesNotMatch(k.facts.guidance ?? "", /always-on/);
  }
});

test("agentDefaultContract requires name and description, bounds the name at 256 characters, refuses a colon or a leading dash, and pins per-scope uniqueness", () => {
  assert.deepEqual(
    agentDefaultContract.map((c) => c.predicate.key),
    ["required", "max-len", "allowed-chars", "allowed-chars", "unique-name", "required"],
  );
  assert.deepEqual(
    agentDefaultContract.map((c) => c.predicate.field),
    ["name", "name", "name", "name", undefined, "description"],
  );
  assert.deepEqual(agentDefaultContract[1].predicate.args, { max: 256 });
  assert.deepEqual(agentDefaultContract[2].predicate.charset, { chars: ":", negated: true });
  assert.deepEqual(agentDefaultContract[3].predicate.charset, {
    chars: "-",
    negated: true,
    position: "leading",
  });
  for (const c of agentDefaultContract.slice(0, 5)) {
    assert.equal(c.cite, "https://code.claude.com/docs/en/sub-agents (retrieved 2026-11-25)");
  }
});

test("an agent member's identity field writes name first, then the typed description", () => {
  const member = agent({
    name: "code-reviewer",
    description: "Use when reviewing a pull request for correctness.",
  });
  assert.deepEqual(member.fields, [
    ["name", "code-reviewer"],
    ["description", "Use when reviewing a pull request for correctness."],
  ]);
});

test("disable-model-invocation/user-invocable/paths are ordinary declared fields on a skill member", () => {
  const member = skill({
    name: "demo",
    description: "Use when demonstrating a skill's modulating fields.",
    "disable-model-invocation": true,
    "user-invocable": false,
    paths: ["src/**"],
  });
  assert.deepEqual(member.fields, [
    ["name", "demo"],
    ["description", "Use when demonstrating a skill's modulating fields."],
    ["disable-model-invocation", true],
    ["user-invocable", false],
    ["paths", ["src/**"]],
  ]);
  // paths registers the skill's listing on a read of a match — `paths-listing`, never
  // a rule's `paths-match`, which loads the body on the read.
  assert.deepEqual(skill.facts.registration, [
    { via: "user-invoked" },
    { via: "description-trigger", field: "description" },
    { via: "paths-listing", field: "paths" },
  ]);
});

test("embeddedMemberValue's leaves are typed against the passed KindDefinition's own field schema", () => {
  // When passing a KindDefinition, leaves is required to have all keys of that kind's fields.
  // Create a test kind with known string-valued fields to verify the typing.
  interface TestDecision {
    readonly chosen: string;
    readonly rationale: string;
  }

  const testDecision = kind<TestDecision>({
    name: "test-decision",
    locus: { kind: "embedded" },
    unitShape: "file",
  });

  // This call verifies that leaves must include both 'chosen' and 'rationale' fields.
  const value = embeddedMemberValue({
    kind: testDecision,
    key: "demo-decision",
    leaves: {
      chosen: "option-a",
      rationale: "This option provides the best trade-off.",
    },
  });

  assert.equal(value.kind, "test-decision");
  assert.equal(value.key, "demo-decision");
  assert.deepEqual(value.leaves, {
    chosen: "option-a",
    rationale: "This option provides the best trade-off.",
  });
});

test("an embedded-locus kind declares no registration — its locus already states the empty set", () => {
  const embeddedKind = kind<Record<never, never>>({
    name: "embedded-example",
    locus: { kind: "embedded" },
    unitShape: "file",
  });
  assert.equal(embeddedKind.facts.registration, undefined);
  kind<Record<never, never>>({
    name: "embedded-restated",
    locus: { kind: "embedded" },
    unitShape: "file",
    // @ts-expect-error — an embedded kind's registration is derived, never spelled again.
    registration: [],
  });
});

test("a nested-file-locus kind declares no registration — its locus already states the empty set", () => {
  const nestedKind = kind<Record<never, never>>({
    name: "nested-example",
    locus: { kind: "nested-file" },
    unitShape: "file",
  });
  assert.equal(nestedKind.facts.registration, undefined);
  kind<Record<never, never>>({
    name: "nested-restated",
    locus: { kind: "nested-file" },
    unitShape: "file",
    // @ts-expect-error — a nested-file kind's registration is derived, never spelled again.
    registration: [{ via: "always" }],
  });
});

// ---------------------------------------------------------------------------
// Relocation — adding an edge field to a built-in kind.
// ---------------------------------------------------------------------------

/**
 * A corpus's own `rule`: the built-in relocated to carry one added edge field,
 * `routes_to`, targeting skills. The widened surface is spelled as an ordinary
 * interface, so the added field is typed at the keystroke — the whole path from the
 * declaration to the emitted rows carries no `as any` cast.
 */
interface RoutingRule extends Rule {
  readonly routes_to?: string;
}

/** The relocated `rule` the cases below emit. */
const routingRule = relocate<RoutingRule>(rule, {
  edgeFields: [{ field: "routes_to", to: [skill] }],
});

test("a relocated built-in carries the added edge field on its facts, marked as a relocation", () => {
  assert.deepEqual(routingRule.facts.edgeFields, [{ field: "routes_to", to: [skill] }]);
  // The marker is the authoring layer's provenance fact: same name as the built-in,
  // so a later kinds-in-play check reads a sanctioned relocation, not a collision.
  assert.equal(routingRule.facts.relocates, "rule");
  assert.equal(routingRule.key, "rule");
  // Every other fact rides through from the base untouched.
  assert.deepEqual(routingRule.facts.locus, rule.facts.locus);
  assert.deepEqual(routingRule.facts.registration, rule.facts.registration);
  assert.equal(routingRule.facts.format, rule.facts.format);
});

test("a relocated built-in's added edge field is emitted, never silently dropped", () => {
  const h = harness({
    members: [
      routingRule({ name: "style", routes_to: "standards", prose: text`Prefer the standards skill.` }),
      skill({
        name: "standards",
        description: "Use when applying the project's standards; not for anything else.",
        prose: text`# standards`,
      }),
    ],
  });
  const result = emit(h);

  // Non-vacuity first: the relocated kind's edge
  // facts must actually be present before asserting what they say — an assertion over
  // an empty set passes for the very reason this entry exists.
  const edges = result.declarations.assembly.filter((row) => row.fact === "edge" && row.from === "rule");
  assert.ok(edges.length > 0, "the relocated kind must contribute at least one edge fact");
  assert.deepEqual(edges, [{ fact: "edge", from: "rule", field: "routes_to", to: ["skill"] }]);

  // And the member's own field survives to the projection — the address the edge resolves.
  const member = result.members.find((row) => row.kind === "rule" && row.name === "style");
  assert.ok(member, "the relocated member must reach the payload");
  assert.deepEqual(member.fields, [["routes_to", "standards"]]);
});

test("relocating a kind refuses an edge field the base already declares", () => {
  // `installed-plugin` ships a `marketplace` edge of its own. Re-declaring it would emit
  // two `edge` rows over one `<from, field>` — a cross-wire, not a second relationship.
  assert.throws(
    () =>
      relocate<{ readonly marketplace?: string }>(installedPlugin, {
        edgeFields: [{ field: "marketplace", to: [rule] }],
      }),
    /already declared/,
  );
});

test("relocating a kind refuses one delta declaring the same edge field twice", () => {
  assert.throws(
    () =>
      relocate<RoutingRule>(rule, {
        edgeFields: [
          { field: "routes_to", to: [skill] },
          { field: "routes_to", to: [rule] },
        ],
      }),
    /already declared/,
  );
});

/**
 * The corpus's own `rule`, moved to its own root: the different-root redeclaration a
 * corpus that keeps its decisions under `decisions/*.md` needs, spelled through the
 * sanctioned form rather than hand-spread off `kind()`.
 */
const decisionRule = relocate<Rule>(rule, { locus: { root: "decisions", glob: "*.md" } });

/** The one `rule` kind-fact row a one-member harness of `ruleKind` compiles to. */
function ruleKindRow(ruleKind: typeof rule, name: string) {
  const result = emit(harness({ members: [ruleKind({ name, prose: text`Prefer the standards skill.` })] }));
  const rows = result.declarations.kinds.filter((row) => row.name === "rule");
  assert.equal(rows.length, 1, "exactly one `rule` kind-fact row must reach the lock");
  return rows[0];
}

test("relocating a built-in to its own root moves the emitted row's locus columns", () => {
  const base = ruleKindRow(rule, "style");
  const moved = ruleKindRow(decisionRule, "0001-pick-a-root");

  // Non-vacuity first: the two rows must actually
  // disagree about the locus before asserting what the moved one says — a row that
  // never moved satisfies the equalities below for the very reason this entry exists.
  assert.notDeepEqual(
    [moved.locus_root, moved.locus_glob],
    [base.locus_root, base.locus_glob],
    "the relocated row must govern a different locus than the base's",
  );
  assert.equal(moved.locus_root, "decisions");
  assert.deepEqual(moved.locus_glob, ["*.md"]);

  // And the three facts the lock reader compares before overlaying a row onto its
  // compiled-in built-in (`src/compose.rs`'s `row_relocates_builtin`) stay byte-equal to
  // the base's: an SDK-authored relocation is admitted by the engine that today only ever
  // reads the hand-written twin (`tests/layout_kind.rs`, `tests/dial_kind.rs`).
  assert.equal(moved.format, base.format);
  assert.equal(moved.unit_shape, base.unit_shape);
  assert.deepEqual(moved.registration, base.registration);
});

test("a locus-moved built-in carries the relocation marker, and never on its row", () => {
  assert.equal(decisionRule.facts.relocates, "rule");
  assert.equal(decisionRule.key, "rule");
  assert.deepEqual(decisionRule.facts.locus, { kind: "at", root: "decisions", glob: "*.md" });
  // The marker is the authoring layer's provenance fact alone: the lock reader holds no
  // base value to compare it against and re-decides structurally, so it takes no column.
  assert.ok(!("relocates" in ruleKindRow(decisionRule, "0001-pick-a-root")));
});

test("relocating the locus of a kind that governs no glob refuses", () => {
  // `supporting-doc` sits at the nested-file locus: its path composes from its host
  // skill's unit, so it carries no `locus_root`/`locus_glob` columns to move.
  assert.throws(
    () => relocate<Record<never, never>>(supportingDoc, { locus: { root: "docs", glob: "*.md" } }),
    /governs no glob of its own/,
  );
});

test("relocating a kind refuses a delta declaring neither diverging fact", () => {
  assert.throws(() => relocate<Rule>(rule, {}), /at least one diverging fact/);
  assert.throws(() => relocate<RoutingRule>(rule, { edgeFields: [] }), /at least one diverging fact/);
});

test("a locus delta and an edge-field delta compose in one relocation", () => {
  const routingDecision = relocate<RoutingRule>(rule, {
    locus: { root: "decisions", glob: "*.md" },
    edgeFields: [{ field: "routes_to", to: [skill] }],
  });
  const result = emit(
    harness({
      members: [
        routingDecision({
          name: "0001-pick-a-root",
          routes_to: "standards",
          prose: text`Prefer the standards skill.`,
        }),
        skill({
          name: "standards",
          description: "Use when applying the project's standards; not for anything else.",
          prose: text`# standards`,
        }),
      ],
    }),
  );

  // Neither face drops the other: the row carries the moved locus...
  const row = result.declarations.kinds.find((candidate) => candidate.name === "rule");
  assert.ok(row, "the relocated kind must take a kind-fact row");
  assert.equal(row.locus_root, "decisions");
  assert.deepEqual(row.locus_glob, ["*.md"]);
  // ...while the added edge still reaches the lock as its own assembly fact.
  const edges = result.declarations.assembly.filter((fact) => fact.fact === "edge" && fact.from === "rule");
  assert.deepEqual(edges, [{ fact: "edge", from: "rule", field: "routes_to", to: ["skill"] }]);
});

/** The one `memory` kind-fact row a harness expecting `memoryKind` compiles to. */
function memoryKindRow(memoryKind: typeof memory) {
  const rows = compileDeclarations(harness({ members: [], expect: [{ kind: memoryKind, clauses: [] }] })).kinds.filter(
    (row) => row.name === "memory",
  );
  assert.equal(rows.length, 1, "exactly one `memory` kind-fact row must reach the lock");
  return rows[0];
}

test("relocating memory off `.` drops the base exclusions its new template no longer reaches", () => {
  // Non-vacuity first: the base carries exclusions the move has to answer for.
  assert.ok(memoryKindRow(memory).exclude?.length, "the built-in memory row must carry exclusions");
  const docsMemory = relocate<Memory>(memory, { locus: { root: "docs", glob: "**/CLAUDE.md" } });
  const row = memoryKindRow(docsMemory);
  assert.equal(row.locus_root, "docs");
  assert.deepEqual(row.locus_glob, ["**/CLAUDE.md"]);
  // `docs/**/CLAUDE.md` neither matches nor reaches beneath any `.claude/` folder, so
  // every exclusion would be refused by the engine as subtracting nothing.
  assert.ok(!("exclude" in row), "no unreached exclusion may ride onto the moved row");
  assert.ok(!("exclude" in docsMemory.facts.locus));
});

test("relocating memory onto the same reach keeps every base exclusion", () => {
  const sameReach = relocate<Memory>(memory, { locus: { root: ".", glob: "**/CLAUDE.md" } });
  const row = memoryKindRow(sameReach);
  assert.deepEqual(row.exclude, [
    ".claude/agents",
    ".claude/commands",
    ".claude/output-styles",
    ".claude/skills",
  ]);
});

test("a relocation keeps exactly the base exclusions its new template still reaches", () => {
  // `.claude/**/CLAUDE.md` still reaches beneath every `.claude/` folder; a single-path
  // template under `.claude/skills` reaches beneath that one folder alone.
  const underClaude = relocate<Memory>(memory, { locus: { root: ".claude", glob: "**/CLAUDE.md" } });
  assert.deepEqual(memoryKindRow(underClaude).exclude, [
    ".claude/agents",
    ".claude/commands",
    ".claude/output-styles",
    ".claude/skills",
  ]);
  const underSkills = relocate<Memory>(memory, { locus: { root: ".claude/skills", glob: "*/CLAUDE.md" } });
  assert.deepEqual(memoryKindRow(underSkills).exclude, [".claude/skills"]);
});

test("a moved relocation dropping exclusions its templates no longer reach replaces its built-in", () => {
  // `docs/**/CLAUDE.md` reaches none of built-in memory's `.claude/` exclusions, so the
  // relocation carries none — and must still be recognised as derived from the built-in
  // a member beside it was built from, whichever order the two arrive in.
  const docsMemory = relocate<Memory>(memory, { locus: { root: "docs", glob: "**/CLAUDE.md" } });
  assert.ok(!("exclude" in docsMemory.facts.locus), "the moved relocation must have dropped the exclusions");
  const arrangements = [
    harness({
      members: [memory({ name: "CLAUDE", prose: text`Always true.` })],
      expect: [{ kind: docsMemory, clauses: [] }],
    }),
    harness({
      members: [docsMemory({ name: "CLAUDE", prose: text`Always true.` })],
      expect: [{ kind: memory, clauses: [] }],
    }),
  ];
  for (const h of arrangements) {
    const rows = compileDeclarations(h).kinds.filter((row) => row.name === "memory");
    assert.equal(rows.length, 1, "one name is one kind-fact row");
    assert.equal(rows[0].locus_root, "docs");
    assert.ok(!("exclude" in rows[0]));
  }
});

test("a value dropping an exclusion its templates still reach refuses as a third kind", () => {
  // Same reach as the built-in, so every `.claude/` exclusion is still reached; a value
  // bearing the relocation marker that drops one claims paths the built-in never governed.
  const sameReach = relocate<Memory>(memory, { locus: { root: ".", glob: "**/CLAUDE.md" } });
  const member = sameReach({ name: "CLAUDE", prose: text`Always true.` });
  const locus = member.facts.locus;
  if (locus.kind !== "at" || !locus.exclude?.includes(".claude/skills")) {
    assert.fail("the same-reach relocation must keep `.claude/skills` excluded");
  }
  const dropped = { ...locus, exclude: locus.exclude.filter((path) => path !== ".claude/skills") };
  const forged: Member = { ...member, facts: { ...member.facts, locus: dropped } as KindFacts };
  const h = harness({ members: [forged], expect: [{ kind: memory, clauses: [] }] });
  assert.throws(compileDeclarations.bind(null, h), /two kinds named `memory` are in play/);
});

/** The one `skill` kind-fact row a harness expecting `skillKind` compiles to. */
function skillKindRow(skillKind: typeof skill) {
  const rows = compileDeclarations(harness({ members: [], expect: [{ kind: skillKind, clauses: [] }] })).kinds.filter(
    (row) => row.name === "skill",
  );
  assert.equal(rows.length, 1, "exactly one `skill` kind-fact row must reach the lock");
  return rows[0];
}

test("an exclude-only relocation of skill keeps its locus and carries the authored exclusion", () => {
  const base = skillKindRow(skill);
  assert.ok(!("exclude" in base), "the built-in skill row excludes nothing");
  const scoped = relocate<Skill>(skill, { exclude: [".claude/skills/fixture"] });
  assert.equal(scoped.facts.relocates, "skill");
  const row = skillKindRow(scoped);
  // The locus stays the built-in's; only the exclusion diverges.
  assert.equal(row.locus_root, base.locus_root);
  assert.deepEqual(row.locus_glob, base.locus_glob);
  assert.deepEqual(row.exclude, [".claude/skills/fixture"]);
  // The three overlay facts stay the base's, so the engine reads the row as a relocation.
  assert.equal(row.format, base.format);
  assert.equal(row.unit_shape, base.unit_shape);
  assert.deepEqual(row.registration, base.registration);
});

test("a relocation's authored exclusion follows the reached base exclusions", () => {
  const nested = relocate<Skill>(skill, {
    locus: { root: ".", glob: "**/.claude/skills/*/SKILL.md" },
    exclude: ["tests/fixtures/extract_equivalence"],
  });
  const row = skillKindRow(nested);
  assert.equal(row.locus_root, ".");
  assert.deepEqual(row.locus_glob, ["**/.claude/skills/*/SKILL.md"]);
  assert.deepEqual(row.exclude, ["tests/fixtures/extract_equivalence"]);
  // Appended after the base's kept exclusions, never replacing them.
  const docsMemory = relocate<Memory>(memory, { locus: { root: ".", glob: "**/CLAUDE.md" }, exclude: ["vendor"] });
  assert.deepEqual(memoryKindRow(docsMemory).exclude, [
    ".claude/agents",
    ".claude/commands",
    ".claude/output-styles",
    ".claude/skills",
    "vendor",
  ]);
});

test("a relocation refuses an exclusion its locus cannot subtract", () => {
  // Off the template: a rule locus rooted at `.claude/rules` never reaches `tests/`.
  assert.throws(
    () => relocate<Rule>(rule, { locus: { root: ".claude/rules", glob: "*.md" }, exclude: ["tests/fixtures"] }),
    /starless/,
  );
  // A pattern, not a path.
  assert.throws(() => relocate<Skill>(skill, { exclude: [".claude/skills/*"] }), /starless/);
  // A trailing slash is an empty segment.
  assert.throws(() => relocate<Skill>(skill, { exclude: [".claude/skills/fixture/"] }), /starless/);
  // Already excluded by the base.
  assert.throws(
    () => relocate<Memory>(memory, { locus: { root: ".", glob: "**/CLAUDE.md" }, exclude: [".claude/skills"] }),
    /already excluded/,
  );
  // A kind with no glob of its own has nothing to exclude from.
  assert.throws(
    () => relocate<Record<never, never>>(supportingDoc, { exclude: ["docs"] }),
    /governs no glob of its own/,
  );
});

// ---------------------------------------------------------------------------
// Name collisions — two `KindFacts` values in play under one name.
// ---------------------------------------------------------------------------

/**
 * The `rule` edge facts a harness compiles to. `assemblyFactRows` derives one `edge` row
 * per `edgeFields` entry from exactly the facts `kindsInPlay` deduped, so a kind dropped
 * on a name collision shows here as a missing relationship and nowhere else.
 */
function ruleEdgeFacts(h: Harness) {
  return compileDeclarations(h).assembly.filter((fact) => fact.fact === "edge" && fact.from === "rule");
}

/** The added edge `routingRule` and only `routingRule` declares. */
const ROUTES_TO = { fact: "edge", from: "rule", field: "routes_to", to: ["skill"] };

test("a relocation wins over its base whichever order the two reach kinds-in-play", () => {
  // `kindsInPlay` reads `members` before `expect`, so the two arrangements below name the
  // relocation first and second respectively — and must compile to the same kind.
  const relocationFirst = harness({
    members: [routingRule({ name: "style", routes_to: "standards", prose: text`Prefer the standards skill.` })],
    expect: [{ kind: rule, clauses: [] }],
  });
  const baseFirst = harness({
    members: [rule({ name: "style", prose: text`Prefer the standards skill.` })],
    expect: [{ kind: routingRule, clauses: [] }],
  });

  // Non-vacuity first: the assertion is pinned to a
  // fact the base's own facts lack, so a dropped relocation cannot satisfy it — an empty
  // edge family is exactly what first-wins produced.
  assert.deepEqual(ruleEdgeFacts(relocationFirst), [ROUTES_TO]);
  assert.deepEqual(ruleEdgeFacts(baseFirst), [ROUTES_TO]);
});

/** A corpus's own kind that reuses the built-in `rule`'s name at a root of its own. */
const impostorRule = kind<Record<never, never>>({
  name: "rule",
  locus: { kind: "at", root: "docs", glob: "*.md" },
  unitShape: "file",
  registration: [],
});

test("two same-named kinds neither relocating the other refuse, naming both loci", () => {
  const h = harness({
    members: [rule({ name: "style", prose: text`Prefer the standards skill.` })],
    expect: [{ kind: impostorRule, clauses: [] }],
  });
  assert.throws(compileDeclarations.bind(null, h), (error: Error) => {
    assert.match(error.message, /two kinds named `rule` are in play/);
    // Both loci: the refusal names the two declarations the author has to go look at.
    assert.match(error.message, /\.claude\/rules\/\*\*\/\*\.md/);
    assert.match(error.message, /docs\/\*\.md/);
    return true;
  });
});

test("two diverging relocations of one base refuse the same way", () => {
  // Each is a kind of the base's own name; neither relocates the *other*, so the marker
  // cannot pick a winner and the lock's one `rule` row has two candidates.
  const h = harness({
    members: [routingRule({ name: "style", routes_to: "standards", prose: text`Prefer the standards skill.` })],
    expect: [{ kind: decisionRule, clauses: [] }],
  });
  assert.throws(compileDeclarations.bind(null, h), (error: Error) => {
    assert.match(error.message, /two relocations of kind `rule` are in play/);
    assert.match(error.message, /\.claude\/rules\/\*\*\/\*\.md/);
    assert.match(error.message, /decisions\/\*\.md/);
    return true;
  });
});

test("two structurally equal declarations of one name are one kind, not a collision", () => {
  // The pair the refusal above must not catch: distinct values, identical facts. It is
  // what proves the two candidates are actually compared rather than refused on the name.
  const twin = kind<Record<never, never>>({
    name: "rule",
    locus: { kind: "at", root: "docs", glob: "*.md" },
    unitShape: "file",
    registration: [],
  });
  assert.notEqual(twin, impostorRule);
  const h = harness({
    members: [impostorRule({ name: "style", prose: text`Prefer the standards skill.` })],
    expect: [{ kind: twin, clauses: [] }],
  });
  const rows = compileDeclarations(h).kinds.filter((row) => row.name === "rule");
  assert.equal(rows.length, 1, "one name is one kind-fact row");
  assert.equal(rows[0].locus_root, "docs");
});

test("a kind sharing a relocation's name without its provenance still refuses", () => {
  // The marker names `rule`, but `impostorRule` is not the value `routingRule` was
  // derived from — its facts are no subset of the relocation's. Keeping the relocation
  // here would be the same silent drop the marker exists to license only where it is safe.
  const h = harness({
    members: [routingRule({ name: "style", routes_to: "standards", prose: text`Prefer the standards skill.` })],
    expect: [{ kind: impostorRule, clauses: [] }],
  });
  assert.throws(compileDeclarations.bind(null, h), /two kinds named `rule` are in play/);
});

test("extend under a new name mints a subkind whose row names its base", () => {
  const decision = extend<Rule, Rule>(rule, { name: "decision", locus: { root: ".claude/rules/decisions", glob: "*.md" } });
  assert.equal(decision.facts.name, "decision");
  assert.equal(decision.facts.base, "rule");
  assert.equal(decision.facts.relocates, undefined);
  const rows = compileDeclarations(harness({ members: [], expect: [{ kind: decision, clauses: [] }] })).kinds;
  const row = rows.find((candidate) => candidate.name === "decision");
  assert.ok(row !== undefined, "the subkind reaches the lock as its own row");
  assert.equal(row.base, "rule");
  assert.equal(row.locus_root, ".claude/rules/decisions");
  assert.equal(row.format, rule.facts.format);
  assert.equal(row.unit_shape, "file");
});

test("extend under the base's name is the relocation relocate makes", () => {
  const delta = { exclude: [".claude/rules/fixture"] };
  assert.deepEqual(extend<Rule, Rule>(rule, delta).facts, relocate<Rule>(rule, delta).facts);
});

test("a subkind whose locus lies outside its base's refuses", () => {
  assert.throws(
    () => extend<Rule, Rule>(rule, { name: "decision", locus: { root: "docs/decisions", glob: "*.md" } }),
    /lies outside the base's/,
  );
});

test("a subkind whose surface drops or retypes a base field refuses at authoring", () => {
  // Every selection of the base binds the subkind's documents, so its surface must
  // read as the base's: `tsc` refuses a narrowing one before any value exists.
  const delta = { name: "decision", locus: { root: ".claude/rules/decisions", glob: "*.md" } };
  // @ts-expect-error a surface dropping the base's optional `paths` keeps no base field set.
  extend<Rule, { readonly prose?: Prose }>(rule, delta);
  // @ts-expect-error a surface retyping `paths` is not the base's surface.
  extend<Rule, { readonly paths?: number; readonly prose?: Prose }>(rule, delta);
  interface Owned {
    readonly command: string;
  }
  const server = kind<Owned>({
    name: "owned",
    locus: { kind: "at", root: ".", glob: ".mcp.json" },
    unitShape: "file",
    shape: "fields",
    registration: [{ via: "always" }],
  });
  // @ts-expect-error a surface dropping a required base field does not extend the base's.
  extend<Owned, { readonly owner?: string }>(server, { name: "unowned" });
  // A surface widening the base's is the subkind the base admits.
  assert.equal(extend<Rule, Rule & { readonly owner?: string }>(rule, delta).facts.base, "rule");
});

/**
 * A corpus `standard`: a subkind of `rule` carrying an `owner` and a `tenets` field the
 * rule's frontmatter does not document, placed in the body by the subkind's render.
 */
interface Standard extends Rule {
  readonly owner: string;
  readonly tenets?: readonly string[];
}

const standard = extend<Rule, Standard>(rule, {
  name: "standard",
  locus: { root: ".claude/rules/standards", glob: "*.md" },
  fields: { owner: "render", tenets: "render" },
  render: ({ owner, tenets, prose }) =>
    blocks(
      span(`**Owner:** ${owner}\n\n${(tenets ?? []).map((tenet) => `- ${tenet}`).join("\n")}\n`),
      ...(prose?.kind === "text" ? [prose] : []),
    ),
});

test("a subkind's plain field placed by its render emits in the body and never as a frontmatter key", () => {
  const result = emit(
    harness({
      members: [
        standard({
          name: "errors",
          owner: "platform",
          tenets: ["fail loudly"],
          paths: ["src/**"],
          prose: text`Errors carry their remedy.`,
        }),
      ],
    }),
  );
  const member = result.members.find((row) => row.kind === "standard" && row.name === "errors");
  assert.ok(member, "the subkind's member must reach the payload");
  // The base's documented key survives; the plain fields add no key beside it.
  assert.deepEqual(member.fields, [["paths", ["src/**"]]]);
  assert.match(member.body, /\*\*Owner:\*\* platform/);
  assert.match(member.body, /- fail loudly/);
  assert.match(member.body, /Errors carry their remedy\./);
  // The kind-fact row stays the base's format: a plain field reaches no row column.
  const row = result.declarations.kinds.find((candidate) => candidate.name === "standard");
  assert.equal(row?.format, rule.facts.format);
});

test("a plain field survives a second extension and keeps out of the frontmatter", () => {
  interface Tenet extends Standard {
    readonly area: string;
  }
  const tenet = extend<Standard, Tenet>(standard, {
    name: "tenet",
    fields: { area: "render" },
    render: ({ area, prose }) => blocks(span(`**Area:** ${area}\n`), ...(prose?.kind === "blocks" ? prose.values : [])),
  });
  const built = tenet({ name: "loud", owner: "platform", area: "errors", prose: text`Be loud.` });
  assert.deepEqual(built.fields, []);
  const result = emit(harness({ members: [built] }));
  const body = result.members.find((row) => row.name === "loud")?.body ?? "";
  assert.match(body, /\*\*Area:\*\* errors[\s\S]*\*\*Owner:\*\* platform[\s\S]*Be loud\./);
});

test("a subkind's plain field with no place its base's format admits refuses at authoring", () => {
  // Placed by a render the delta never declares.
  assert.throws(
    () => extend<Rule, Standard>(rule, { name: "standard", fields: { owner: "render" } }),
    /declares no `render`/,
  );
  // Placed in a body region the base's file-content body does not declare.
  assert.throws(
    () => extend<Rule, Standard>(rule, { name: "standard", fields: { owner: "region" } }),
    /declares no `field` region of slot `owner`/,
  );
  // Placed by a render over a fields-only base, which writes no body at all.
  const server = kind<{ command: string }>({
    name: "server",
    locus: { kind: "at", root: ".", glob: ".mcp.json" },
    unitShape: "file",
    shape: "fields",
    registration: [{ via: "always" }],
  });
  assert.throws(
    () =>
      extend<{ command: string }, { command: string; owner: string }>(server, {
        name: "owned-server",
        fields: { owner: "render" },
        render: () => text``,
      }),
    /not one verbatim prose value/,
  );
  // A render placing no field is a body template no field needs.
  assert.throws(() => extend<Rule, Standard>(rule, { name: "standard", render: ({ prose }) => prose ?? text`` }), /places none/);
});

test("a plain field placed in a body region lives under the base layout's field heading", () => {
  const spec = kind<{ intent?: string }>({
    name: "spec",
    locus: { kind: "at", root: "specs", glob: "*.md" },
    format: "yaml-frontmatter",
    unitShape: "file",
    registration: [{ via: "always" }],
    content: { regions: [{ region: "field", slot: "intent" }] },
  });
  const brief = extend<{ intent?: string }, { intent?: string }>(spec, { name: "brief", fields: { intent: "region" } });
  const member = brief({ name: "why", intent: "say why", prose: text`## Intent\n\nsay why` });
  assert.deepEqual(member.fields, []);
});

test("memory claims AGENTS.md through a second template carrying its absence gate", () => {
  const row = memoryKindRow(memory);
  assert.deepEqual(row.locus_glob, ["**/CLAUDE.md", "**/AGENTS.md"]);
  assert.deepEqual(row.absence_gate, [
    { template: "**/AGENTS.md", absent: ["CLAUDE.md", ".claude/CLAUDE.md", "CLAUDE.local.md"] },
  ]);
  // A relocation respells the templates, so a gate rides only the templates it names.
  const moved = memoryKindRow(relocate<Memory>(memory, { locus: { root: ".", glob: "**/CLAUDE.md" } }));
  assert.ok(!("absence_gate" in moved), "a relocated locus with no gated template carries no gate");
});
