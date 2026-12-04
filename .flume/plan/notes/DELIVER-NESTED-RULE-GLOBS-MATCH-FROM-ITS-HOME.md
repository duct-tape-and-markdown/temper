# DELIVER-NESTED-RULE-GLOBS-MATCH-FROM-ITS-HOME

Shipped. `glob::globs_reach_from(home, globs, path, is_dir)` is the one
home-relative matcher (file glob match, or a directory inside a literal base,
both spelled from `home`). Deliver's `touches` now just calls it, and
`PathRule.home` reads `kind::member_home`. `extract::leading_globstar_span`
and its unit test are gone.

The root-path case ("a nested rule's glob does not attach on the root path its
spelling names") stays in tests/it/deliver.rs as an ordinary regression test,
not a tests[] line. It is green on the base because 53ccb836's home fence
already excluded it.

Debt: the check and explain reach judges don't call `globs_reach_from` yet.
Any judge that matches a rule's `paths` root-relative is the next to fold onto
it, starting with `graph`'s paths-match liveness test.
