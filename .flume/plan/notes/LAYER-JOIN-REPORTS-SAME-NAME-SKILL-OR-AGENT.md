# Same-name skill/subagent across a joined layer: shipped

- Joined members read off the lock's top-level `[[<kind>]]` rows
  (`drift::parse_lock`); nested rows (with `host`) are skipped. A row with
  no `name` refuses the join, matching the fail-closed join.
- Host side reads discovered members (`by_kind` Features ids), not the host
  lock: an unemitted project skill still loads. Agent ids are the
  frontmatter `name`, which is the runtime's identity too.
- Precedence lives in `builtin_kind::SAME_NAME_PRECEDENCE` with its cite.
  The finding `layer.same-name-across-scopes` treats every joined layer as
  the personal scope. An org policy lock joined with `--layer` that carries
  members would get the same "personal" framing, which is wrong for it.
  0127 frames the user level as the member-carrying layer, so this holds
  today. If org locks start carrying members, the layer needs a scope mark.
