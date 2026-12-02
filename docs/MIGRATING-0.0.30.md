# Migrating to 0.0.30

**This note covers `0.0.29` to `0.0.30` and nothing earlier.** For the
upgrade before it, read [`MIGRATING-0.0.29.md`](MIGRATING-0.0.29.md).

## 1. A layout field heading must name its slot

A layout kind's field section now binds only the heading that names its
slot. A heading names a slot when the two agree in their ASCII letters and
digits, case aside: `## Intent` names `intent`, and `## Depends on` names
`dependsOn`.

In 0.0.29 a field slot took the next heading whatever it said, so a
missing section let a later heading shift into the slot and fill it. In
0.0.30 a missing section reads empty, and a heading that names no slot is
refused.

Before, a kind with one field slot, `intent`:

```ts
const spec = kind<{ intent?: string }>({
  name: "spec",
  locus: { kind: "at", root: "specs", glob: "*.md" },
  unitShape: "file",
  registration: [{ via: "always" }],
  content: { regions: [{ region: "field", slot: "intent" }] },
});
```

and a document whose section is headed `Purpose`:

```markdown
# Model

## Purpose

Why the model exists.
```

0.0.29 read `Purpose` into `intent`. 0.0.30 refuses it, at `emit` and at
`check`:

```
$ temper emit .temper
Error: temper::layout::unadmitted

  × ./specs/model.md: heading `Purpose` fits no declared layout region; a
  │ field section's heading names its slot, case and punctuation aside (`##
  │ Depends on` names `dependsOn`)
```

After: rename the heading to `## Intent`, or rename the slot to
`purpose`, so the two agree.

A layout that declares two field slots reducing to one name
(`depends_on` and `dependsOn`) is refused as
`layout.slot-key-collision`, since no heading could name just one of
them. Rename one slot.

## 2. An admitted host composes only what its admission names

Where a program declares an admission over a host kind (`admit: [{ host,
admits }]`), the admitted kinds are now the whole of that host's member
bodies. Two shapes that emitted in 0.0.29 now refuse.

A bare text span inside `blocks(...)`:

```ts
admit: [{ host: memory, admits: [decision] }],
// ...
memory({ name: "CLAUDE", prose: blocks(chose, text`Run the tests before you push.`) }),
```

```
Error: member `CLAUDE`: a bare prose span sits in the composed body of
host kind `memory`, whose admission names its blocks — compose the body
from the admitted kinds, or set `prose: true` on the host's admission
(specs/model/representation.md, "nesting").
```

A body that is a plain `text` or `file()` value:

```ts
memory({ name: "CLAUDE", prose: text`Run the tests before you push.` }),
```

```
Error: member `CLAUDE`: a text() body is prose alone, in a member of host
kind `memory`, whose admission names its blocks — compose the body from
the admitted kinds, or set `prose: true` on the host's admission (specs/
model/representation.md, "nesting").
```

Both messages appear inside `emit`'s `temper::drift::sdk_program_failed`
error. What to do, either of:

- **Type the span** as one of the kinds the admission names, so every
  part of the body is a block the gate can read.
- **Admit prose** on that host: `{ host: memory, admits: [decision],
  prose: true }`. The body then emits as it did in 0.0.29.

A host kind with no admission is unaffected. So is text temper writes in
full: the counsel and guidance rules, and the `temper` reference skill
with its routing rule.

## 3. The playbook's `execution` and `preloadedBy` are gone

`PlaybookInit.execution`, `PlaybookInit.preloadedBy` and the
`PlaybookExecution` type are removed from `@dtmd/temper/patterns`. Setting
either field already refused at emit in 0.0.29, so this changes no
working program's output. A program that still names one fails its
typecheck:

```
Error: temper::drift::typecheck_failed

  × the program's typecheck (`root/tool/tsc`, project .temper/tsconfig.json)
  │ reported errors:
  │ harness.ts(3,15): error TS2305: Module '"@dtmd/temper/patterns"' has no
  │ exported member 'PlaybookExecution'.
  │ harness.ts(17,7): error TS2353: Object literal may only specify known
  │ properties, and 'execution' does not exist in type 'PlaybookInit'.
```

Delete the field and the type reference.

## 4. Re-emit

The lock records the engine that wrote it, so a 0.0.30 `check` over a
lock 0.0.29 wrote reports a `root.engine-matches` advisory naming both
versions. It is a warning, so the exit code does not change unless you
run with `--deny-advisories`.

Run `temper emit .temper` and commit the lock. For a program that needs
none of the changes above, the re-emit changes only the lock's engine
stamp.
