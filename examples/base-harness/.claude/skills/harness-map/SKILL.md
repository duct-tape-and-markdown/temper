---
# temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file.
name: "harness-map"
description: "How to operate the temper gate over this repository's harness and documentation corpus. Use when a temper finding appears, before editing anything under .claude/ or docs/, or when adding a member to .temper/. Its contracted requirements: `conduct`, `documented-spine`, `governance`, `operations`, `orientation`, `standards`."
---
# Operating the temper gate

`temper` is one gate over a Claude Code harness, placed wherever the harness is
authored, changed, or used. This skill is how to *operate* that gate. It carries no
opinion about what a good harness is — that lives in the SDK program's contracts,
which you bind, extend, or fork.

## Run the gate

- `temper install` — the one on-ramp: a discovery report, then one question
  (represent this project as a temper program? — every answer flag-spelled, e.g.
  `--yes`, no invisible state). Yes lifts the harness into an SDK program, runs the
  first `emit`, and places the session-start hook, guard hook, schema modeline, and
  managed-by notes; no wires the session-start hook alone. Re-running converges: an
  unchanged harness is a no-op.
- `temper emit` — compile the program into its projections and lock. Change the
  module or prose file that owns a member, then emit; never edit a projection, since a
  direct edit is drift that `check` and `guard` report.
- `temper check .` — the gate, run at the harness root. It validates two greens: every built-in
  contract is itself admissible, and every artifact conforms to the contract for its
  kind. It exits non-zero on a `required`-severity violation; add `--deny-advisories`
  to also fail on advisory ones.
- `temper schema --kind <kind>` — emit the active contract as an editor JSON Schema,
  the same gate shifted to the keystroke.

## Author a custom kind's layout

When a host document interleaves prose and typed members — a spec with its
invariants, a rule with its clauses — declare a **layout** on the kind and author
the document in place. A layout types the body's heading tree in three
primitives: **prose** (verbatim words), a **field section** (a heading whose span
fills a named field, intent among them), and a **member collection** (a heading
whose child headings are each one member of a named kind). A field section the
kind marks as an edge field declares the member's edges, `satisfies` among them.

A layout has one face — the reader: the document is the authored home, so `check`
reads its members off the file and `emit` never regenerates it. Author the prose
and the members directly; declaring the layout is what puts that content under
the gate.

## Read a diagnostic

Each finding names its clause (the `code`, e.g. `skill.forbidden-keys`), the artifact
it is about, and what failed. A `required` finding blocks; an `advisory` one is a
recommendation. The clause id is the contract clause that fired — read it against the
contract for that kind to see exactly what was checked.

## Change the harness

The method, whatever the harness:

1. **Find what is contracted near the change.** Read this map's topic for the
   requirement, pattern or kind your change touches before touching it.
2. **Satisfy, extend, amend — and only then add.** Fill an existing requirement
   with a `satisfies` edge; failing that, extend the member that owns it; failing
   that, amend the requirement's intent. Add a new requirement last, and write its
   prose first.
3. **Declare intent before structure.** Say what a member is for before choosing its
   kind, its fields, or its edges.
4. **Read a finding as feedback on the contract.** A finding is a true positive by
   construction — the clause is decidable, so it never guesses. **Fix the artifact**
   when the contract is right; **challenge the contract** when the clause is wrong for
   this harness — tune its severity, change its parameters, or drop it, through the SDK
   program's `expect` overrides, compiled into the lock at `emit`. A softened clause is a contract
   change, and the diff says so out loud — never contort an artifact around a clause
   you disagree with. Unsure which is wrong? Surface it rather than guess.

### Anti-patterns

- **Editing a projection.** Change the owning module or prose file and re-run
  `temper emit`; a direct edit is drift.
- **A silent second owner.** A member that does a requirement's job without a
  `satisfies` edge to it splits the job with no record of who owns it.
- **An edge read as a foreign key.** An edge carries intent — why one member points
  at another — not only that the target exists.
- **One fact spelled twice.** State it in one member and reference it from the rest.

### Guards

This map's guidance is advisory: it says what is contracted, never that the harness is
closed, and new members are expected. The map is a projection of the program, so where
the two disagree the source wins until `temper emit` refreshes the map.

## This harness

Read the topic file for what you are about to change before changing it: it carries what this harness declares there and why.

### Patterns

- When you change the gate hooks, read [pattern-gate-hooks.md](pattern-gate-hooks.md).
- When you change the `corpus` playbook, read [pattern-playbook-corpus.md](pattern-playbook-corpus.md).

### Requirements

- When you fill, change, or move the `conduct` requirement, read [requirement-conduct.md](requirement-conduct.md).
- When you fill, change, or move the `documented-spine` requirement, read [requirement-documented-spine.md](requirement-documented-spine.md).
- When you fill, change, or move the `governance` requirement, read [requirement-governance.md](requirement-governance.md).
- When you fill, change, or move the `operations` requirement, read [requirement-operations.md](requirement-operations.md).
- When you fill, change, or move the `orientation` requirement, read [requirement-orientation.md](requirement-orientation.md).
- When you fill, change, or move the `standards` requirement, read [requirement-standards.md](requirement-standards.md).

### Kinds

For the contract in force over a kind — its counsel, locus, fields, edges and clauses — read [kinds.md](kinds.md).
