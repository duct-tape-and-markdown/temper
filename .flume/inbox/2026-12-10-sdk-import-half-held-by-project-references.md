# The SDK's import half can be held by tsc project references, a rung above a test

Bears on `.flume/plan/questions/kernel-knows-the-reference-pattern.md`, whose
last paragraph names a test over `sdk/src` import specifiers as the holder.

Probed 2026-12-10, tsc 5.9.3, on a scratch copy of `sdk/` (the repo is untouched):

- `sdk/` split into two composite projects over the same flat `src/`, no file
  moved. One holds every module but the patterns (`exclude`), and one holds
  `patterns`, `playbook`, `reference` and `vocabulary` (`files`, with a
  `references` entry to the first). `tsc -b` refuses a kernel import of a
  pattern module with TS6307 ("not listed within the file list of project")
  and TS6059. A reference cycle refuses with TS6202.
- On today's tree the build refuses at `emit.ts:46` (`withReference`), plus
  the root re-exports in `index.ts`. With those two edges removed it builds
  clean in 1.7 s, and `dist/src/` comes out identical, so `package.json`'s
  `exports` map doesn't change.

What it changes against the test:

- It holds the edge in the compiler, the type rung. The refusal arrives in
  the build agent's own edit loop.
- The layer table is the build's config, one home, not a list inside a test.
  A module is classified by the project that compiles it.
- The patterns project's `files` list is explicit. A new pattern module
  outside it compiles into the kernel project, so it is held as kernel.
  That's the strict default.

What it does not hold:

- The face and the kernel import each other (`builtins` → `kind` →
  `assembly` → `builtins`), so it cannot separate them. "Reads the face only
  through its tables" stays the read's.
- Provider literals stay the read's.
- Placement: when an edge refuses, moving the logic into the kernel would
  compile.

Lift once the question is answered and the two edges move: two tsconfigs
(core, patterns) plus a test project that references both, and `build`/`test`
switching from `tsc -p` to `tsc -b`. The test project's shape is unprobed.
