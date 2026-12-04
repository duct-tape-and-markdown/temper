# Reachable judges a nested rule's globs from its home

Shipped. graph::reachable and reachability_orphaned now take a
graph::Placements { gated, homes } in place of the bare AbsenceGated map;
homes is gate::read_beneath_homes, the same map explain's load strand and
provider face read. dead_registration takes the member's home and matches
through glob::globs_reach_from (the deliver/explain matcher), so the three
judges now share one home-relative match. registration_globs prefixes a
nested member's glob with its home so the scoped repo_file_set walk descends
the right literal base; root members (home empty) are unchanged, and no
walk-count pin moved.

Observed: homes are populated only for kinds registering on-read-beneath
(rules, memory). A nested skill's `paths` (paths-listing) still match from
the root. The spec's nested-skill paragraph says nothing on where a nested
skill's `paths` match from; if the runtime matches them from the skill's
subdirectory too, that is a spec probe and a follow-up entry, not this one.
