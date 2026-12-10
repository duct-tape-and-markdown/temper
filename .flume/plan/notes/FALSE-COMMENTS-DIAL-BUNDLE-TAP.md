# FALSE-COMMENTS-DIAL-BUNDLE-TAP shipped as comment and test-name edits

Took the rename path for the bundle test (now
`the_bundled_skill_reads_as_a_skill_with_a_capped_description_and_no_cursor_keys`).
It still runs no skill contract. If plan wants the shipped skill gated by the
built-in skill contract, that is a separate entry with its own pin.

The tap test is still named
`documented_event_names_are_the_canonical_tap_event_variants`, but its names
come from `builtin_kind::TAP_HOOK_BINDINGS`. They line up with TapEvent only
through the bindings table. I left the name alone because the entry scoped the
comment, not the name.
