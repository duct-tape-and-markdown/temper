# PLAYBOOK-PRECONDITION-DECLARES

Shipped: `attachments.precondition: { tool? }` on `playbook`, recorded on the
area row as `precondition = "skill:<id>"` (nested ids keep their prefix).

Seam shape the next two entries build on:
- `AreaRow.mode` is now optional. A precondition-only playbook records no
  mode, since it declares no point/refuse; a row naming neither is refused
  at read. `area_decision` (src/install.rs) skips modeless areas, so a
  precondition-only area draws no guard verdict yet.
  GUARD-ENFORCES-PLAYBOOK-PRECONDITION owns the refusal and must walk areas
  for `precondition` independently of `mode`.
- A guard and a precondition on one playbook place one gate hook and one
  area row; differing tools on the two refuse at construction.

Construction refusals added: no trigger (as guard), and `invocation: "user"`
(0124's disable-model-invocation case, known to the constructor).
CHECK-REFUSES-UNSATISFIABLE-PRECONDITION still owns the lock-side judgment,
which covers skills the constructor never sees.

Debt: `tests/it/common/mod.rs` `area_table` hand-copies the private
`AreaRow::to_table` in drift.rs, so each area column lands twice.
