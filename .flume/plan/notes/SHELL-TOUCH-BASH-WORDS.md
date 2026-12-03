# SHELL-TOUCH-BASH-WORDS shipped

- `shell_word` left `install.rs` for a new flat module `src/shell.rs`, beside
  its inverse `command_words` (hand-rolled; no sanctioned crate splits shell
  words). Words only: unquoted `$`/backtick/glob/brace/leading `~` words are
  dropped, heredoc bodies and comments skipped.
- `BASH_TOOL` / `BASH_COMMAND_KEY` now live in `builtin_kind`; install's
  `BASH_MATCHER` derives from `BASH_TOOL` instead of spelling "Bash" again.
- Observed: `cd src && cat lib.rs` touches the `src/**` rule through the word
  `src` itself (a directory inside the base), never through `lib.rs`. That
  matches the Touched clause as written, but a `cd` into an area therefore
  delivers that area's rules; plan may want the spec to say so explicitly.
- Observed: the over-cap parts ruling (debt carried to the next Bash/Grep
  call) is not in `deliver.rs` yet; `attach` still stops at the cap and
  leaves the rule unheld. Presumably its own entry.
