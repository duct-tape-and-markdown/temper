# DUPLICATE-TESTS-FOLD shipped

Four pairs folded, union of assertions kept in the survivor:

- marketplace_kind: the clean-catalog test at :300 removed; its addressing-clause
  rationale moved into the :113 test's comment (its checks were a subset).
- coverage: the prose-less requirement test removed; it built the same fixture
  (`common::requirement(.., None)`) as the unfilled test, whose comment now names
  that coverage keys off `required`, never `prose`.
- memory_gate: the zero-config unbacked test keeps the `::warning` check and
  absorbs :97; the member-backed test absorbs the zero-config backed twin.
- builtin_loci/locus_template: one `every_built_in_kind_glob_is_a_placement_template`
  in builtin_loci, carrying both the lock-row lift and the per-definition glob loop.

Remaining repeated fn titles in tests/it are the per-kind parametric twins the
entry excludes, plus a per-file `expected_manifest` helper.
