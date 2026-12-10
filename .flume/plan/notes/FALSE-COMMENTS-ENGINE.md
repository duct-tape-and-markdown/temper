# FALSE-COMMENTS-ENGINE

Shipped comment-only. Observed: cargo doc --document-private-items warns on engine.rs header links to private items (`member_findings`, and links in load_fault/read_engine docs elsewhere); the gate passes with warnings, so these are unchecked. The new header pointer to judgeless is a code span, not a link, to avoid adding one.
