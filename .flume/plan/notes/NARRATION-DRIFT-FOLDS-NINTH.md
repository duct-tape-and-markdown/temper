# NARRATION-DRIFT-FOLDS-NINTH shipped wider than its files[]

The spec-pointer sweep covered every comment line in src/, sdk/src/ and tests/it/,
not only the listed files, and took bare spec filenames too (`pipeline.md`,
"Emit"; `contract.md` ("edge"); intent.md invariant N) — the same residue spelled
without the `specs/` prefix. That widened the fold into admissibility.rs,
engine.rs, layout.rs, lib.rs, emit.ts, prose.ts, declarations.ts, dial.ts and a
dozen tests/it kind files. Three ts-rs bindings (Leaf, PayloadMember,
TemplateRow) were reblessed for the doc edits.

What stays, deliberately:
- `specs/...` in string literals: SDK error messages cite spec sections to the
  author (product text, not comments), and fixture paths (`specs/guide.md`,
  `specs/intent.md`) are test data. If product error text should drop the
  spec pointers too, that is a separate entry; it changes snapshots and is
  author-facing.
- builtins.ts / assembly.ts / dial.ts `cite:` URLs into the spec are clause
  cites, not comments.

Ruled on the way:
- placement.rs BANNER: the Claude Code "strips block-level HTML comments" claim
  had no cite anywhere in the tree, so it was cut rather than cited.
- display.rs render_member also named `src/read.rs` as MemberAddress's home
  (it is extract.rs); that sentence was cut too.
- kind.rs Registration doc carried "(today's built-in kinds each declare at
  least one)" era narration; cut.

Comment lines net: -321 / +235.
