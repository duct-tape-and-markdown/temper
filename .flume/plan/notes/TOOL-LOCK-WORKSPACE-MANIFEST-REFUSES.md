# Tool lock walk refuses a broken ancestor workspace declaration

Shipped as named. Observations for plan:

- `ToolLockError::Read`/`Malformed` now cover manifests and workspace
  declarations as well as lockfiles. `declared_manager` already used them for
  `package.json`. I reworded the messages from "the lockfile `X`" to "`X`", but
  the diagnostic codes still say `temper::tool::lockfile_read` and
  `lockfile_malformed`. Renaming a public code is a break, so I left it for a
  release cut to decide.
- Still lenient in `workspace_globs`: a `package.json` whose `workspaces` is not
  an array, or whose entries are not strings, still counts as no npm workspace.
  Yarn's object form (`{ packages: [...] }`) is the reason it was not refused
  here. Neither npm nor yarn reads that form as a list of strings, so whether
  to refuse it is open.
- Wider effect: the walk now refuses a malformed `package.json` or
  `pnpm-workspace.yaml` in any directory it consults up to the nearest
  workspace root, including directories outside the repository (e.g. `$HOME`).
  That is the entry's intent, but an adopter whose home directory holds a
  broken `package.json` will now see a refusal.
- A `pnpm-workspace.yaml` that is empty or holds only comments still reads as
  the root alone, matching an omitted `packages`. This works around
  `gray_matter` returning `Null` for both a parse failure and an empty document.
