# PROVIDER-FACT-LITERALS-FOLD-THIRD

Shipped as a shape fold. builtin_kind gains RULE, MEMORY, HOOK, SETTINGS,
SETTINGS_LOCAL, SETTINGS_FILE, RULES_DIR, SKILLS_DIR, PERMISSIONS_KEY,
STATUS_LINE_KEY, the SessionStart/PreToolUse/PostToolUse event names, and the
handler type/command keys. Every named site in install, read, coverage_note,
drift and kind now reads them. builtin_kind's own tap binding and payload
classifier read the same constants.

Residue outside this entry's sites, seen while folding:
- reporter.rs:79-81 spells the three hook event names in its hook-event enum's
  label match. It is the same fact as the new *_EVENT constants.
- KNOWN_SURFACES spells ".claude/settings.json" as a single literal. A const
  can't concatenate CLAUDE_ROOT and SETTINGS_FILE, so the spelling stays.
- member_dir's "skills"/"rules"/"hooks" values are temper's scaffold layout,
  not Claude Code facts, so they stay literal. Only the kind-name arms fold.
- builtin_kind keeps declared_field_keys' "command", "output-style" and
  "memory-local" literal. They're inside the face, so the rule allows them.
- coverage_note's "hooks" literals fold to the existing homes
  (CollectionKeyPath::HooksEvent and kind::HOOK_HANDLER_KEY), not new constants.
