# Does a shell read open a path gate on current Claude Code?

`specs/builtins.md`, "The shipped kinds" (~line 211–217), and decision 0061
state that only a file tool (Read, Edit, Write) opens a path gate and that "a
shell read of the same path, or a search tool's, opens no path gate" (probed
2.1.281). The code follows that claim: `sdk/src/contract.ts:226`
(`mention-reachable` guidance) and `explain`'s load narration.

A probe on Claude Code 2.1.333 (2026-12-01, headless `claude -p
--setting-sources project`, InstructionsLoaded tap as the record) contradicts
it for simple single-file reads:

| Command | `path_glob_match` loads |
|---|---|
| `cat src/path.rs` | 2 |
| `sed -n 1,5p src/path.rs` | 2 |
| `cat src/path.rs \| head -5` | 0 |
| `grep -n fn src/path.rs` | 0 |

Field ticks since 2026-11-30 that used only Bash also loaded path-scoped rules.

The spec section carries the claim, so the correction is a `specs:` edit
(PROTOCOL, "Questions are raised per class"; 0105) that plan cannot make, and
any code entry would rest on it.

**Needed:** an interactive session corrects the section (and supersedes or
amends 0061) to the 2.1.333 behavior, citing this probe and naming which forms
are verified (the four above; the boundary rule beyond them is UNVERIFIED),
keeping pipelines and searches as opening no gate. Derive then files the
conformance entry for `sdk/src/contract.ts` and the `explain` narration.

**Recommended:** state the probed forms only — a simple single-file shell
read opens the gate; a pipeline or a search opens none, as probed — rather
than generalize a rule from four commands.
