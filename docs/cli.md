# The command line

temper ships one binary with nine verbs. One of them gates, one of them
reads, four set up or compile the surface those two work over, and three are
hook bodies Claude Code runs. The surface is pre-1.0 and still moving;
`temper <verb> --help` is always current for your installed version, and the
operational definition of each verb lives in the spec corpus:
[`specs/model/pipeline.md`](../specs/model/pipeline.md) for the pipeline
verbs, [`specs/model/contract.md`](../specs/model/contract.md) for the gate
and the read side, and [`specs/distribution.md`](../specs/distribution.md)
for the hook bodies.

## check

The gate. Judges the harness against the active contract and exits nonzero
when a required clause fails. Runs offline, over committed files, with no
language runtime.

The zero-config form points at any repo with a `.claude/` and needs no
workspace, no project file, no import step:

```sh
temper check --harness .
```

With a workspace argument (default `./.temper`) it gates a temper surface
instead. `--reporter` switches the output format for machines (GitHub Actions
annotations, SARIF) without changing the verdict, and `--deny-advisories`
fails on advisory findings too, the strict CI posture.

`check` exits with one of three codes:

- `0`: it checked at least one member and nothing blocks.
- `1`: it checked and failed. A required clause fired, or `--deny-advisories`
  saw an advisory. A root with no member to check also exits 1, with a
  `harness.empty` error naming the root, because a pass over nothing reads
  exactly like a healthy one.
- `66` (sysexits `EX_NOINPUT`): the path does not exist. The
  `harness.missing` error names the path. An existing root with no member
  exits 1, not 66.

One reporter is special: `--reporter session-start` is the advisory form a
Claude Code `SessionStart` hook runs. It reads the path as a harness root,
always exits zero, and surfaces a failing contract to the session for
approval instead of blocking it. That includes the `harness.empty` and
`harness.missing` refusals.

## explain

The read verb. `check` already computes a graph of the harness: members, the
requirements they fill, the references between them. `explain` narrates one
corner of it:

```sh
temper explain review-rules
```

For a member you get its forward references, its blast radius, and its
neighborhood. For a requirement you get what fills it and how covered it is.
For a leaf address you get its citations. A name that matches more than one
thing is an error listing the qualified spellings (`member:review-rules`,
`requirement:review-rules`), and a qualified name is always accepted
directly. It reads, never gates: exit zero on every input.

## emit

The compiler. Re-emits every projected artifact whole from the authored
surface, byte-deterministically, and records what it wrote in the lock.
Emitting twice produces identical bytes or fails loudly; nondeterminism is
never silent churn. `--dry-run` reports every projection without writing,
and `--frozen` is the CI posture.

## schema

Emits the active contract as an editor JSON Schema, so the same clauses that
gate in CI also complain at keystroke time, with the guidance as hover text.
`--kind skill` narrows to one kind; omitted, you get every modeled kind keyed
by name.

## guard

The hook body for both edges of a tool call. It reads the payload on stdin,
and the payload's event says which edge it is at. Before a write, it judges
a target the lock names as a projection. After a shell call, whose payload
names no path, it judges the tree the call left. Either way it acts per the
declared enforcement mode: `note` defers, `warn` surfaces the finding
in-band, `block` refuses and names the restore. A pass prints nothing. The
mode is read live from the harness's lock; temper never escalates on its
own, and a harness with no lock reads the default `warn`. You rarely run
this by hand: `install` wires it on both hooks.

## deliver

A hook body, like `guard`. Claude Code loads a path-scoped rule when the
agent reads a file the rule covers, but not when a search or a shell command
touches that file. `deliver` closes that gap: it reads the hook payload on
stdin and attaches, as `additionalContext`, each path-scoped rule the call
touched that the agent's context does not already hold. It never blocks: it
always exits zero, and a payload it cannot read attaches nothing.

## tap

A hook body that records. It reads a hook payload on stdin and appends one
record to a per-machine, uncommitted event log under the harness's
workspace: the event, the member or path it names, the load reason, and the
session id. It never records prose. It is advisory and always exits zero,
and a payload that names no recognized event records nothing.

## install

The one on-ramp. It opens with a discovery report (what the walk finds,
members by kind, what the built-in contract says about them), then asks one
question: represent this project as a temper program?

Answering no (`--no-represent`) wires the `SessionStart` reporter alone, a
footprint of one settings entry, Node-free. Answering yes (`--yes`) scaffolds
the SDK program: it ensures the `@dtmd/temper` dependency, converts each
discovered artifact into a typed member module with your prose byte-faithful,
runs the first emit, and places the guard and the schema wiring the fresh
lock justifies. `--dry-run` reports every placement without writing.
Re-running converges; CI wiring is deliberately not a placement, the
recommended job is two lines you author yourself.

## bundle

Composes the surface into an installable Claude Code plugin plus a
`marketplace.json`, for distributing the gate through the native plugin
rails. Deterministic: re-running reproduces an identical tree. `--out` names
the plugin directory (default `./plugin`).
