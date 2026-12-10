# TEST-ERA-NARRATION-RESIDUE: nine of ten sites folded; gauntlet:155 is fixture bytes

Folded the era narration at every listed site except `tests/it/gauntlet.rs:155`.

That "comment" (`so this entry exercises`) is a `//` line inside the gauntlet's
TS corpus source. It is fixture bytes, not a Rust comment: rewording it moved
the gauntlet snapshot's `import_hash` (lock line 582), and the test failed.
The entry asked for a comment-only change with tests unchanged, so I reverted
that site rather than re-bless the snapshot.

To take it, file it as its own entry whose acceptance allows the `import_hash`
re-bless (`INSTA_UPDATE=always cargo test --test it gauntlet::`). The reading
is still wrong: "this entry" there means the hook fixture, not a flume entry,
and "this hook" fits. A sweep that greps tests/it for narration should leave
out lines inside fixture string literals (the rust rule's mechanical-edit
clause), or it will keep flagging corpus text.
