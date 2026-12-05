# Migrating to 0.0.36

**This note covers `0.0.35` to `0.0.36` and nothing earlier.** 0.0.35 had no
breaking changes; for the upgrade before it, read
[`MIGRATING-0.0.34.md`](MIGRATING-0.0.34.md).

## 1. A node's `inputs` is now `pathClaims`

An invariant's check names the file that carries it (`in`). Through 0.0.35
the lock stored a hash of that file, so every edit to it turned the lock
stale even when the check still lived there. 0.0.36 claims the file by its
path instead. The field that carries it on a composed node is renamed to say
so.

Before:

```ts
const node = invariantOf({ /* … */ held: { check: suite, in: "tests/it/flat_tree.rs" } });
const posture = rule({
  name: "posture",
  inputs: [...node.inputs],
  prose: doc(sectionOf("Posture", node)),
});
```

After:

```ts
const node = invariantOf({ /* … */ held: { check: suite, in: "tests/it/flat_tree.rs" } });
const posture = rule({
  name: "posture",
  pathClaims: [...node.pathClaims],
  prose: doc(sectionOf("Posture", node)),
});
```

`InvariantNode.inputs` and `TopicBody.inputs` are both now `pathClaims`.
`standard()` and `playbook()` carry the claims onto the area's rule for you,
so a program built on them needs no change.

## 2. Restore a hash where the content is the claim

A path claim proves the file is there, not what it says. Where an invariant
rests on the file's content (a lint rule, or a configuration file such as
`knip.json`), declare it as an input on the member, which keeps the hash and
reports an edit:

```ts
inputs: [input(import.meta.url, "../../knip.json")],
```

The path is relative to the module that states it. The first emit on 0.0.36
lists each hash it drops as a `dropped-input` line and names the member to
add it to.
