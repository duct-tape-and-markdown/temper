# What command does the reference's `explain` allow name, and where does it land?

Drivers: inbox 2026-11-30-skill-names-a-temper-that-isnt-on-path; note SKILL-IS-PRODUCT-TEXT (gap left open).

Verified at f4bae53e: `sdk/src/reference.ts` declares `needs: [bash("temper explain *")]` and the skill text says `temper explain`. The dogfood's `.claude/settings.json` allows `Bash(temper explain *)`, and its gate hooks run `./.temper/node_modules/.bin/temper`, the default tool member (`specs/model/adoption.md`, "Install": "a temper package bin unless declared"). No `temper` is on PATH here, so the skill's first command fails and the allow never matches the command that runs. A harness that declares no `settings` member gets no allow at all, since `withDerivedPermissions` has nothing to project into.

`specs/distribution.md`, "What ships", 3, says the skill "is product text, the same in every harness (0125), and the bundle carries the same text", and that a harness declaring it "allows `temper explain` as a read-only command, so a query never prompts". The record asks the skill to render the command. That collides with "the same in every harness". The spec names no rule for which command the allow names when several tool members are declared, or for a harness with no settings member.

Two answers fit:

- **(a) The skill renders the command.** The skill and the allow both name the harness's resolved tool command, and the skill stops being byte-identical across harnesses or the bundle.
- **(b) The skill stays product text, and the routing rule carries the command.** The reference's rule, already derived per harness at emit (its paths), states "temper here is `<cmd>`", and the allow names that same `<cmd> explain *`. With several tool members it takes the gate hooks' shared tool and refuses at emit when they disagree. With no settings member, emit synthesizes one carrying only the derived permissions.

Recommendation: (b). It keeps 0125 and the bundle's sameness, and it puts the one per-harness fact on the member that is already per-harness. The strongest objection: a session that loads the skill by description, without touching a harness path, never sees the rule, so it runs bare `temper` and fails. That failure is loud, and the allowed local command is one step away.

The ruling lands in `distribution.md`, "What ships", 3, and in `specs/model/representation.md`, "Reach" if a settings member is synthesized. The entry edits `sdk/src/reference.ts` and `sdk/src/needs.ts`.
