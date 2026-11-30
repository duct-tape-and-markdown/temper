# The temper skill and its allow rule name a `temper` that isn't on PATH

Re-emitted on the dogfood after SKILL-IS-PRODUCT-TEXT (5d809d09). The static skill tells the agent to run `temper explain …`, and the emitted settings allow `Bash(temper explain *)`. `command -v temper` finds nothing in this repo: the engine is `./.temper/node_modules/.bin/temper`, the path every gate hook already runs (the `tool` member, `authoring.md`: "a temper package bin unless declared"). An adopter with temper as a dependency is in the same place. So the skill's first instruction fails with "command not found", and the allow rule never matches the invocation that works.

`distribution.md`, "What ships", 3: "A harness that declares it also allows `temper explain` as a read-only command, so a query never prompts." That holds only if the allowed command is the one the agent can run.

Acceptance:
- **new:** the allow rule names the harness's own temper command as its tool member resolves it, the same command the gate hooks render. In this repo that is `Bash(./.temper/node_modules/.bin/temper explain *)`;
- **new:** the skill names that same command where it says how to run `explain`. One rendered fact; the rest of the skill stays product text;
- **kept:** a harness whose tool member declares a bare `temper` (a global install) still renders `temper explain`.

Side finding, still open: a reap that empties a member directory leaves it behind. `.claude/skills/harness-map/` stayed as an empty directory after its files were reaped. The same happened to `.claude/skills/temper/` on 11-30.
