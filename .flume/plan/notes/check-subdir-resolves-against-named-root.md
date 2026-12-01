# check-subdir: walked paths split from the guard's file_path

The entry predicted the fix inside `path::relativize_against_root`. Resolving a
relative input against the cwd there broke the guard: `install::run_guard` takes a
relative payload `file_path` as root-relative (pinned by
`install::the_guard_names_an_undeclared_nested_layout_child_at_the_pre_edge`, run
in-process from a cwd that is not the harness). So the two inputs now have two
functions: `relativize_against_root` keeps the guard's contract unchanged, and the
new `path::relativize_walked` resolves a discovery-walk path against the cwd before
stripping the root. The three gate.rs sites (absence gates, read-beneath homes,
`committed_member_sites`) use it.

Whether a relative `file_path` in a real Claude Code hook payload is root-relative
or cwd-relative is an external fact this tick did not verify. The guard keeps its
existing assumption.

Both tests[] lines fail on 95a9d369 and pass here. Reproduced over a copy of this
repo's own harness: from the parent, `check p` and `check p/.temper` went from 17
`locus-declared` findings to 0, matching `check .` run inside the root.
