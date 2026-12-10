# FALSE-COMMENT-KIND-REGISTRATION-COUNT

Shipped: Registration's doc in src/kind.rs drops the count ("A field-carrying
variant names the declared frontmatter field..."); comment-only.

Observed, not taken: registration_from_label's doc (~src/kind.rs:1867) still
says "the six field-carrying ones" — currently true, but the same prose count
the enum already knows, so it goes false on the next variant. Cut on contact
by whichever entry next touches that function.
