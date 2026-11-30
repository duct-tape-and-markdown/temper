# Per-chunk relift hoisted; no count-pin on the lock walk

`undeclared_locus_members_from_doc` now takes the declared-path set
(`drift::emit_owned_paths_from_doc`) instead of the lock document. The
shell edge (`install::shell_edge_findings`) lifts it once before its
per-kind `chunk_by` loop, and `check` (`gate.rs`) lifts it at its one call.
Findings are unchanged; the existing locus-declared tests are green.

Not pinned: the cost-scale section holds hoisting with a count pin taken at
the owners, but the parsed lock has no owner that counts its row walks, so
this tick adds no count test (the entry named none). If a count pin on
"emit-owned rows walked once per run" is wanted, the lock needs an owner
that memoizes `emit_owned_targets_from_doc`. Other callers still walk the
rows on their own: install.rs:1678/1830, read.rs:3188, and
check.rs:353 (`declared_harness_map`). One run can reach several of them.
