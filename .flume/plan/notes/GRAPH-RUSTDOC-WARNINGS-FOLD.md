# GRAPH-RUSTDOC-WARNINGS-FOLD shipped

`cargo doc --no-deps --document-private-items` went from 137 to 134 warnings. All
134 left are `private_intra_doc_links` (PROTOCOL keeps them advisory). No
redundant_explicit_links or invalid_html_tags warnings remain anywhere in the crate.
`embedded_source_host` was already imported in graph.rs, so the bare label resolves.
The `<id>` warning came from a code span split across a line break. It is now one
double-backtick span.
