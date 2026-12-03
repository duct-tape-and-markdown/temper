# Migrating to 0.0.34

**This note covers `0.0.33` to `0.0.34` and nothing earlier.** For the
upgrade before it, read [`MIGRATING-0.0.33.md`](MIGRATING-0.0.33.md).

## 1. Keys in one rule are unique, and `emit` says so

Since 0.0.33 a playbook's standards render in the area's rule, so a key
must be unique across the rule's facts and every standard
([`MIGRATING-0.0.33.md`](MIGRATING-0.0.33.md), section 4). On 0.0.33 a
collision failed with a raw `duplicate identity key` error from inside the
SDK. 0.0.34 refuses it by name:

```
playbook `engineering`: directive `1` is keyed by topic `narration` and topic `one-copy` — the rule hosts the area's facts and every standard in one key space, so give one of them another key.
```

Any other host refuses a repeated key the same way:

```
`memory:CLAUDE` composes two `directive` values keyed `1`, both at `memory:CLAUDE/directive/1` — a key is unique under its host. Give one of them another key, or merge the two into one value.
```

Give each key a name unique in its host, for example
`direct("narration-1", …)`. A key is never rewritten for you, since the
key you write is the node's address.

## 2. Path rules reach shell commands

Claude Code loads a path-scoped rule only when a file tool, or a plain
single-file `cat`, `head` or `sed -n`, opens a file in its area. Pipes,
redirects, `cd &&`, recursive searches and every shell write load nothing
(anthropics/claude-code#95083, #90450). 0.0.34 adds `temper deliver`,
which runs after each `Bash` and `Grep` call. Each word of the command
that names a file or a directory in a rule's area attaches that rule, once
per session and agent, and again after a compaction. It never blocks a
command, and it never attaches a rule the agent already holds.

A program built on `defaultPatterns` gets it on re-emit: `settings.json`
gains three hooks, all running `temper deliver .`:

| Event | Matcher | What it does |
|---|---|---|
| `PostToolUse` | `Bash\|Grep` | attaches the rules the call touched |
| `InstructionsLoaded` | — | records the rules Claude Code loaded itself |
| `PostCompact` | — | forgets what was held, since compaction drops it |

To opt out:

```ts
const base = defaultPatterns({ typecheck, delivery: false });
```

A program that composes its own hooks gets none. Add them with
`...deliveryHooks()` from `@dtmd/temper/patterns`, passing the same `tool`
your gate hooks run, if they run one.

What reaches the agent and when:

- **Reached:** a path in the command that exists after the call, including
  inside a pipe, a `;` or `&&` list, or a redirect target, and a directory
  inside a rule's area (`grep -r x src/`).
- **Out of reach:** a variable, a glob the shell expands, a path reached
  through `cd`, a heredoc's body, a path inside another program's
  argument (`python -c`), and a search over a directory wider than any
  rule's area (`grep -r x .`). The next file the agent opens reaches it.
- **Long rules:** Claude Code caps a hook's context at 10,000 characters.
  A longer rule arrives whole in parts split at its top-level headings,
  the rest on the agent's next `Bash` or `Grep` calls.
- **Cost:** one engine start per `Bash` or `Grep` call, about 35 ms, and
  each rule's text at most once per context.

The held set is one file per session in the system temp directory.

## 3. The `temper` skill's description

The shipped `temper` skill now says to invoke it first, before running
`temper emit`, `check` or `explain`, reading a finding, or changing the
harness. A program that declares its own description through
`reference({ description })` keeps it. Writing your own skills'
descriptions the same way, as an imperative naming the step that needs
the skill, is advice, not a gate (`specs/distribution.md`).

## 4. Re-emit

Run `temper emit .temper` and commit what moves: the `temper` skill's
description, the delivery hooks in `settings.json` if you use
`defaultPatterns`, and the lock. A 0.0.34 `check` over a 0.0.33 lock
reports `root.engine-matches` until you do.
