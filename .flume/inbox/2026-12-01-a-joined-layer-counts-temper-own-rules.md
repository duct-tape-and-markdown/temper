# A joined user layer lists temper's own synthesized rules as user-scope members

From dotclaude's split (c5f5fb4) and `temper explain --layer ~/repos/dotclaude/user/.temper` on 0.0.28 (2026-12-01). The joined layer lists `rule temper-sdk`, `rule temper-guidance-memory` and `rule temper-guidance-skill` beside the posture and playbooks. temper synthesizes them into the user program (the SDK authoring rule, 0091's per-kind guidance rules), and they're scoped to that program's own sources and kind loci. dotclaude's link.sh never delivers them, so they never reach `~/.claude`. 0127 has no rule finding today, so nothing false fires. But the side-by-side review John wants reads them as user-level intent, and any future rule-overlap view would count them.

`temper-sdk` and `temper-guidance-<kind>` are temper's reserved names (an authored rule at either refuses), so they can be told apart mechanically.

Acceptance:
- **new:** a joined layer's narration and its cross-scope findings leave out the layer's members at temper's reserved names, and say so in one line naming how many;
- **kept:** the host's own reserved members narrate as today, and the joined layer's gate still judges them.
