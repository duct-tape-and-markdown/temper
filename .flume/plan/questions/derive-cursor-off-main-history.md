# The derive cursor sits off main's history; reset it to 25065224?

`.flume/plan/state/plan-derive.json` holds `derivedThrough: 31e3a480`, a commit
on a line main never merged (`git merge-base --is-ancestor 31e3a48 29d73772`
fails; merge-base is c23b26ec). The slice-state gate refuses any derive cursor
that is not a descendant of the one read, and no main commit descends from
31e3a480, so every derive tick reverts (2026-12-04 21:57, slice-state, tried
31e3a48 -> bf05098). Derive cannot repair its own cursor, and plan-inbox may not
write a sibling's state file.

Recommended: a human commit writes `derivedThrough` =
`25065224649050e1714d1d8678b89aa0445088ac` (PR #107 merge on main). Its `specs/` tree is
byte-identical to 31e3a480's (`git diff 31e3a48 25065224 -- specs` empty), so
nothing already derived is re-derived and nothing underived is skipped: the next
derive window is 38b1e3f1, d5dd907f, e4532e07, bf05098c — the four the reverted
tick judged.

Rejected: resetting to HEAD (29d73772) would skip those four spec commits.

Meanwhile (2026-12-04, derive tick at 73f1d995): the four commits' entries are
filed without touching the cursor (FILE-TOOL-CLAIMS-ITS-PATH,
HOLDER-CHECK-FILE-CLAIMS-ITS-PATH, EMIT-NAMES-A-DROPPED-FINGERPRINT; 38b1e3f1
needs none). Once the cursor is reset to 25065224, the next derive tick judges
that window already filed and advances to bf05098c.
