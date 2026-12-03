# Migrating to 0.0.31

**This note covers `0.0.30` to `0.0.31` and nothing earlier.** For the
upgrade before it, read [`MIGRATING-0.0.30.md`](MIGRATING-0.0.30.md).

## 1. A summary is written from the nodes, not from `line`

`InvariantNode.line` and `FactNode.line` are removed. An invariant node
carries its `title` and `rule`, and a fact node its `claim`.
`summaryOf(key, nodes, line?)` takes the nodes themselves. Its optional
third argument writes each line from a node's fields, and defaults to the
invariant's rule or the fact's claim.

Before, a title-led summary built `{ line }` objects by hand. Since 0.0.30's
`InvariantNode` did not carry its title, the program kept a local wrapper to
read it back:

```ts
const invariant = (init: InvariantInit): InvariantNode & { readonly title: string } => ({
  ...invariantOf(init),
  title: init.title,
});

summaryOf("rules", invariants.map((node) => ({ line: `**${node.title}.** ${node.line}` })));
summaryOf("facts", facts.map((node) => ({ line: `**${node.line}**` })));
```

0.0.31 fails the program's typecheck:

```
error TS2345: Argument of type '{ line: string; }[]' is not assignable to
parameter of type 'readonly (InvariantNode | FactNode)[]'.
error TS2339: Property 'line' does not exist on type 'InvariantNode'.
```

After, pass the nodes and drop the wrapper. `invariantOf` returns a node
that carries its title:

```ts
summaryOf("rules", invariants, (node) => `**${node.title}.** ${node.rule}`);
summaryOf("facts", facts, (node) => `**${node.claim}**`);
```

For each node the line is the same text 0.0.30 wrote, so the summary's
bytes do not change.

## 2. An uncited fact source is typed

A fact's `source` is cited text, or `{ unverified: "<what is missing>" }`.
The gate reads the marker, never words in the text. A source string that
begins `UNVERIFIED` is therefore a citation to 0.0.31, and no contract
reports it.

Before:

```ts
factOf({ key: "tag-immutable", claim: "...", detail: "...", source: "UNVERIFIED: no registry doc found" });
```

After:

```ts
factOf({ key: "tag-immutable", claim: "...", detail: "...", source: { unverified: "the registry's documented tag policy" } });
```

The page renders `**Source:** unverified — <what is missing>`. With
`vocabularyContracts` bound, `check` reports the fact at advisory
(`fact.deny.sourced`) until a citation replaces the marker. A blank
`source`, or a blank `unverified`, refuses at emit.

## 3. Re-emit

Every fact row gains a `sourced` leaf, and the vocabulary and tool kinds
declare new leaves (`through`, `remainder`, `project`). A 0.0.31 `check`
over a lock 0.0.30 wrote reports a `root.engine-matches` advisory naming
both versions.

Run `temper emit .temper` and commit the lock. If your program uses
neither change above, the re-emit changes the lock and nothing else.
