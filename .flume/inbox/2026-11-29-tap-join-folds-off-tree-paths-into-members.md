# The telemetry join counts a user-scope load as the project's member

Found 2026-11-29 (temper 0.0.27). `temper explain CLAUDE` narrates "`InstructionsLoaded` — 250 of 613". The log holds 244 loads of the project's `CLAUDE.md` and 6 of `~/.claude/CLAUDE.md`, the user-level memory. `telemetry.rs` `normalize_instructions_loaded_identity` falls back, on a `path_to_id` miss, to `fold_file_id(parent, path)`: the bare stem. Any path anywhere whose stem matches a member joins to that member, so a user-scope `CLAUDE.md` counts as the project memory, and a `rust.md` outside the tree would count as the `rust` rule.

`specs/model/contract.md`, "edge", and 0106: a target outside the tree is undecidable here and collapses to one coverage note naming the scopes temper does not read. A load from outside the project root is evidence about a scope temper does not govern, not about a member. `pipeline.md`, "Telemetry": a reader states what it tolerates "out loud — a count in the narration, never a silent skip".

Acceptance:
- **new:** an `InstructionsLoaded` record whose path lies outside the project root joins no member and enters no member's denominator;
- **new:** the narration counts such records in one line naming them as outside the project, never silently;
- **kept:** a linked worktree's in-tree loads still join their members.

Depends on `2026-11-29-tap-records-absolute-paths-under-a-relative-root.md`. Until that ships, every in-tree record is absolute too, and only the stem fallback joins it.
