# SHELL-TOUCH-DELIVERY-VERB: shipped Grep touch, held set, whole bodies

Shipped `temper deliver` (src/deliver.rs). Grep `path` touches; held set per
session+agent in `$TMPDIR/temper-deliver-<session>.json`; InstructionsLoaded
holds, PostCompact clears the firing agent's set. Rules are found generically:
every shipped kind with a `paths-match` registration (today only `rule`).

For the next ticks on this verb:

- Over-cap: today `attach` stops at the first rule that would push the value
  past `reporter::ADDITIONAL_CONTEXT_CAP` and leaves it unheld, so a later
  touch retries it. The spec now rules parts-at-top-level-headings plus owed
  debt (a65e29f4), which supersedes DELIVERY-OVER-CAP-READ-INSTRUCTION's
  tests ("a rule that would cross the cap attaches as a read instruction").
  That entry needs re-deriving against the parts ruling before it builds.
- Bash words: `attach` takes a slice of touched `(path, is_dir)` pairs, so
  SHELL-TOUCH-BASH-WORDS only has to produce them; `project_path` already
  resolves a word against `cwd` and refuses absent or out-of-project paths.
- Literal base: `glob::literal_base` drops the final segment. A glob with an
  empty base (`**/*.rs`) gets no directory touches, since the root lies in no
  area. That is my reading of "inside a glob's literal base"; Touched does not
  settle it explicitly.
- The dogfood's CLAUDE.md says "Eight verbs ship". There are nine now; that
  lives in `.temper/` and is a human `chore(harness):` edit.
- builtins.md's reversal needed no code change: no src text claimed
  "never delivers".
- Registration (DELIVERY-DEFAULT-PATTERN) is still to come. Until then the verb
  is unwired.
