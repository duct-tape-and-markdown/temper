# FALSE-COMMENTS-COMPOSE

Shipped comment-only. Observed in passing: `cargo doc --document-private-items`
warns on many `compose.rs` docs (module header, `joined_clauses`,
`assemble_lock_family`) that link private items (`resolve_kind_units`,
`manifest_units`, `read_dial`, `read_layers`, `qualify_layer_label`). These
warnings predate this entry. The gate passes because `--quiet` does not deny
warnings, but the links would break in a public-only doc build.
