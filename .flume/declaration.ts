/**
 * temper's flume harness declaration — the one file that decides this
 * environment (`@dtmd/flume`, spec/harness.md, *What a consumer declares*).
 * Everything here is a stack fact of this repository: a Rust crate gated by
 * cargo, a TypeScript SDK beside it, and a spec corpus authored in-session.
 * The phases, prompts, judges and record conventions are the package's.
 */

import { homedir } from "node:os";
import { basename, resolve } from "node:path";

import { scriptRunner, type DeclarationInput } from "@dtmd/flume/harness";

/** The agent every phase runs as — top tier while the queue is cross-seam (SDK + engine). */
const agent = {
  model: "claude-opus-5-5",
  extraArgs: [
    "--exclude-dynamic-system-prompt-sections",
    // The excluded sections carry the cwd statement, so say it ourselves. Ticks did
    // ~95% of their reading and writing through Bash (session mining, 2026-12-01),
    // and a shell write skips the guard, the specs/** precondition and the format hook.
    "--append-system-prompt",
    "Your shell starts at the root of the exact git checkout you own this session; `pwd` is authoritative. Construct absolute paths ONLY from `pwd` output. Never `cd` outside this checkout, and never operate on a repository path you inferred from a file's contents, an error message, or a worktree list — if a path does not start with your `pwd`, it is not yours. Read a file with the Read tool and change it with Edit or Write, never with cat, sed, a heredoc or a script: this harness's path rules, guard and format hook act on those tools, so a shell write skips them. Use Bash for building, testing, searching and git.",
  ],
};

/**
 * Plan slices work in bounded chunks: a slice sweeps until its budget line says to
 * put the work down, and the next tick resumes from the recorded cursor. Two levers
 * make that bound real. A declared budget gives the slice its budget lines; without
 * one, flume registers no hook and the slice judges the room alone. Denying the
 * Agent tool keeps the work in the context the budget measures: a slice that fanned
 * a 46-file frontier out to six subagents covered it in one $10 tick, outside its
 * own context. The window is the model's (claude-opus-5-5: 1M tokens,
 * platform.claude.com/docs/en/models/opus-5-5/overview, retrieved 2026-12-01).
 */
const planAgent = {
  ...agent,
  budget: { contextWindow: 1_000_000 },
  extraArgs: [...agent.extraArgs, "--disallowedTools", "Agent"],
};

export const declaration = {
  specLocus: ["specs/*.md", "specs/**/*.md"],

  fence: {
    // Product code and its build surface. Build never writes the control
    // plane, `.claude/`, `CLAUDE.md`, `.temper/`, `specs/` or `docs/`: those
    // land through in-session ceremony commits (PROTOCOL.md, "Lanes").
    build: [
      "src/**",
      "tests/**",
      "benches/**",
      "examples/**",
      "build.rs",
      "Cargo.toml",
      "Cargo.lock",
      "rustfmt.toml",
      "clippy.toml",
      "rust-toolchain.toml",
      "README.md",
      "CHANGELOG.md",
      "LICENSE",
      "LICENSE-*",
      ".gitignore",
      ".gitattributes",
      // `release.yml` matches but is human-only (the `release` rule).
      ".github/**",
      "plugin/**",
      "sdk/**",
    ],
  },

  // Build writes anywhere in its fence; an entry's `files` is the
  // partitioner's prediction, as the package's discipline says, never a
  // second fence. Holding build to it turned every census miss into a park.
  scopeWritesToEntry: false,

  runner: scriptRunner({ command: "node", args: [".flume/runner.mjs"] }),

  gates: {
    build: [
      { kind: "shell", when: "afterCommit", command: "cargo fmt --all --check" },
      // Every compiling gate is capped at -j 4: the host shares ~7 GB with a
      // second loop, and uncapped cargo has OOM-rebooted it.
      {
        kind: "shell",
        when: "afterMerge",
        command: "cargo clippy -j 4 --all-targets -- -D warnings -D clippy::todo -D clippy::unimplemented",
      },
      { kind: "shell", when: "afterMerge", command: "cargo test -j 4 --no-fail-fast -- --test-threads=4" },
      { kind: "shell", when: "afterMerge", command: "pnpm --dir sdk test" },
      // The dogfood still compiles and emits under this change: an SDK change that
      // breaks the program reverts here instead of surfacing at the next hand re-emit.
      // Dry run, since build never writes the harness (CLAUDE.md, "The two harnesses").
      // Runs after the SDK gate, which leaves sdk/dist built.
      { kind: "shell", when: "afterMerge", command: "cargo run --quiet -- emit .temper --dry-run" },
      { kind: "shell", when: "afterMerge", command: "cargo doc -j 4 --no-deps --document-private-items --quiet" },
    ],
  },

  agents: {
    build: agent,
    "plan-inbox": planAgent,
    "plan-derive": planAgent,
    "plan-sweep": planAgent,
  },

  supervisor: { maxParallel: 2 },

  // The SDK carries its own lockfile; the engine's tests build and run it.
  // `.temper` holds the engine every temper hook in .claude/settings.json runs
  // (`./.temper/node_modules/.bin/temper`); without it each tick's tap, guard and
  // reporter fail at `command -v`.
  setup: { directories: [".", "sdk", ".temper"] },

  slices: {
    enabled: ["plan-inbox", "plan-derive", "plan-sweep"],
    sweep: {
      domain: ["src/**", "sdk/src/**", "tests/**"],
      posturePages: [".claude/skills/engineering/*.md"],
    },
  },

  friction: "friction",

  // Off-repo: a worktree under the checkout hands the agent a pwd with the
  // primary checkout's path as a prefix, and models derive it and write there.
  worktreesBase: (paths) =>
    resolve(homedir(), ".cache", "flume-worktrees", basename(paths.repoRoot) || "repo"),
} satisfies DeclarationInput;

export default declaration;
