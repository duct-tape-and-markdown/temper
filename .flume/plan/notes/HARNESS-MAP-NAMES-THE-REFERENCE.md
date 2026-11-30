# harness-map names the reference

Shipped: REFERENCE_NAME is `harness-map`; the bundle writes the reference under
`skills/harness-map/` while the plugin stays `temper` (new `bundle::REFERENCE_SKILL_NAME`,
which `install.rs`'s collision guard now reads instead of a second "temper" literal).

Beyond entry.files, the rename also moved: `src/install.rs` (patterns reference
collision name), `tests/it/install.rs` and `tests/it/tool_kind.rs` (fixture paths),
`sdk/test/patterns.test.ts`, and `examples/base-harness` (re-emitted: projections moved
to `.claude/skills/harness-map/`, lock and README updated).

Human half still owed: the dogfood's `.temper` program and its `.claude/skills/temper`
projection need a `chore(harness)` re-emit; until then this repo's own reference sits
at the old path. The reference description still opens "Use when operating the temper
gate"; this entry renamed only the skill.
