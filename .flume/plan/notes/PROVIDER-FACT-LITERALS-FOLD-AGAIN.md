# PROVIDER-FACT-LITERALS-FOLD-AGAIN: shipped; one SDK trap, remaining literals

Every named site now reads its fact from the face: `builtin_kind` gains SKILL,
AGENT, SKILL_TOOL, DISABLE_MODEL_INVOCATION, AGENT_TOOLS,
AGENT_DISALLOWED_TOOLS, AGENT_SKILLS and FORK_AGENT_TYPE (moved from tap.rs),
and builtin_kind's own spellings of them use the constants. The
admissibility messages render the constants, so the bytes are unchanged.
needs.ts reads `settings.key`.

Trap: a `KindDefinition` is callable, so `settings.name` type-checks but
returns the JS function's name, not the kind's. The first draft used it,
and only `emit_program_runs_the_shipped_example_harness` caught it (the
settings member stopped receiving derived permissions). `.key` is the
convention (declarations.ts:1512). A sweep should know `.name` on a
definition compiles silently.

Not folded, because they're out of this entry's scope: `"skill"`/`"agent"`
kind-name literals stay spread across src/ outside builtin_kind (about 190
grep hits, tests included). admissibility's `"paths"` gate key
(graph::declared_globs) is another skill fact still spelled by hand. A
future sweep that notes the family again should aim at those, now that
the constants exist.
