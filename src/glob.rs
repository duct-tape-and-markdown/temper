//! Glob compilation cache — the one glob-matching surface the crate shares,
//! serving membership tests, discovery walks, coverage notes, and liveness checks.
//! Foundation vocabulary with no harness dependencies.

use std::path::Path;
use std::rc::Rc;

/// Compile `glob` into a `globset` matcher — the one glob-matching surface every
/// caller shares, in this module or across the crate (a kind's own
/// [`CustomKind::owns_source`](crate::kind::CustomKind::owns_source) membership test, `import`'s per-segment discovery
/// walk, `coverage_note`'s whole-locus `governs` match, `graph`'s `paths-match` liveness
/// test). `literal_separator` is on: `*`/`?` stay within one `/`-separated segment,
/// `**` crosses segments (a leading `**/` matching zero or more, per `globset`'s
/// documented three-position grammar) — the one semantics every call site needs,
/// whether the candidate it tests is a bare filename (no `/` to cross) or a full
/// repo-relative path. `None` for a glob `globset` cannot compile (a malformed
/// character class). A file locus never reaches here uncompiled: load admits only a
/// [placement template](is_placement_template), which carries no class to malform, so
/// `None` is a fact about author-supplied patterns alone (a rule's `paths`), and the
/// caller decides what it means for its own match (`graph`'s liveness test treats it
/// as matching, never a false negative on a pattern it failed to understand).
#[must_use]
pub(crate) fn compile_glob(glob: &str) -> Option<Rc<globset::GlobMatcher>> {
    GLOB_CACHE.with(|cache| {
        if let Some(hit) = cache.borrow().get(glob) {
            return hit.clone();
        }
        // A globset build is Aho-Corasick/regex construction, not a byte compare: the
        // discovery walk tests one leaf glob against every candidate name at a level, so a
        // per-candidate rebuild of the same handful of loci globs is the whole-input cost
        // this memo hoists. Compilation is a pure function of the string, so a
        // process-lifetime cache keyed on it is always the same matcher a rebuild would
        // yield — the miss counter below advances once per distinct glob, the count a
        // hoist-by-count pin asserts against.
        //
        // The memo hands back a shared handle, never a clone of the matcher: a cloned
        // `GlobMatcher` carries a cloned `Regex`, which starts with an empty match cache
        // and rebuilds it on its first match — per-candidate work the memo exists to hoist.
        GLOB_COMPILES.with(|c| c.set(c.get() + 1));
        let compiled = globset::GlobBuilder::new(glob)
            .literal_separator(true)
            .build()
            .ok()
            .map(|compiled| Rc::new(compiled.compile_matcher()));
        cache
            .borrow_mut()
            .insert(glob.to_string(), compiled.clone());
        compiled
    })
}

/// Whether `glob` is a **placement template** — the only glob a file locus may govern:
/// `/`-separated literal segments carrying at most one `*` between them, optionally
/// under one leading `**/` for any depth, and with at most one interior `**` segment
/// directly after starless literal segments (`**/.claude/rules/**/*.md`, a folder searched
/// recursively). Placement splices a member's name into the one `*` and drops each `**` to
/// zero segments, so any other pattern syntax — a `?`, a character class, braces, an
/// extglob, an escape, a second star, a second interior or a trailing `**` — names a set
/// of paths no single placement can be written back to, and is refused.
#[must_use]
pub(crate) fn is_placement_template(glob: &str) -> bool {
    let body = glob.strip_prefix("**/").unwrap_or(glob);
    let segments: Vec<&str> = body.split('/').collect();
    let mut stars = 0;
    let mut interior = false;
    for (at, segment) in segments.iter().enumerate() {
        if *segment == "**" {
            let after_literals = at > 0 && segments[..at].iter().all(|lead| !lead.contains('*'));
            if interior || !after_literals || at + 1 == segments.len() {
                return false;
            }
            interior = true;
            continue;
        }
        if segment.is_empty() || segment.contains(['?', '[', ']', '{', '}', '\\']) {
            return false;
        }
        // An extglob opens with one of its operators directly before a `(`.
        if ["!(", "@(", "+(", "*(", "?("]
            .iter()
            .any(|opener| segment.contains(opener))
        {
            return false;
        }
        stars += segment.matches('*').count();
    }
    stars <= 1
}

