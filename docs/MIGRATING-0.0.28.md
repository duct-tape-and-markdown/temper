# Migrating to 0.0.28

**This note covers `0.0.27` to `0.0.28` and nothing earlier.** For the
upgrade before it, read [`MIGRATING-0.0.27.md`](MIGRATING-0.0.27.md).

## 1. Spread the reference playbook

`reference()` returns a playbook now: a routing rule plus the `temper`
skill. `harness({ members })` takes members, so spread it.

Before (0.0.27):

```ts
members: [memory_CLAUDE, reference()],
```

After (0.0.28):

```ts
members: [memory_CLAUDE, ...reference().members],
```

A program using `defaultPatterns()` needs no change.

## 2. Re-emit

Run `temper emit .temper`, then commit the settings, the lock and the
reaped files together.

- **The gate hooks re-render** with `onFailure: "block"`. Until you
  re-emit, `check` reports them stale. The field needs Claude Code v2.1.295
  or later.
- **The reference skill's topic files are removed.** `kind-*.md`,
  `requirement-*.md` and the index go, and `SKILL.md` becomes the static
  skill. Ask `temper explain` (no target, or `kind:<k>`,
  `requirement:<name>`, `pattern:<id>`, `<member>`) for what they carried.
- **A routing rule appears** at `.claude/rules/temper.md`, naming the
  temper command your gate hooks run. With a settings member, the settings
  gain an allow for that command's `explain`.
