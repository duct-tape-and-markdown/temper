# A simple shell read of a matching path opens a path gate (Claude Code 2.1.333)

`specs/builtins.md` (~line 214) and decision 0061 say a path gate opens only when a file tool (Read, Edit, Write) touches a matching path, and that "a shell read of the same path" opens none. Verified then against 2.1.210. The `mention-reachable` clause's guidance (`sdk/src/contract.ts`) and `explain`'s load narration carry the same fact.

Probed 2026-12-01 on Claude Code 2.1.333: headless `claude -p --setting-sources project` in this repo, one Bash command each, with temper's InstructionsLoaded tap as the record.

| Command | `path_glob_match` loads |
|---|---|
| `cat src/path.rs` | 2 (`rust.md`, `engineering.md`, trigger `src/path.rs`) |
| `sed -n 1,5p src/path.rs` | 2 (same) |
| `cat src/path.rs \| head -5` | 0 |
| `grep -n fn src/path.rs` | 0 |

The field record agrees: since 2026-11-30, build ticks that used only Bash (one had 54 Bash calls and no Read) loaded `rust.md` and `engineering.md` with a `src/` trigger path.

So on 2.1.333, a simple single-file shell read opens the gate, and a pipeline or a search doesn't. That's one probe per form, so the boundary's exact rule is UNVERIFIED beyond these four.

Acceptance:
- **new:** `builtins.md` and 0061 state the 2.1.333 behavior with this probe as the citation, and say which forms are verified;
- **new:** the clause guidance and narration that say "a shell read opens none" follow the corrected fact;
- **kept:** a pipeline or search command still reads as opening no gate, until a probe says otherwise.
