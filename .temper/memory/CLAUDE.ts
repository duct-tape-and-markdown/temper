import { mentionOf, text } from "@dtmd/temper";
import { direct, doc, orient, sectionOf } from "@dtmd/temper/patterns";
import { memory } from "../kinds.ts";
import { rule_collaboration } from "../rules/collaboration.ts";
export const memory_CLAUDE = memory({
  name: "CLAUDE",
  prose: doc(
    sectionOf("temper",
      sectionOf("Identity",
        orient("3", `- **Project:** \`temper\` — a type system for the documents that program
  agents, the Claude Code harness first (skills, rules, agents, hooks,
  MCP/LSP, \`CLAUDE.md\` memory, settings, plugin & marketplace manifests).
  The harness is authored as a typed program (\`@dtmd/temper\`), compiled by a
  deterministic \`emit\` with drift routed to the authored source, and gated by
  \`check\` against a declared contract; a kind may type its body's layout, so
  document content sits under the same gate. Eight verbs ship: \`check\`,
  \`explain\`, \`emit\`, \`schema\`, \`guard\`, \`install\`, \`bundle\`, and \`tap\`,
  which hooks run. Positioning:
  \`rulesync\` makes a harness portable; marketplaces distribute; \`temper\`
  makes it *correct* — downstream of both.`),
      ),
      sectionOf("Source of truth",
        direct("5", `**Read \`specs/intent.md\` first**, then the model (\`specs/model/\`) — the source
of truth for intent and contract (\`specs/process/spec-system.md\` says how the
corpus works; history lives in git, commit bodies and tags, never in the
body text). The corpus is evergreen with a stable kernel: plan reconciles code
against it every tick; build executes one entry at a time against its cited
spec section. Intent is human-authored, never written by a phase.`),
      ),
      sectionOf("The two harnesses — read this",
        direct("7", `This repo carries **two distinct harnesses**; do not conflate them:`),
        direct("8", `1. **\`.flume/\`** — the flume build pipeline (plan → build, gated commits). Human
   territory; the \`build\` phase never edits it.
2. **\`.claude/\` + this \`CLAUDE.md\`** — the Claude Code harness. It is the *product
   domain*: the exact artifact kinds \`temper\` is built to project, and the
   environment you (and the flume build agents) run inside. It is hand-curated
   to an exemplary standard on purpose — when you touch it, hold it to the bar
   \`temper\` lints. Changes flow through human \`chore(harness):\` commits, never
   \`build:\` ticks.`),
        direct("9", `The **recursive dogfood is live** for one reason: temper runs against a real
harness — this one — so we feel what an adopter feels before they do. \`CLAUDE.md\`
and the \`.claude/\` member files are **projections** of \`.temper/\` sources; edit
the owning module or document and re-run \`temper emit\`, never the generated file
(a direct edit is drift the guard blocks). Fresh clone, before the first emit:
\`pnpm -C sdk install && pnpm -C sdk build\`, then \`npm -C .temper install\`.`),
        direct("10", `The dogfood **consumes** the product and adapts to it; it never drives the
product's design. Friction it surfaces that a real adopter would also hit is
signal — route it to \`.flume/inbox/\`. Friction that exists only because the
dogfood represents something the product already owns is the dogfood's to
absorb, never a \`src/\` change.`),
        direct("11", `Maintenance of either harness prefers **subtraction before addition**, and a
surface states the rule, never the incident that taught it — these files are
written to be read by you, and originating context is git's to keep.`),
      ),
      sectionOf("Tech stack",
        direct("13", `- **Rust**, edition 2024, toolchain 1.96+. \`cargo\` is the build/test/lint driver.
- Key crates (sanctioned set; see Cargo.toml): \`clap\`, \`miette\` + \`thiserror\`, \`serde\`,
  \`toml_edit\` (format-preserving round-trip keystone), \`gray_matter\`, \`walkdir\`,
  \`ignore\` (gitignore-honoring discovery walks — \`specs/model/adoption.md\`),
  \`globset\` (the one glob engine — already inside \`ignore\`; never hand-roll
  matching), \`sha2\`, \`regex\` (the charset mechanics behind
  \`allowed_chars\` — no author-facing \`pattern\` clause), \`insta\` (snapshot tests),
  \`tempfile\` (dev: test temp dirs).
- **flume** control plane (\`.flume/\`) runs on Node via \`@dtmd/flume\` (pnpm).`),
        orient("14", `Conventions live in \`.claude/rules/*.md\`, with no import needed.
\`collaboration.md\` loads at launch. Every other rule is \`paths:\`-scoped to its
area (\`rust.md\` and \`sdk.md\` to their trees) and loads only when a file there
is touched.`),
        direct("context-loading", `**Context loading (a known Claude Code gap).** A path-scoped rule loads only
when a file in its area is opened with Read, Edit or Write, or with a plain
single-file \`cat\`, \`head\` or \`sed -n\` (no pipe, no redirect, no \`cd &&\`).
Multi-file reads, \`grep -r\`, pipes and every shell write load nothing. Before
working in a directory, read one file there with the Read tool; after that, use
whatever is most efficient. Repeat after compaction.`),
      ),
      sectionOf("Workflow: flume drives the build",
        orient("16", `\`.flume/\` runs the autonomous build: plan reconciles the queue against
\`specs/\`; build ships one validated commit per entry. Everything operational
— conventions, commands, phase mechanics, non-negotiables — lives in
\`.flume/PROTOCOL.md\` and \`.flume/declaration.ts\`, nowhere else. Feedback
routes to \`.flume/inbox/\`, one record per file.`),
      ),
      sectionOf("Common commands",
        direct("18", `- \`cargo build\` — compile.
- \`cargo test\` — tests (prefer \`insta\` snapshots for parse/lint output).
- \`cargo clippy --all-targets -- -D warnings\` — the lint bar (afterMerge gate).
- \`cargo fmt --all --check\` — formatting (afterCommit gate); \`cargo fmt --all\` to fix.
- \`pnpm --dir sdk test\` — SDK gate: strict \`tsc\` + \`node --test\` (afterMerge gate;
  run it whenever a change touches \`sdk/**\`).`),
        orient("19", `Manual/periodic **checks** (no pipeline enforcement — a signal for a human to
read, not a bar the pipeline holds; nothing reverts on either):`),
        orient("20", `- \`cargo machete --with-metadata\` — unused-dependency scan.
- \`cargo llvm-cov --summary-only\` — coverage, no threshold enforced.`),
      ),
      sectionOf("Release cut",
        direct("22", `Interactive, never a build tick: mine the draft (\`pnpm changelog\`), curate
it into \`CHANGELOG.md\`, write the migration note a break owes, bump every
version home, re-emit every committed lock, then commit \`chore(release): cut
X.Y.Z\`, tag \`vX.Y.Z\`, and push with the tag — **the tag push publishes**.
The cut is done when the release run's registry smoke is green. The full
recipe is the \`release\` skill (its rule is path-scoped to the version homes
and the changelog; use the skill before starting); the policy is
\`specs/distribution.md\`, "Versioning".`),
      ),
      sectionOf("Operating the loop",
        direct("24", `For interactive sessions that run the loop or land its work by hand. Stops,
relaunches and commits during a run follow the \`operate-flume-loop\` playbook
and \`.flume/PROTOCOL.md\`.`),
        direct("25", `- Launch with \`pnpm loop\`: it carries \`CARGO_BUILD_JOBS=4\`. The cap is
  load-bearing; uncapped cargo linking the test binaries beside another loop
  exhausts the host's memory. For the same reason, a loop that is mid-wave
  holds the host: don't launch beside another project's running wave.
- Hand-landing a build commit runs the chain's full afterMerge list from
  \`.flume/declaration.ts\`, never a subset, and says in the commit body that it
  was merged by hand. After an engine change lands, \`cargo install --path .\`.
- After a ship that touches emit or a renderer (\`sdk/src/**\`, \`src/emit*\`,
  \`src/read.rs\`), re-emit the dogfood with the checkout's engine
  (\`cargo run -- emit .temper\`), read the diff against the entry's acceptance,
  and file an inbox record when they differ. Green fixtures are not
  acceptance, and the afterMerge dry-run emit catches only a program that no
  longer compiles.
- After a loop run, confirm its tick sessions reached the tap
  (\`.temper/tap.jsonl\` gains worktree records). A worktree without
  \`.temper/node_modules\` leaves its ticks untapped, and nothing reports it.
- The dogfood's hooks run the released engine, so a feature is unfelt here
  until a cut. When a cluster lands that the dogfood should feel, propose the
  cut.
- At session open, prune \`.flume/prior-attempts/\` of re-scoped or shipped
  entries, and \`.flume/sessions/\` when it swells.`),
      ),
      sectionOf("Quality standard",
        orient("27", `Engineering: **correct, clear, well-tested.** Member files are tiny, but
discovery walks the consumer's whole tree and \`check\` runs at session open —
tree-scale costs are real engineering; clarity still outranks any micro-opt.
Gates (\`cargo fmt\`, \`cargo clippy -D warnings\`, \`cargo test\`) validate every tick.`),
      ),
      sectionOf("Non-negotiables",
        direct("29", text`- NEVER force-push, amend pushed commits, or \`--no-verify\`.
- **Never silently fill a spec/product gap — challenge it.** The auto-loaded
  \`${mentionOf(rule_collaboration)}\` rule carries this, and the investigation and search-first
  discipline with it — it is already in context, so it is not restated here.`),
      ),
      sectionOf("Working context",
        direct("31", `The session ledger (parked threads, queued human halves) and the board live outside this public repo, in a private
working-context repo. A machine-local \`CLAUDE.local.md\` (ignored by git)
names where. Read the board and ledger at session open to pick the session's
one focus. Operational and personal material goes there, never into this
repo. Interactive sessions maintain it; no autonomous phase reads or writes
it. It orients and never governs: a rule a session or tick must follow lives
in this repo's harness.`),
      ),
    ),
  ),
});
