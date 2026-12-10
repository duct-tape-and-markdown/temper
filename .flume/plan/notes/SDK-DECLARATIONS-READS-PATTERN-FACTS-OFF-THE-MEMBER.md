# Pattern facts ride the member: GuardedArea joins the root exports

- `Member` gained `area?: GuardedArea` (`{ paths, precondition: Member }`) and
  `productText?: true`. `root_exports.test.ts` refuses a type `Member` names that
  the root never exports, so `GuardedArea` is now a root type export: a public
  surface this entry added, named here so the sweep doesn't read it as scaffolding.
- The kernel's synthesized guidance rules now set `productText` too, so the
  admission exemption reads one fact. `SYNTHESIZED_RULES` stays, but only for
  `withGuidanceRules`' idempotence check.
- playbook.ts: the user-only-plus-precondition refusal moved above the rule's
  construction so the guarded rule is built once with its area. Nothing that
  throws sat between the old and new positions, so the refusal order holds.
- Still open, outside this entry: `emit.ts` imports `withReference` (the open
  question kernel-runs-a-patterns-harness-wide-pass), and `reference.ts` keeps
  its `DECLARED_RULES` WeakSet for the same pass.
