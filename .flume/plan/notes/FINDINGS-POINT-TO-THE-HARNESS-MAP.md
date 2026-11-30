# Findings point to the harness map

Shipped once per report, not per finding: `Announcement::harness_map` (resolved by
`check::declared_harness_map` off the lock's emit-owned `skill` row named
`harness-map`) and `Announcement::map_pointer`, rendered by every reporter only when
a non-note diagnostic exists. Terminal: trailing line. Session-start: leads the finding
list, so the 10k cap never cuts it. GitHub: one `::notice title=temper.harness-map`.
SARIF: run `properties.harnessMap {path, text}`. A load fault points too (the lock is
re-read in `gate::verdict_in`'s error arm).

Carrier: the pointer rides `Announcement` because it is the one run-level value every
reporter already takes; it is excluded from `is_empty`/`entries`, but the struct's
name now covers more than "what judged the run". If a third run-level fact arrives,
rename it (e.g. `RunFacts`) rather than add another field.

Mode gap (0103): only a represented harness points. An installed plugin also carries
`harness-map` (the bundle), but a bare `check` has no way to know the reader holds it,
so it points nowhere. Whether the plugin's own SessionStart hook should point to its
bundled map is a separate entry if the spec wants it.
