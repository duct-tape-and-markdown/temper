# PLAYBOOK-CLAUSES-FENCE-TASKS-RETIRE shipped

PlaybookAttachments now carries only guard and precondition. Gone: clauses
(with the `playbook:<name>` area requirement and its satisfies rows on rule,
skill and topics), fence (fenceNeeds), tasks (taskNeeds), their axis lines,
and the all-standards `tasks` refusal. The "no area requirement" test was
rewritten to assert that no `playbook:` requirement or satisfies row is
minted even when the rule satisfies one. Precondition and guard tests are
untouched. The dogfood dry-run emit is unchanged: no .temper program set any
of the three.

For PLAYBOOK-AREA-GUARD-RETIRE: the PlaybookAttachments doc comment now
names guard and precondition. Once guard goes, it should name the
precondition alone, and the interface may collapse to it.
