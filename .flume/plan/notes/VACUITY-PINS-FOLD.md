# Vacuity pins: census shape differs once a lock is written

Every named site (fourteen files) now pins their judged set before the clean verdict.
Most pins read the `coverage.checked` census. In an adopted harness (one
with a `.temper/lock.toml`), the census renders `kind (1: 0 declared, 1
undeclared)`, not `kind (1)`, so pins match the `kind (N` prefix, the same
way check_cost.rs already does. A future pin that spells the closing paren
passes in one-shot `--harness` runs and fails once a lock is written.

The default (miette) reporter wraps the census at 200 columns, so a pin
can't read it robustly. context_cost.rs and rule_contract.rs helpers
therefore take a `reporter` parameter: clean cases run under github and
read `run.findings()`, and firing siblings keep the graphical output their
"truncated" assertions need.

Pins that are not census pins:
- layer_join same-rule: the layer now also carries the host's skill
  `packing`, so the same-name judge fires on it and the rule stays silent
  in the same run.
- root_contract shipped-admitted: asserts `root.reachable` fires before
  the `.all` admissions.
- load_moment_guard: asserts exactly one on-demand finding before the
  `.all`.
- marketplace zero-count: spells `marketplace (0)` as vacuous by design.

The other sites noted in 83585180 (requirement_roster, coverage,
directive_classing, graph, ...) are still unchecked, as the entry scoped.
