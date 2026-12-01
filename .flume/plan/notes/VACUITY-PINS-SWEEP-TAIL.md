# Vacuity pins: sweep tail landed; requirements census under subkinds

All named sites are pinned. Three pin shapes worth knowing:

- requirement_roster: the `count` judge never surfaces the satisfier
  count while it sits in band, so the in-test pin for a required=false
  clean verdict is the census (`requirement (N`, N>0) plus the absence
  of the `requirement `X` is unfilled` advisory. A mutation that drops
  the opt-in fails the pin. Helper: `assert_satisfiers_counted`.
- A requirement declared under a subkind (`decision`) is counted under
  that subkind in coverage.checked, and `requirement (0)` reads there.
  A census pin over SDK-declared requirements has to name the subkind.
- install CRLF sites: `assert_projection_row_locked` reads the lock's
  `skill` rollup row for `coordinate` with a non-empty `emit_hash`.
  config_stale reads a missing lock as empty, so this row is the
  populated set.

lock_declaration_rows relocation: the test now runs an exclusion-free
twin first and asserts `rule.forbidden-keys` names `vendor:cursor`.
