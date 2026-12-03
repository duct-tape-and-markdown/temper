# Delivery ships as a default pattern

- The delivery row carries its own seam key, `temper:deliver-tool`
  (SDK `DELIVER_TOOL_KEY`, engine `drift.rs`). It is not a matcher special case.
  `GateVerb::Deliver` renders `deliver .` through `render_gate_command`, so it
  gets the same anchor and the same fail-loud probe. It has no `onFailure`.
  `gate_rendered_fields` picks the verb by the row's key. The guard's
  `PostToolUse:Bash` row still renders through `GATE_HOOKS` by event.
- `gateHook` and the new `deliveryHook` share one fact map in `builtins.ts`.
  `gateHookTool` answers only for gate hooks. Counting the delivery there broke
  `reference`'s one-command check whenever a consumer swapped the gates' tool
  by hand (tests/it/install.rs `a_gate_hook_reaching_a_declared_tool...`).
- `defaultPatterns` gives the delivery the gates' tool. There is no separate
  tool knob, only `delivery: false`.
- `examples/base-harness` was re-emitted: settings and lock gain the three
  rows.
- The install snapshots the entry predicted did not move. Scaffolding writes
  only `harness.ts`, and the default patterns compose at emit.
- Owed after ship: re-emit the dogfood. `.temper/` does not use
  `defaultPatterns`, so it gains no delivery until its own `harness.ts`
  composes `deliveryHooks()`. That is a human `chore(harness):` call.
- Debt: `temper deliver` handles only `Grep` touches today
  (`src/deliver.rs`). On `Bash` the registration fires and attaches nothing
  until the Bash touch lands.
