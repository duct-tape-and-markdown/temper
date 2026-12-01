# Test fixtures fold into common: shipped

Every named helper now has a single definition in `tests/it/common`, and every named
site calls it: `sha256_hex`, `POST_TOOL_USE_BASH_PAYLOAD`, `rollup_rows`,
`reported_severity` (+ `_of`), `check_with` (+ `_clauses`), `write_host_with_home`,
`discover` (which `manifest_members` now rides), `domain_host_and_memory_kinds`,
`without_module_rows` + `is_vendored_sdk`, and `linked_worktree`. No `sha2` use is left
outside common. tests/ diff: +389/-587.

Observed:
- The six CLEAN_SKILL consts now ride `clean_skill(name)`. No test depended on their
  bytes; the full suite stays green with the generated description and heading.
- cli's payload spelled `printf x >> ...` as its command and install/check_cost spelled
  `true`. The guard never reads the command, so the one payload now spells `true`.
- tap's population fixture made an empty root commit before `worktree add`. The common
  fixture adds the worktree on an unborn branch, as install's fixture already did, and the
  test still passes.
- Untouched, per the entry: the Payload+drift::emit spellings behind write_lock's
  hard-coded members, and the read::explain wrappers.
