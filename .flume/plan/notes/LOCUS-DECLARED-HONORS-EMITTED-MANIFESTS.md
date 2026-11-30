# locus-declared now joins against the emit-owned constituency

Shipped. `undeclared_locus_members_from_doc` (src/drift.rs) builds its declared set
from `emit_owned_targets_from_doc` rather than provenance rows, so a manifest the
lock reaches only through registration rows reads declared.

Two existing tests pinned the overturned behavior and were flipped and renamed:
`mcp_server_kind::a_program_declaring_only_servers_still_reads_its_emitted_manifest_declared`
and `settings_kind::the_same_bytes_under_the_pre_0050_posture_carry_no_rollup_row_yet_read_declared`
(its freshness-gap half is unchanged: an ownerless manifest's residue edit still
draws no `root.fresh`).

Cost: `install.rs`'s shell-edge pass calls the function once per kind chunk, and
each call now re-lifts the declaration family to resolve manifest paths. Small at
today's kind counts; hoisting the declared set to one computation per run would
satisfy the cost-hoisting invariant if it shows up.
