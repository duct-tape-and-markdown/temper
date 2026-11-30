# Routing rule names the gate hooks' temper command

Shipped. Mechanism: `withReference` stamps the routing rule and every `settings`
member with a reserved field `temper:command-tool` (the gate hooks' tool address,
`null` for none) and spells `{{temper:command}}` in the rule body and the derived
`Bash(... explain *)` need; `drift.rs` `command_rendered` consumes the key and
renders the slot through `RunnerTools::program`, the one spelling gate hooks use.

Observed:
- Human half owed: the dogfood's committed `.claude/rules/temper.md`, the temper
  `SKILL.md` and `.claude/settings.json` move on re-emit (dry-run shows all three).
  `examples/base-harness` was re-emitted in this commit.
- The disagreeing-tools refusal is SDK-side (by tool member identity) and fires
  only when the harness declares `reference()`: a harness with mixed gate tools and
  no routing rule names no command, so nothing disagrees. If the spec means a
  harness-wide refusal, that is a ruling to land.
- `install.rs` `a_gate_hook_reaching_a_declared_tool_is_reported_installed` swapped
  only the guard's tool; it now swaps all three default gate hooks to agree.
- The tests[] titles are verbatim in `sdk/test/reference.test.ts` (seam facts);
  the rendered bytes are pinned by snake_case twins in `tests/it/emit.rs` and dogfood.
- SDK `emit().permissions.allow` now reports the unrendered slot entry; it is a
  seam value, not a projection.
