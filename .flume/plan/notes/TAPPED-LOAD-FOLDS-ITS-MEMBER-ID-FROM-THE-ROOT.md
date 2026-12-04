# Tapped load joins through discovery's ids, not a second fold

The fix landed in `src/read.rs` (explain's path_to_id), not in
`telemetry.rs`'s fallback as files[] predicted. The map is now every
discovered unit's source path (relative to the harness root) mapped to the
id its kind's grammar already folded, with the lock's emit-owned rows
overriding. Re-folding in telemetry would have been a second home for the
id grammar: it needs the kind, its fold base and its template, and
discovery already applied all three.

Residue left standing: `normalize_instructions_loaded_identity`'s
lock-miss fallback still folds against the file's own parent. It now fires
only for a path no discovered member and no lock row names. A stem fold
there can still credit an unrelated member sharing the stem, for example a
load of a gitignored nested rule that discovery skipped. Retiring the
fallback (an unmapped load joins no member) would be cleaner, but the test
`an_unmapped_instructions_loaded_record_joins_to_its_flat_member_by_bare_stem`
pins it, and the spec ("joins raw events to members through the lock's own
declarations") does not rank the two. Plan should decide.

Check whether any other path_to_id consumer outside explain builds the map
lock-only. A grep at this tick found only read.rs:3710.
