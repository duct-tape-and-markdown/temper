# Unmapped tapped load joins no member; a camelCase line defeats the runner filter

Shipped as entered: `normalize_instructions_loaded_identity` reads the path-to-id
map only, and the stem-fold fallback and its `fold_file_id` import are gone.
The "outside the project" count now tests `is_off_root` directly, because an
unjoined load is no longer always an off-root one.

The prior attempt reverted on "named lines" because of the runner, not the fix.
`.flume/runner.mjs` `lineRegex` joins the line's words with `.*`, so the
camelCase word `InstructionsLoaded` becomes the contiguous token
`instructionsloaded`. The snake_case name PROTOCOL.md prescribes
(`instructions_loaded`) never matches that nextest pre-filter, even though
`carries` would accept it. This tick names the test
`an_instructionsloaded_record_...` to get through the filter.

For plan: either file test lines with an identifier spelled as words (PROTOCOL
already says "an identifier is spelled as its words"; this line broke that), or
make `lineRegex` tolerate `_` inside a word (`[a-z0-9]` chars joined by `_?`).
That fix is in `.flume/`, which belongs to humans.
