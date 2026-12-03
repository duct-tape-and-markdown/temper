# A standards-only playbook now emits no skill; the dogfood's engineering skill reaps

Shipped: playbook() with every topic a standard returns no `skill`, its
members are the rule (plus guard hook), and the rule has no pointer.
`Playbook.skill` is optional.

Observed, for the harness side (human `chore(harness):`):
- `.temper/playbooks/engineering.ts` is standards-only, so the next
  `temper emit .temper` reaps `skill:engineering` (the dry-run gate shows it
  reaped with its 16 topic docs). Its facts and the `engineering` rule still say
  "the engineering skill holds its full section", and other surfaces (the
  sdk/rust rules, collaboration rule, skill listing) name an `engineering` skill.
  After the re-emit those are dangling prose; the dogfood owes a rewording
  pass pointing at the rule instead.
- The SessionStart `root.fresh` finding (`src/drift.rs` input of
  `skill:engineering/supporting-doc/shared-concept`) goes away with that reap.

Build's calls, stated in the commit body:
- `description` stays required on every playbook (type unchanged): making it
  optional would move the check for every skilled playbook from the type to
  runtime, a holder downgrade, for a field a standards-only playbook just
  doesn't ship.
- Besides `precondition`, a standards-only playbook also refuses `tasks` (their
  allow rules ride the skill) and `satisfies.skill` (nothing to fill it):
  both would otherwise vanish silently. If tasks should move to the rule
  instead, that's a spec ruling.
