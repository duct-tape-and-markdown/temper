# ZERO-CONSUMER-EXPORTS-NARROW-THIRD shipped as filed

TAP_TOOL_KEY and TAP_DECLARATION_KEY (sdk/src/builtins.ts) lose `export`;
RULES_DIR and SKILLS_DIR (src/builtin_kind.rs) drop `pub`. Re-grep confirmed
no reader outside each module; all gates green, emit dry-run 22 unchanged.

Observed, not taken: `cargo doc --document-private-items` warns on public docs
linking private items in src/admissibility.rs (KIND_COLLISION_RULE,
CLAUSE_COLLISION_RULE, LOCAL_LOCUS_RULE, REGISTRATION_LOCUS_RULE). Pre-existing;
the gate runs --quiet so it does not fail, but the links break under a plain
`cargo doc`.
