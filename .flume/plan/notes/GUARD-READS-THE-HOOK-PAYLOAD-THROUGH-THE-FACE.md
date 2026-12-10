# Guard payload reads moved to the face

Acceptance read as "install.rs spells none of the payload keys": no string
literal and no backticked key in its prose. `file_path` and `replace_all`
still appear in install.rs as Rust identifiers (a local variable and a
`PendingEdit` field), which name the guard's own values, not the provider key.

The face's `classify_claude_code_hook_payload` still spells the Skill tool's
`"skill"` tool_input key inline (builtin_kind.rs), like its other envelope
keys. That is already the face, so it is no dependency-direction residue.
