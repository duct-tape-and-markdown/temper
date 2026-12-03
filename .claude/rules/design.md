---
# temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file.
paths: ["specs/**"]
---
# Design

How a design lands in `specs/`. Each discipline below is one the corpus has paid
for; the design skill holds the procedure that restores each.

# Design disciplines

## A new surface names its neighbors

Before a new surface, name the existing surfaces that might already do its job: verbs, kinds, patterns, hooks.

A second home for one job is the defect a design most often ships.

**Tell:** a design that adds a verb, kind, pattern, hook or skill and names nothing it extends or replaces

**Held by:** the read of the design

**Fix:** [check-the-neighbors](../skills/design/check-the-neighbors.md).

## A paused thread is parked

A design that opens a deeper layer parks the paused thread in the working-context ledger, naming what it still owes, before following the new one.

**Tell:** a ruling that lands a deeper layer while the thread above it owes points no ledger entry names

**Held by:** the read of the ledger at session open

**Fix:** [park-a-thread](../skills/design/park-a-thread.md).

## A ruling carries every point its conversation settled

A ruling carries every point its design conversation settled: list them and check each against the spec text before committing.

**Tell:** a point the conversation settled that the committed spec text omits

**Held by:** the read of the ruling against its conversation

**Fix:** [land-a-ruling](../skills/design/land-a-ruling.md).

## A ruling lands where it governs

A ruling lands in the section it governs, one ruling per `specs:` commit, with its why and any rejected alternative in the commit body, and deletes its question file in the same commit.

**Tell:** a `specs:` commit carrying two rulings, a ruling outside the section it changes, or a question file that outlives its ruling

**Held by:** the read of the `specs:` commit

**Fix:** [land-a-ruling](../skills/design/land-a-ruling.md).

## A runtime claim is cited

A claim about a tool's runtime behavior carries a doc cite or a probe with its version, never memory.

**Tell:** a claim about Claude Code, npm, git or an API with no URL, retrieval date or probe beside it

**Held by:** the read of the claim

For a procedure in this area, use the `design` skill: it routes to one topic per procedure.
