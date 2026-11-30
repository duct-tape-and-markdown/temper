# SKILL-IS-PRODUCT-TEXT: derived permissions now project into the settings member

The reference skill declares `needs: [bash("temper explain *")]`, and emit now
projects the derived permission union into the committed `settings` member's
`permissions` field (`sdk/src/needs.ts` `withDerivedPermissions`, run in
`emit`): an authored `allow`/`ask` keeps its entries and order and gains each
derived entry it lacks; other keys stay authored. Ruled from
`specs/model/representation.md` "Reach" (settings.json projects "derived
aggregates like the permission list"); merge, not refuse, because the dogfood
authors `permissions` and a refusal would fail its emit. Playbook `tasks` and
`fence` needs reach settings the same way now.

Gap left open: a harness declaring no `settings` member gets no projection
(nothing to project into). Whether emit should synthesize the manifest then
is a model question.

Also retired with the renderer: `sdk/src/lockfile.ts` and the orphaned
`shippedDefaultContract` / `isShippedClause` helpers. SARIF property key is
now `temperSkill` (was `harnessMap`); github pointer title `temper.skill`.
examples/base-harness re-emitted. The dogfood's `.claude/skills/harness-map`
and settings.json await the human chore(harness) re-emit (dry-run shows the
skill, rule and settings changing); a user skill named `temper` now collides
with the reference at install.
