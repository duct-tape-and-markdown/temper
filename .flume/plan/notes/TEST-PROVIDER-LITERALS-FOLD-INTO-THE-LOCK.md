# Tests-side provider literals folded into the lock

All named sites now read the shipped rows:

- `common::builtin_kind_row(name)` clones a kind row off
  `builtin_lock::declarations()`; `skill_kind_facts`, `rule_kind_facts` and
  `hook_kind_facts` build on it. The old helpers had drifted: skill/rule were
  spelled at `.claude/skills` + `*/SKILL.md` and `.claude/rules` + `*.md`, not
  the shipped `.` + `**/.claude/...` loci, and carried no templates.
- Fallout fixed in tests the entry did not name: lock_declaration_rows (golden
  asserts compare to the shipped row; the templates respell now targets the
  `spec` column only, since skill now has one too), read_verbs (expected
  locus read from the row; supporting-doc row from the lock), kind_extension
  (its rule is now an explicit relocation under `.claude/rules`).
- projection_path_seam: built-in members' loci come from the lock, matched
  against every glob the row carries; custom kinds keep their table.
- check_cost: hook/installed-plugin lifted with `CustomKind::from_kind_fact_row`.
- playbook.ts `placementOf` places through `placementInUnit` (now exported
  from emit.ts) over the rule/skill kinds' first template.

Kept literal, deliberately: `bare_rule_kind_facts` (pins a field-less
projection, documented as not the real kind); sdk/test/playbook.test.ts's
expected locations (an independent pin; reading the kind would make it
tautological). output_style_kind's cased probe is now derived from the
provided list.
