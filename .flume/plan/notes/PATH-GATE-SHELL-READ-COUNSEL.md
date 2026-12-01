# PATH-GATE-SHELL-READ-COUNSEL shipped; two stale copies sit outside the fence

- `docs/market-formats.md:144` still says a shell read opens no path gate
  (the entry named it). It needs a human or docs-fenced edit.
- The dogfood's `.temper/lock.toml` carries the old mention-reachable
  guidance and cite rows until someone re-emits `.temper` with this engine
  (`cargo run -- emit .temper`). The afterMerge dry-run only proves the
  program compiles, so nothing flags the stale rows.
- The example lock was re-emitted for real, with the SDK vendored the way
  `emit_program_runs_the_shipped_example_harness` describes. The emit also
  moved the `engine` stamp, because the stamp digests the built-in lock's
  bytes. Any change to `src/builtin_lock.toml` therefore owes that re-emit
  as well, which this entry's file list predicted only in part.
- I reworded the guidance's opening clause to "until a matching path is
  read", so it no longer states the file-tool-only claim. The rule and skill
  `globValid` field guidance keeps the file-tool wording, per 0061.
