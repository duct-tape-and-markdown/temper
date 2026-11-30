# An entry's acceptance is checked against fixtures, and the dogfood only by hand

On 2026-11-30 three entries shipped green while the dogfood's re-emitted harness fell short of their acceptance: HARNESS-MAP-RENDERS-THE-CONTRACT-IN-FORCE, HARNESS-MAP-RENDERS-IMPLICIT-DEFAULT-CONTRACTS, and the `reference()` return-type change that broke the dogfood's emit. Each was caught only when the operator re-emitted `.temper/` by hand. The afterMerge `emit .temper --dry-run` gate (0ae0e905) now catches a program that no longer compiles or emits. It can't catch output that emits fine but says the wrong thing.

The dogfood exists so the product is felt before an adopter feels it (CLAUDE.md, "The two harnesses"). Its output is the closest thing the repo has to an adopter's acceptance. Build never writes the harness, so the check has to run without touching `.claude/`.

Acceptance:
- **new:** a test emits this repo's `.temper/` program into a temporary directory with the checkout's engine and SDK, and asserts named facts of the output. The first facts are: the dogfood's `explain`-visible kinds include `rule` with its built-in clauses, and its `temper` skill is the static product skill (0125). An entry whose acceptance names the dogfood adds its line here.
- **kept:** the test never writes the working tree's `.claude/` or `.temper/lock.toml`.
