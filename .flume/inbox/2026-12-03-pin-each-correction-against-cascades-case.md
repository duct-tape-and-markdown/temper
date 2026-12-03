# Pin each 0.0.32 correction against Cascade's case

The rulings 9090e995 (#95), f36b32d5 (#96), 6ec978b3 and b083099c (#93), and cd83ceec (#94) come from Cascade's 0.0.31 adoption. Cascade's harness is `.temper/standards/standard.ts` on Jwcjwc12/cascade origin/main b7b9303 (read-only: demonstrate in temper's tests, as vocabulary_consumers.rs does). Each derived entry's test reproduces Cascade's shape, not only a minimal one:

- **#96:** `tool({ name: "moon", file: "tools/node_modules/.bin/moon" })` refuses at compose, naming the package form. `tool({ name: "moon", package: "@moonrepo/cli", bin: "moon", project: "tools" })` composes.
- **#95:** a program workspace with no `.temper/.gitignore` and a telemetry verifier gains one at emit, naming `node_modules/` and the tap log. A second emit leaves it byte-identical. An author's own line survives.
- **#93:** a playbook whose only topic is a `standard()` gets a pointer that names a standard, not a procedure. An invariant's Tell and Held by are separate paragraphs.

Acceptance:
- **new:** (#94, keep different, cd83ceec) Cascade's area and owner as a consumer-declared embedded kind, admitted on the rule beside `admission()` and composed into a playbook's facts, render their line, and an `enumOf("area", ["harness","code","product"])` clause reports a scope whose area is outside the set.
