# What base does a nested rule's `paths` glob resolve against?

specs/builtins.md, "The shipped kinds" (rule) says a subdirectory's own rules
load on demand once Claude works there, and is silent on the base its `paths`
globs match from. `temper deliver` (src/deliver.rs, `touches`) now fences a
nested rule to its own subdirectory (53ccb836), but still matches its globs
against root-relative paths. So a rule at `apps/web/.claude/rules/x.md` with
`paths: src/**/*.rs` never touches `apps/web/src/x.rs`.

Both fit the text: (a) the globs are project-root-relative, as deliver does
today; (b) they resolve against the subdirectory that holds `.claude/`, and
deliver misses every nested rule whose glob is not `**`-led. No doc cite or
probe settles it (UNVERIFIED).

Recommendation: probe it (headless Claude Code, trusted throwaway project, a
nested rule over `src/**` and a canary, read `apps/web/src/x.rs` and
`src/x.rs`), land the answer with its version as a `specs:` edit to the rule
bullet, and let derive file the deliver change if (b).