/// The literal base of `glob`: its leading `/`-separated segments that carry no pattern
/// syntax (`src/**/*.rs` → `src`). A wildcard-free glob is its own base
/// (`docs/README.md` → `docs/README.md`), so the directory holding the one path it names
/// lies outside it. Empty when the glob opens with a pattern (`**/*.rs`). A leading `./`
/// is not part of the base.
#[must_use]
pub(crate) fn literal_base(glob: &str) -> String {
    let body = glob.trim_start_matches("./");
    body.split('/')
        .take_while(|segment| {
            !segment.is_empty() && !segment.contains(['*', '?', '[', ']', '{', '}', '\\', '!'])
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// Whether a member's path `globs`, spelled from its `home` directory, reach the
/// repo-relative `path`: a file one glob matches, or a directory inside one glob's
/// [literal base](literal_base). The globs match `path`'s spelling from `home`, so a path
/// outside `home`, and `home` itself, reach nothing.
#[must_use]
pub(crate) fn globs_reach_from(home: &Path, globs: &[String], path: &Path, is_dir: bool) -> bool {
    let Ok(relative) = path.strip_prefix(home) else {
        return false;
    };
    if relative.as_os_str().is_empty() {
        return false;
    }
    if is_dir {
        return globs.iter().any(|glob| {
            let base = literal_base(glob);
            !base.is_empty() && relative.starts_with(&base)
        });
    }
    let relative = relative.to_string_lossy().replace('\\', "/");
    globs
        .iter()
        .any(|glob| compile_glob(glob).is_some_and(|matcher| matcher.is_match(&relative)))
}

thread_local! {
    /// Per-thread memo of compiled glob matchers, keyed by the glob string. A matcher is a
    /// pure function of its glob, so a cache entry never goes stale within a process; the
    /// walk's per-candidate leaf-glob tests hit it rather than rebuilding.
    static GLOB_CACHE: std::cell::RefCell<std::collections::HashMap<String, Option<Rc<globset::GlobMatcher>>>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
    /// Per-thread count of actual glob *builds* — cache misses, one per distinct glob a
    /// thread ever compiles. The discovery walk tests one leaf glob per candidate name, so
    /// without the memo this would scale with the consumer's file count; with it, the
    /// count-pin ([`glob_compile_count`]) reads it as the number of distinct loci globs, a
    /// small constant independent of tree size — decidable and machine-independent, never a
    /// wall-clock threshold.
    static GLOB_COMPILES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// This thread's cumulative count of distinct glob compilations (cache misses). Read
/// before and after a discovery pass and compare the delta to the loci globs the pass
/// ranges over, pinning that glob compilation is hoisted per distinct glob rather than
/// recomputed per candidate file.
#[must_use]
pub fn glob_compile_count() -> usize {
    GLOB_COMPILES.with(std::cell::Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_glob_s_literal_base_is_its_leading_pattern_free_segments() {
        assert_eq!(literal_base("src/**/*.rs"), "src");
        assert_eq!(literal_base("./src/cli/*.rs"), "src/cli");
        assert_eq!(literal_base("docs/README.md"), "docs/README.md");
        assert_eq!(literal_base("src/{a,b}/*.rs"), "src");
        assert_eq!(literal_base("**/*.rs"), "");
        assert_eq!(literal_base("*.md"), "");
    }

    /// Whether `glob` matches `candidate` through the shared `crate::glob::compile_glob` surface —
    /// `None` (an uncompilable glob) reported as no match, the polarity every
    /// caller (`owns_source`, `import`, `coverage_note`) wants.
    fn matches(glob: &str, candidate: &str) -> bool {
        compile_glob(glob).is_some_and(|matcher| matcher.is_match(candidate))
    }

    #[test]
    fn compile_glob_matches_common_path_globs_within_and_across_segments() {
        // `**/` matches any number of leading segments including none, a flat `*`
        // stays within one segment — the semantics every caller through
        // `compile_glob` leans on, whether matching a bare filename or a full
        // repo-relative path.
        assert!(matches("**/*.rs", "foo.rs"));
        assert!(matches("**/*.rs", "src/a/foo.rs"));
        assert!(!matches("**/*.rs", "foo.md"));

        assert!(matches("src/**", "src/graph.rs"));
        assert!(matches("src/**", "src/a/b.rs"));
        assert!(!matches("src/**", "tests/graph.rs"));

        // A single `*` does not cross a `/`.
        assert!(matches("*.md", "README.md"));
        assert!(!matches("*.md", "docs/README.md"));

        // A `?` matches exactly one character, never a `/`.
        assert!(matches("SKILL.md", "SKILL.md"));
        assert!(matches("SKILL.m?", "SKILL.md"));
        assert!(!matches("SKILL.m?", "SKILL.mkd"));
        assert!(!matches("*/SKILL.md", "SKILL.md"));
        assert!(matches("[0-9][0-9]-*.md", "07-kinds.md"));
        assert!(!matches("[0-9][0-9]-*.md", "ab-kinds.md"));
    }

    #[test]
    fn a_placement_template_is_literal_segments_with_one_star_and_at_most_one_interior_globstar() {
        for template in [
            "*.md",
            "*/SKILL.md",
            "**/CLAUDE.md",
            "**/*.md",
            "settings.json",
            "docs/**/*.md",
            "**/.claude/rules/**/*.md",
        ] {
            assert!(is_placement_template(template), "{template}");
        }
        for pattern in [
            "domains/[a-z0-9-]*.md",
            "!(README).md",
            "*/*.md",
            "*.{md,txt}",
            "SKILL.m?",
            "**",
            "a//b.md",
            "**/**/*.md",
            "a/**/b/**/*.md",
            "*/**/x.md",
            "a/**",
            "**/a/**/*/*.md",
            "\\*.md",
        ] {
            assert!(!is_placement_template(pattern), "{pattern}");
        }
    }

    #[test]
    fn compile_glob_is_none_for_an_uncompilable_pattern() {
        // An unterminated character class is a `globset` compile error — `None`,
        // never a panic.
        assert!(compile_glob("[abc").is_none());
    }
}
