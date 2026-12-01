<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# temper

## Identity

- **Project:** `temper` — a type system for the documents that program
  agents, the Claude Code harness first (skills, rules, agents, hooks,
  MCP/LSP, `CLAUDE.md` memory, settings, plugin & marketplace manifests).
  The harness is authored as a typed program (`@dtmd/temper`), compiled by a
  deterministic `emit` with drift routed to the authored source, and gated by
  `check` against a declared contract; a kind may type its body's layout, so
  document content sits under the same gate. Eight verbs ship: `check`,
  `explain`, `emit`, `schema`, `guard`, `install`, `bundle`, and `tap`,
  which hooks run. Positioning:
  `rulesync` makes a harness portable; marketplaces distribute; `temper`
  makes it *correct* — downstream of both.

## Source of truth

**Read `specs/intent.md` first**, then the model (`specs/model/`) — the source
of truth for intent and contract (`specs/process/spec-system.md` says how the
corpus works; history lives in `specs/decisions/` and git tags, never in the
body text). The corpus is evergreen with a stable kernel: plan reconciles code
against it every tick; build executes one entry at a time against its cited
spec section. Intent is human-authored, never written by a phase.

## The two harnesses — read this

This repo carries **two distinct harnesses**; do not conflate them:

1. **`.flume/`** — the flume build pipeline (plan → build, gated commits). Human
   territory; the `build` phase never edits it.
2. **`.claude/` + this `CLAUDE.md`** — the Claude Code harness. It is the *product
   domain*: the exact artifact kinds `temper` is built to project, and the
   environment you (and the flume build agents) run inside. It is hand-curated
   to an exemplary standard on purpose — when you touch it, hold it to the bar
   `temper` lints. Changes flow through human `chore(harness):` commits, never
   `build:` ticks.

The **recursive dogfood is live** for one reason: temper runs against a real
harness — this one — so we feel what an adopter feels before they do. `CLAUDE.md`
and the `.claude/` member files are **projections** of `.temper/` sources; edit
the owning module or document and re-run `temper emit`, never the generated file
(a direct edit is drift the guard blocks). Fresh clone, before the first emit:
`pnpm -C sdk install && pnpm -C sdk build`, then `npm -C .temper install`.

The dogfood **consumes** the product and adapts to it; it never drives the
product's design. Friction it surfaces that a real adopter would also hit is
signal — route it to `.flume/inbox/`. Friction that exists only because the
dogfood represents something the product already owns is the dogfood's to
absorb, never a `src/` change.

Maintenance of either harness prefers **subtraction before addition**, and a
surface states the rule, never the incident that taught it — these files are
written to be read by you, and originating context is git's to keep.

## Tech stack

- **Rust**, edition 2024, toolchain 1.96+. `cargo` is the build/test/lint driver.
- Key crates (sanctioned set; see Cargo.toml): `clap`, `miette` + `thiserror`, `serde`,
  `toml_edit` (format-preserving round-trip keystone), `gray_matter`, `walkdir`,
  `ignore` (gitignore-honoring discovery walks — `specs/model/adoption.md`),
  `globset` (the one glob engine — already inside `ignore`; never hand-roll
  matching), `sha2`, `regex` (the charset mechanics behind
  `allowed_chars` — no author-facing `pattern` clause), `insta` (snapshot tests),
  `tempfile` (dev: test temp dirs).
- **flume** control plane (`.flume/`) runs on Node via `@dtmd/flume` (pnpm).

Conventions live in `.claude/rules/*.md`, auto-loaded by Claude Code at launch
(no import needed): `rust.md` and `sdk.md` are `paths:`-scoped to their trees;
`collaboration.md` loads unconditionally.

## Workflow: flume drives the build

`.flume/` runs the autonomous build: plan reconciles the queue against
`specs/`; build ships one validated commit per entry. Everything operational
— conventions, commands, phase mechanics, non-negotiables — lives in
`.flume/PROTOCOL.md` and `.flume/declaration.ts`, nowhere else. Feedback
routes to `.flume/inbox/`, one record per file.

## Common commands

- `cargo build` — compile.
- `cargo test` — tests (prefer `insta` snapshots for parse/lint output).
- `cargo clippy --all-targets -- -D warnings` — the lint bar (afterMerge gate).
- `cargo fmt --all --check` — formatting (afterCommit gate); `cargo fmt --all` to fix.
- `pnpm --dir sdk test` — SDK gate: strict `tsc` + `node --test` (afterMerge gate;
  run it whenever a change touches `sdk/**`).

Manual/periodic **checks** (no pipeline enforcement — a signal for a human to
read, not a bar the pipeline holds; nothing reverts on either):

- `cargo machete --with-metadata` — unused-dependency scan.
- `cargo llvm-cov --summary-only` — coverage, no threshold enforced.

## Release cut

Interactive, never a build tick: mine the draft (`pnpm changelog`), curate
it into `CHANGELOG.md`, write the migration note a break owes, bump every
version home, re-emit every committed lock, then commit `chore(release): cut
X.Y.Z`, tag `vX.Y.Z`, and push with the tag — **the tag push publishes**.
The cut is done when the release run's registry smoke is green. The full
recipe is `.claude/rules/release.md` (path-scoped to the version homes and
the changelog; read it before starting); the policy is
`specs/distribution.md`, "Versioning".

## Quality standard

Engineering: **correct, clear, well-tested.** Member files are tiny, but
discovery walks the consumer's whole tree and `check` runs at session open —
tree-scale costs are real engineering; clarity still outranks any micro-opt.
Gates (`cargo fmt`, `cargo clippy -D warnings`, `cargo test`) validate every tick.

## Non-negotiables

- NEVER force-push, amend pushed commits, or `--no-verify`.
- **Never silently fill a spec/product gap — challenge it.** The auto-loaded
  `collaboration` rule carries this, and the investigation and search-first
  discipline with it — it is already in context, so it is not restated here.

## Working context

The session ledger (parked threads, queued human halves, standing flume-loop
discipline) and the board live outside this public repo, in a private
working-context repo. A machine-local `CLAUDE.local.md` (ignored by git)
names where. Read the board and ledger at session open to pick the session's
one focus. Operational and personal material goes there, never into this
repo. Interactive sessions maintain it; no autonomous phase reads or writes
it.
