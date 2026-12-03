# Migrating to 0.0.33

**This note covers `0.0.32` to `0.0.33` and nothing earlier.** For the
upgrade before it, read [`MIGRATING-0.0.32.md`](MIGRATING-0.0.32.md).

## What moves

A playbook's standards (its `standard({ invariants })` topics) now render
whole in the playbook's path-bound rule: each invariant with its rule, why,
tell and holder. Before, they were skill topic files behind a one-line
summary. Procedures and facts stay skill topics. Your program does not
change: the same `playbook({ topics })` call emits the new layout.

The reason is reach. Claude Code loads a path-scoped rule when an agent
reads or edits a matching file, once per session, but loads a skill's
topic only when an agent opens it. In temper's own sessions, the
engineering rule loaded in 76 of 401 and the skill holding its standards
was opened in none.

The cost is the rule's size, paid once in each session that touches the
area, never at launch (a playbook with no path trigger already loads its
rule at launch, and its standards now load with it). For scale, the
standard topics that move into a rule, measured from each repository's
projection before this release:

| Harness | Area | Moves into the rule |
|---|---|---|
| temper | engineering | 16.4 KB (the rule was 1.4 KB) |
| temper | design | 2.4 KB |
| flume | engineering | about 21 KB |
| Cascade | architecture | about 3.7 KB |
| Cascade | spec-authoring | about 2.6 KB |
| Cascade | gaps | about 1.2 KB |
| Cascade | testing | about 1.1 KB |

An area too large to pay that on every touch can split into playbooks with
narrower path triggers.

## 1. A playbook of standards only emits no skill

If every topic of a playbook is a standard, it now emits its rule alone:
no skill, no topic files, no pointer line. `Playbook.skill` is optional
and absent there, so code that reads `playbook.skill` must handle that.

What only a skill can carry refuses at emit, rather than vanishing:

```
playbook `engineering`: every topic is a standard, so it emits no skill — and it declares `satisfies.skill`, which the skill fills; add a procedure topic for the skill to route to, or drop them.
```

The same refusal names a `precondition` ("which requires the skill in
context") and task scripts. Drop the field, or move a requirement the skill
filled to `satisfies.rule`. flume's engineering playbook
(`satisfies: { skill: [...] }`) and Cascade's `testing` area
(`satisfies.skill`) both hit this.

## 2. A standard is no longer a topic member

`playbook.topics` no longer holds a standard, so a mention that found one
there (`playbook.topics.find((t) => t.name === "…")`) finds nothing. Cite
the rule that now carries the standard:

```ts
text`(“One job, one home” in the ${mentionOf(playbook_engineering.rule)} rule)`
```

## 3. An invariant belongs in a rule

The vocabulary's `admission()` now admits an invariant in a rule, and
refuses one composed in a skill topic or supporting document. A standard
declared through `standard()` lands in the rule for you. An invariant you
composed into a topic by hand refuses at emit: declare it as a standard.

## 4. A standard's keys share the rule

*Added after release, 2026-12-03.*

A standard's directives and orientations now sit in the area's rule, so
their keys must be unique across the whole rule: across every standard
and the rule's facts. On 0.0.32 each standard was its own file, so a key
needed to be unique only there. A program that restarts its numbering in
each standard (`direct("1", …)` in more than one) emitted on 0.0.32. On
0.0.33 its emit fails with:

```
Error: duplicate identity key `rule:engineering/directive/1`
```

That error comes from inside the SDK, not from a refusal naming the fix.
The next release replaces it with a refusal naming both topics.

Give each key a name unique in the area, for example
`direct("narration-1", …)`. Nothing else changes: a key is still exactly
what you write.

## 5. Re-emit

Run `temper emit .temper` and commit what moves: each rule grows, and the
reaped topic files (and a standards-only playbook's skill) are removed.
Emit removes the files but can leave an empty skill directory behind,
which git does not track. A 0.0.33 `check` over a 0.0.32 lock reports
`root.engine-matches` until you do.
