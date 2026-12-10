# Kind reads home folds and derived registration from the face

Shipped as written. builtin_kind gains HOME_FOLDS (HomeFold { folder, subtrees: [FoldedSubtree { dir, min_depth }] }) and DERIVED_REGISTRATIONS ((kind, Registration) pairs); kind.rs member_home and the custom-kind registration branch walk them. src/kind.rs now names no CLAUDE_ROOT, RULES_DIR, SKILLS_DIR or SUPPORTING_DOC, doc links included.

Observed: the derived-registration lookup still gates on an empty locus_glob and empty declared registration, as before; the table carries the channel, the kernel the condition. RULES_DIR and SKILLS_DIR now have their kernel consumer only through HOME_FOLDS; coverage_note.rs and install.rs still read CLAUDE_ROOT directly, which is face-adjacent use, not in this entry's scope.
