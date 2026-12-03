# A stale installed engine fails every hook with a bare error

Observed 2026-12-03 in temper's primary checkout, right after the 0.0.34
dogfood commit (ff354bf9) landed.

`.temper/node_modules/.bin/temper --version` read 0.0.28: the SDK install,
which `.temper` links through `file:../sdk`, predated the release. Every Bash
call then failed both PostToolUse hooks:
- `temper deliver .`: `error: unrecognized subcommand 'deliver'`;
- `temper guard .`: `temper::drift::lock_row … column serves is not the
  expected string`, blocking because onFailure is block.

Neither message names the fix (`npm -C sdk ci`, then `npm -C .temper ci`).
The spec ruling is in the commit beside this record (distribution.md,
fail-loud paragraph).
