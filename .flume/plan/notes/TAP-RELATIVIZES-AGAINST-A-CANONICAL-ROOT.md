# Tap relativizes against a canonical root

Shipped. `tap::append` now resolves its run roots once (`run_roots`): the
workspace parent as given when absolute, then its canonical form (verbatim
prefix stripped via drift's `strip_verbatim_prefix`, now `pub(crate)`; an
empty parent from a bare `.temper` reads as `.`). `relativize` takes that
root list and strips the first that matches; still one relativizer.

Why two candidates, not canonical only: an absolute root spelled through a
symlink (macOS `/var` -> `/private/var` temp dirs, a symlinked checkout)
would otherwise stop stripping payload paths spelled the same way, which the
existing absolute-root tests (and possibly Claude Code payloads built from a
non-canonical `CLAUDE_PROJECT_DIR`) rely on. UNVERIFIED: whether Claude Code
canonicalizes `file_path` itself; a relative root under a symlinked cwd
whose payload is non-canonical would still record absolute.

Not touched: the 609 already-absolute records in the dogfood log stay as
written; a reader-side normalization is a separate question for plan.
