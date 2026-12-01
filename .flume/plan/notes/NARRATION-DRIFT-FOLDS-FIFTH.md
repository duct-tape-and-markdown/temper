# NARRATION-DRIFT-FOLDS-FIFTH shipped

All ten named sites folded at their stated lines; no site had moved. The
`BUILTIN_LOCK_TOML` alias is gone: its two uses (the LazyLock parse and the
determinism unit test) read `FACTS` directly. The mcp_kind container-residue
comment and the lock_declaration_rows "never reads this family" clause were
cut rather than restated, since the assertions beneath them read directly.
No other doc names engine-matches as `ENGINE_STAMP` equality (rg across
src/ and tests/).
