# Deliver's held store is serialized per session

Shipped: `src/deliver.rs` takes an exclusive `std::fs::File::lock` on a sibling
`temper-deliver-<session>.lock` around each read-modify-write (InstructionsLoaded,
PostCompact, attach). A lock that cannot be taken is reported on stderr and the call
runs unserialized, the same store-failure class as an unstored set. The new test fails
3/3 on the base (16 concurrent loads) and passes on the fix.

Observed in passing: this session's PostToolUse delivery attached
`tests/fixtures/extract_equivalence/.claude/rules/rust.md` for a touch of
`tests/it/deliver.rs` - a fixture's nested rule reaching the outer tree. That is the
nested-rule reach the last drain already filed; one more live instance.

The lock files stay in the temp dir beside the held-set files; nothing removes either,
as before.
