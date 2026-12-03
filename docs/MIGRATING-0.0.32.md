# Migrating to 0.0.32

**This note covers `0.0.31` to `0.0.32` and nothing earlier.** For the
upgrade before it, read [`MIGRATING-0.0.31.md`](MIGRATING-0.0.31.md).

## 1. A file tool may not run through `node_modules`

A `{ file }` tool names a file the repository carries. A file under
`node_modules` is installed per machine: pnpm writes `.bin` entries as
shell shims that embed the checkout's absolute path. The lock fingerprinted
those bytes, so `check` passed in the checkout that ran `emit` and failed
with `root.fresh` in every other worktree, machine and CI run.

Before:

```ts
export const moon = tool({ name: "moon", file: "tools/node_modules/.bin/moon" });
```

0.0.32 refuses it at emit:

```
tool: `tools/node_modules/.bin/moon` runs through a `node_modules` directory,
which a package manager installs per machine — declare the package form
`{ package, bin, project? }` instead, whose anchored `.bin` path its lockfile pins.
```

After, declare the package form. Set `project` to the directory whose
`package.json` and lockfile pin the package, when that directory is not the
program's own:

```ts
export const moon = tool({ name: "moon", package: "@moonrepo/cli", bin: "moon", project: "tools" });
```

The project's `package.json` must name its `packageManager`, because temper
reads the lockfile it names and never guesses.

## 2. A collection entry key is one address segment

An embedded value's collection entry key becomes part of a leaf address,
and the address grammar has no escaping. A key carrying `/` composed and
checked clean on 0.0.31, but it spelled an address the grammar cannot cut.

Before:

```ts
embeddedMemberValue({
  kind: decision,
  key: "surface-authority",
  leaves: { chosen: "x" },
  collections: { alternatives: [{ key: "the/other.way", leaves: { rejected: "y" } }] },
});
```

0.0.32 refuses it at emit:

```
embedded member `decision` `surface-authority`: collection `alternatives`
entry key `the/other.way` is one address segment — non-empty and carrying
no `/`, the separator its address is cut at
```

After, rename the key to one segment. Dots are fine: `the-other.way`.

## 3. Re-emit, and commit `.temper/.gitignore`

`emit` now writes `.temper/.gitignore` (naming `node_modules/` and the tap
log) whenever the workspace lacks one, and appends only missing lines to
one you have. Commit it.

Re-emitted projections change in two ways:

- An invariant topic's `**Tell:**` and `**Held by:**` are separate
  paragraphs.
- A playbook rule's pointer names the forms of its skill's topics: "For a
  standard in this area, use the `<name>` skill: it routes to one topic per
  standard." A playbook whose topics are all procedures renders as before.

The lock records the engine that wrote it, so a 0.0.32 `check` over a
0.0.31 lock reports `root.engine-matches`. Run `temper emit .temper` and
commit what moves.

## Optional: principles your nodes rest on

A requirement is intent a member fills. A principle that nodes rest on and
no member fills (a manifesto tenet) is not one: declared as a requirement,
it reports unfilled on every run, and `required: false` only quiets that.
Declare it as your own kind instead, compose it in the host where you keep
your principles, and cite it by mention in the words of the nodes that
rest on it:

```ts
const tenet = kind<{ says: string }>(
  { name: "tenet", locus: { kind: "embedded" }, unitShape: "file", leaves: { says: true } },
  { render: (v) => `${v.leaves.says}\n` },
);
const sixth = embeddedMemberValue({ kind: tenet, key: "tenet-6", leaves: { says: "…" } });
const manifesto = memory({ name: "CLAUDE", prose: blocks(sixth) });
// admit: [...admission(), { host: memory, admits: [tenet] }]

why: text`Rests on ${mentionOf(manifesto, sixth)}.`,
```

The citation renders from the tenet, the lock records it as an edge a
contract can judge, and a citation of a tenet you do not compose refuses
at emit. Drop the tenet requirements, and the `serves` edges that named
them.
