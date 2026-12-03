# Parked: the dogfood program crashes once standards leave the topic list

The SDK half was built and green (`pnpm --dir sdk test` 482/0): standard
topics compose into the rule (facts, standards, pointer), their inputs ride
the rule, router/members/`formsOf` skip them, `admission()` moves
`invariant` from supportingDoc to rule. It cannot ship, for a reason the
tree holds and the entry's note ("dogfood re-emit is a harness commit")
did not foresee: the dogfood program itself stops running, so the
afterMerge gates `cargo run -- emit .temper --dry-run` and `cargo test`
(`dogfood::*`, 3 tests) fail, and `.temper/` is not build-writable.

Where: `.temper/playbooks/engineering.ts:501` exports
`playbook_engineering.topics.find(t => t.name === "one-job-one-home")!`;
`.temper/rules/collaboration.ts:74` and `.temper/skills/capture-friction.ts:26`
`mentionOf` it. With `one-job-one-home` a standard, `topics` no longer holds
it, the find is `undefined`, and `memberAddress` throws at compose. The
mention has to retarget (the invariant node in `rule:engineering`, or the
rule) in a human `chore(harness):` commit first, or land in the same commit
as this entry. The engineering playbook is also standards-only, so until
PLAYBOOK-STANDARDS-ONLY-EMITS-NO-SKILL ships it emits an empty-router skill;
the build omitted the pointer when no skill topic remains.

Also owed in the same landing (all build-writable, all done once before
discard): `examples/base-harness` re-emit (its lock drifts with the
reference text); `tests/it/vocabulary_consumers.rs` Cascade/flume fixtures
re-addressed to `rule:<area>/invariant/<key>`, with the facts' `Architecture`
section and the standard's `title: "Architecture"` keying one slug in one
rule (rename one); `typed_body.rs` invariant fixture moved into the rule;
and the `vocabulary.test.ts` serves cases need a procedure topic, since a
standards-only playbook has no pointer directive.

Unblock: a harness commit retargeting the two mentions, then re-queue.
