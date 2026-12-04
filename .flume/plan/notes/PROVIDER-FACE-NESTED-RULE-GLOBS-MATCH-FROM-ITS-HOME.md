# PROVIDER-FACE-NESTED-RULE-GLOBS-MATCH-FROM-ITS-HOME

Shipped. LoadCondition carries `home`, read from the `read_beneath_homes`
map member_load_conditions already took (rules register OnReadBeneath), and
provider_face admits a trigger through glob::globs_reach_from. glob.rs was
not edited: the matcher was already pub(crate).

Debt observed, not taken (src/telemetry.rs,
normalize_instructions_loaded_identity): on a harness whose lock has no
emit-owned row for a nested rule, the fallback fold of a tapped
`apps/web/.claude/rules/x.md` runs against the file's own parent and yields
`x`, not the member id `apps:web:x`. Such a load never joins its member, so
explain's field strand and the provider-face judge miss it. The new tests
emit the rule through the lock to get the row. A fold from the harness root
(the kind's own id grammar) would close it; that is a separate entry.
