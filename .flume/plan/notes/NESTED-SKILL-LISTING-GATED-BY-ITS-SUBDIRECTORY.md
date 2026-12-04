# Nested skill listing gated by its subdirectory

Shipped as the entry describes. Homes are now computed for every kind that
registers `paths-listing`, not only `on-read-beneath` kinds
(`gate::kind_read_beneath_homes`). `kind::member_home` folds
`.claude/skills/<name>/` (and anything deeper) into the directory that holds
`.claude/`. A loose `.claude/skills/CLAUDE.md` stays homed at `.claude/skills`.

Residue observed, not taken:

- A `paths-listing` member placed outside any `.claude/` (a skill a custom
  locus relocates, say `skills/x/SKILL.md`) is now homed at its own parent
  directory by `member_home`'s generic fallback. Its listing then reads as
  "beneath `skills/x/`" and is never judged dead. No shipped or dogfood member
  sits there, and the spec doesn't say how a relocated skill's listing is
  gated. If one turns up, the fix is a home that counts only when a `.claude/`
  was actually folded, not a branch on the skill's name.
- `read_beneath_homes` / `kind_read_beneath_homes` keep their names, though
  they now also carry paths-listing homes. A rename such as `member_homes` is a
  cheap fold for a tick that touches gate.rs.
- `cargo doc --document-private-items` prints many existing
  private-intra-doc-link warnings. None come from this change, and the gate
  exits 0.
