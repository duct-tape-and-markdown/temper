# Guard tells a finding once: shipped, three observations

- The told set rides deliver's per-agent `Context` as a third field (`told`), written
  through `deliver::tell_once`; `PostCompact` drops the agent's whole context, so the
  clear needed no new code. Keys are `rule`, member address (empty for a locus
  stranger) and `Diagnostic::artifact`, never the message, since a drifted
  projection's message moves with its bytes.
- `shell_edge_findings` returns early when the root contract binds neither `fresh`
  nor `locus-declared`, before `tell_once` runs, so a told set survives a contract
  that drops both clauses and later restores them. Harmless today (at worst one
  finding stays quiet until it clears or the context compacts); a fold would route
  the early return through the same tell.
- Spawned guard runs in tests now set `TMPDIR`/`TMP`/`TEMP` to the run's sweepable
  parent; the few in-process `install::run_guard` / `shell_edge_findings` calls
  (check_cost, one install test) still write a `temper-deliver-*.json` store under the
  real temp root per harness, which nothing sweeps.
- The `tests[]` line "a finding that clears and returns..." would pass on the base if
  it only checked that the finding speaks again, so the test also asserts the silent
  call between telling and clearing; without that step "again" is vacuous.
