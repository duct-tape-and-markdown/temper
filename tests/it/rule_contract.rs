//! Pins the shipped rule built-in floor.
//!
//! The `rule` floor is a projection of the embedded built-in lock's clause rows
//! — never a hand-written mirror. This
//! test loads it through the same embedded path the shipped `check` uses
//! ([`temper::builtin::contract`]) and pins the exact decidable clause vector it
//! carries, mirroring `tests/it/contract_template.rs` for the skill built-in.
//!
//! The floor is named for its kind, `rule` — not a `<kind>.<source>` package — and
//! its clauses carry `source` citations and `guidance`, the full four channels a
//! clause row projects losslessly. The clause *vocabulary* is pinned; the
//! guidance/citation prose is product territory, so it is asserted to be present,
//! not pinned verbatim.

use std::collections::BTreeSet;

use temper::contract::{Clause, ExtentUnit, LoadMoment, Predicate, Severity};
use temper::drift::Declarations;
use temper::engine;

use crate::common;

/// The decidable `(severity, predicate)` vector the rule built-in must carry, in
/// declaration order — the Cursor-key `forbidden-keys` (required), the `paths`
/// `glob-valid` (required), the lean-rule line `extent` guarded on a launch load
/// (advisory), the on-demand size
/// advisory (a `when` over `paths` guarding a character `extent`), the
/// `mention-reachable` gate check and its converse `trigger-agrees` (both advisory). Guidance and
/// `source` ride each clause but are product prose, so they are excluded from this
/// structural pin. No `optional` clause over `paths`: the SDK floor asserts nothing
/// decidable for an optional field's *presence*, so the lock carries no such row —
/// but `glob-valid` over `paths` is decidable content, so it does.
fn expected_clauses() -> Vec<(Severity, Predicate)> {
    vec![
        (
            Severity::Required,
            Predicate::ForbiddenKeys {
                keys: vec![
                    "description".to_string(),
                    "globs".to_string(),
                    "alwaysApply".to_string(),
                ],
            },
        ),
        (
            Severity::Required,
            Predicate::GlobValid {
                field: "paths".to_string(),
            },
        ),
        (
            Severity::Advisory,
            Predicate::When {
                guard: Box::new(Predicate::Loads {
                    moment: LoadMoment::Launch,
                }),
                body: vec![Clause {
                    label: "rule.when.loads=launch.extent".to_string(),
                    severity: Severity::Advisory,
                    predicate: Predicate::Extent {
                        unit: ExtentUnit::Lines,
                        max: 200,
                        whole: false,
                    },
                    guidance: None,
                    source: None,
                }],
            },
        ),
        (
            Severity::Advisory,
            Predicate::When {
                guard: Box::new(Predicate::Loads {
                    moment: LoadMoment::OnDemand,
                }),
                body: vec![Clause {
                    label: "rule.when.loads=on-demand.extent".to_string(),
                    severity: Severity::Advisory,
                    predicate: Predicate::Extent {
                        unit: ExtentUnit::Characters,
                        max: 40_000,
                        whole: false,
                    },
                    guidance: None,
                    source: None,
                }],
            },
        ),
        (
            Severity::Advisory,
            Predicate::MentionReachable {
                scope_field: "paths".to_string(),
                gate_field: "paths".to_string(),
            },
        ),
        (
            Severity::Advisory,
            Predicate::TriggerAgrees {
                scope_field: "paths".to_string(),
                gate_field: "paths".to_string(),
            },
        ),
    ]
}

/// A `when`'s body clauses with their guidance and source dropped — product prose this
/// structural pin excludes at every depth, the body's included.
fn without_body_prose(predicate: &Predicate) -> Predicate {
    match predicate {
        Predicate::When { guard, body } => Predicate::When {
            guard: guard.clone(),
            body: body
                .iter()
                .map(|clause| Clause {
                    guidance: None,
                    source: None,
                    ..clause.clone()
                })
                .collect(),
        },
        Predicate::Required { .. }
        | Predicate::Optional { .. }
        | Predicate::Type { .. }
        | Predicate::MinLen { .. }
        | Predicate::MaxLen { .. }
        | Predicate::Range { .. }
        | Predicate::Enum { .. }
        | Predicate::Deny { .. }
        | Predicate::ForbiddenKeys { .. }
        | Predicate::ClosedKeys
        | Predicate::AllowedChars { .. }
        | Predicate::Shape { .. }
        | Predicate::Extent { .. }
        | Predicate::RequireSections { .. }
        | Predicate::MustDefine { .. }
        | Predicate::SectionContains { .. }
        | Predicate::NameMatchesDir
        | Predicate::UniqueName
        | Predicate::Unshadowed
        | Predicate::DependencyExists
        | Predicate::Count { .. }
        | Predicate::Unique { .. }
        | Predicate::Listing { .. }
        | Predicate::Membership { .. }
        | Predicate::Degree { .. }
        | Predicate::ReachedFrom { .. }
        | Predicate::Kind { .. }
        | Predicate::GlobValid { .. }
        | Predicate::MentionReachable { .. }
        | Predicate::TriggerAgrees { .. }
        | Predicate::Reachable
        | Predicate::Fresh
        | Predicate::LocusDeclared
        | Predicate::EngineMatches
        | Predicate::Resolves
        | Predicate::ImportBacked
        | Predicate::FormatPlacesEdges
        | Predicate::Loads { .. } => predicate.clone(),
    }
}

/// The embedded rule built-in carries exactly the decidable clause vector at its
/// declared severities, and its display name is its bare kind label, `rule` — the
/// projection's argument payload (the `forbidden-keys` list, the `extent` bound)
/// survives unchanged.
#[test]
fn rule_builtin_carries_the_decidable_clause_vector() {
    let contract = common::builtin_floor("rule");
    assert_eq!(contract.name, "rule");

    let clauses: Vec<(Severity, Predicate)> = contract
        .clauses
        .iter()
        .map(|clause| (clause.severity, without_body_prose(&clause.predicate)))
        .collect();
    assert_eq!(clauses, expected_clauses());
}

/// A built-in floor's clauses are *guided and cited* — each pairs a `source`
/// provenance of taste with the hover-sized why. Pinning the
/// presence keeps the update ritual honest (walk the clauses, re-check their
/// citations) without coupling to the citation text — and proves both channels
/// survive the row projection, not just the predicate.
#[test]
fn every_rule_builtin_clause_is_guided_and_cited() {
    for clause in &common::builtin_floor("rule").clauses {
        assert!(
            clause.guidance.is_some(),
            "a built-in clause must carry its guidance, got: {:?}",
            clause.predicate,
        );
        assert!(
            clause.source.is_some(),
            "a built-in clause must carry its source citation, got: {:?}",
            clause.predicate,
        );
    }
}

/// No undecidable clause survives. The rule built-in — like the skill one — encodes
/// *only* decidable predicates: every clause is a true/false fact over the artifact,
/// never a semantic guess.
#[test]
fn rule_builtin_encodes_only_decidable_clauses() {
    let contract = common::builtin_floor("rule");

    let kinds: BTreeSet<&str> = contract
        .clauses
        .iter()
        .map(|clause| clause.predicate.key())
        .collect();

    assert_eq!(
        kinds,
        BTreeSet::from([
            "forbidden-keys",
            "glob-valid",
            "mention-reachable",
            "trigger-agrees",
            "when",
        ]),
        "the rule built-in must carry only its declared decidable predicates",
    );
}

/// The shipped rule floor's `glob-valid` clause fires over a `paths` carrying an
/// unparseable glob and stays silent over a valid brace-expansion glob, exercised end
/// to end against the real embedded floor
/// (not a synthetic one-clause contract).
#[test]
fn the_rule_floor_glob_valid_clause_fires_on_an_unparseable_paths_glob() {
    use temper::check::Severity as FindingSeverity;
    use temper::engine;

    // A rule whose `paths` carries an unparseable glob (`[` opens a character class
    // that never closes) alongside a well-formed one — only the broken entry is a
    // finding.
    let broken = rule_features(&["src/**/*.rs", "["]);
    let diagnostics = engine::validate(
        &common::builtin_floor("rule"),
        std::slice::from_ref(&broken),
    );
    let glob_findings: Vec<&temper::check::Diagnostic> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.rule == "rule.glob-valid.paths")
        .collect();
    assert_eq!(
        glob_findings.len(),
        1,
        "exactly the one unparseable glob fires, got: {diagnostics:?}",
    );
    // The clause ships at `required`, so the finding blocks the gate.
    assert_eq!(glob_findings[0].severity, FindingSeverity::Error);

    // A valid glob (brace expansion included) passes — no `glob-valid` finding.
    let valid = rule_features(&["src/**/*.{rs,toml}", "docs/*.md"]);
    let clean = engine::validate(&common::builtin_floor("rule"), std::slice::from_ref(&valid));
    assert!(
        clean
            .iter()
            .all(|diagnostic| diagnostic.rule != "rule.glob-valid.paths"),
        "a valid brace-expansion glob must not fire glob-valid, got: {clean:?}",
    );
}

/// A `Features` carrying only a `paths` list — the one field the rule floor's
/// `glob-valid` clause reads.
fn rule_features(paths: &[&str]) -> temper::extract::Features {
    use std::collections::BTreeMap;

    let mut fields = BTreeMap::new();
    fields.insert("paths".to_string(), serde_json::Value::from(paths.to_vec()));
    temper::extract::Features {
        fields,
        body_lines: 1,
        ..common::features("demo")
    }
}

/// Drive a bare harness through the shipped floor: a rule `style` scoped by
/// `rule_paths` mentioning a skill `standards` gated by `skill_paths`. The lock carries
/// the mention row and **nothing else** — no requirement, no `satisfies` — so whatever
/// fires here fires off the embedded `rule` default contract alone. That absence is the
/// acceptance: coverage with zero opt-in.
fn bare_harness_run(
    slug: &str,
    rule_paths: Option<&str>,
    skill_paths: Option<&str>,
    reporter: Option<&str>,
) -> common::CheckRun {
    let root = common::tmpdir(slug);
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_rule(rule_paths),
        "standards",
        &common::gated_skill("standards", skill_paths),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "skill:standards")],
            ..Declarations::default()
        },
        Vec::new(),
    );

    common::check_in(&root, &[], reporter)
}

/// The shipped floor's `mention-reachable` clause fires on a rule whose `paths` sit
/// outside the gate of the skill it mentions — with no opt-in anywhere. The rule loads
/// under `src/**`; the skill is invocable only once a `docs/**` file is read, and
/// invoking it outside that gate hard-errors. The finding is **advisory**, so the gate
/// does not block: glob containment can be wrong, and a check that can be wrong must
/// not fail a run (intent.md invariant 5 leaves escalation to the corpus).
#[test]
fn the_rule_floor_flags_a_mention_of_a_gated_skill_with_zero_opt_in() {
    let run = bare_harness_run("rule-floor-mr", Some("src/**"), Some("docs/**"), None);
    assert!(
        run.output.contains("mention-reachable") && run.output.contains("standards"),
        "the shipped rule floor alone must flag the unreachable mention, got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "the clause ships advisory — glob containment can be wrong, so the finding must \
         not block the run ⇒ zero, got:\n{}",
        run.output
    );
}

/// The floor's clause stays silent where the mention is reachable: the rule's every
/// scope glob appears verbatim in the skill's gate, so the mention fires only where the
/// skill can be invoked. Pins that the default contract is not a blanket alarm on any
/// harness that mentions a gated skill.
#[test]
fn the_rule_floor_is_silent_when_the_mention_sits_inside_the_targets_gate() {
    let run = bare_harness_run(
        "rule-floor-mr-clean",
        Some("docs/**"),
        Some("docs/**"),
        Some("github"),
    );
    assert_checked(&run, &["rule (1", "skill (1"]);
    assert!(
        !run.output.contains("mention-reachable"),
        "a scope literally contained in the gate is no finding, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// A strict-subset scope glob no longer fires uncontained: a rule scoped to
/// `database/x/**/*.sql` mentioning a skill gated to `**/*.sql` is silent, since
/// every path matching the rule's scope also matches the skill's gate. This regression
/// pins the fix for GH #33 — subset-aware containment via glob pattern analysis.
#[test]
fn the_rule_floor_is_silent_when_the_scope_is_a_structural_subset_of_the_gate() {
    let run = bare_harness_run(
        "rule-floor-mr-subset",
        Some("database/x/**/*.sql"),
        Some("**/*.sql"),
        Some("github"),
    );
    assert_checked(&run, &["rule (1", "skill (1"]);
    assert!(
        !run.output.contains("mention-reachable"),
        "a scope glob that is a structural subset of the gate glob is no finding, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// The converse half of the gate check: a rule scoped to `src/core/**` mentioning a skill
/// gated to `src/**` sits inside the gate, so `mention-reachable` is silent — but the
/// skill can be invoked across `src/**` where the rule never loads, so the two triggers
/// of one area disagree and the floor's `trigger-agrees` clause draws one advisory.
#[test]
fn a_rule_whose_globs_are_narrower_than_its_mentioned_skills_paths_draws_the_trigger_agreement_advisory()
 {
    let run = bare_harness_run("rule-floor-ta", Some("src/core/**"), Some("src/**"), None);
    assert_eq!(
        run.output.matches("trigger-agrees").count(),
        1,
        "a rule narrower than its skill's gate draws one trigger agreement advisory, got:\n{}",
        run.output
    );
    assert!(
        !run.output.contains("mention-reachable"),
        "the scope sits inside the gate, so the forward half is silent, got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "the clause ships advisory ⇒ zero, got:\n{}",
        run.output
    );
}

/// Equal glob sets are one trigger: neither half of the gate check fires.
#[test]
fn a_rule_whose_globs_equal_its_mentioned_skills_paths_draws_no_trigger_agreement_advisory() {
    let run = bare_harness_run(
        "rule-floor-ta-equal",
        Some("src/**"),
        Some("src/**"),
        Some("github"),
    );
    assert_checked(&run, &["rule (1", "skill (1"]);
    assert!(
        !run.output.contains("trigger-agrees") && !run.output.contains("mention-reachable"),
        "equal sets are silent, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// A rule whose body runs past `chars` characters, scoped by `paths` or not.
fn sized_rule_run(
    slug: &str,
    paths: Option<&str>,
    chars: usize,
    reporter: Option<&str>,
) -> common::CheckRun {
    let root = common::tmpdir(slug);
    let scope = paths.map_or_else(String::new, |glob| format!("paths: [\"{glob}\"]\n"));
    // Few long lines, so the 200-line advisory stays silent and only the size limit can
    // speak.
    let line = format!("{}\n", "x".repeat(999));
    let body = line.repeat(chars / line.len() + 1);
    common::write_sibling(
        &root,
        ".claude/rules/big.md",
        &format!("---\n{scope}---\n# Big\n\n{body}"),
    );
    common::write_lock(&root, Declarations::default(), Vec::new());
    common::check_in(&root, &[], reporter)
}

/// A path-scoped rule loads on demand, and the runtime cuts an on-demand file past its
/// per-file character limit (40,000 at the smallest documented window) to its start, so
/// the floor draws one advisory naming the truncation — advisory, so the run stays zero.
#[test]
fn a_path_scoped_rule_past_the_on_demand_size_limit_draws_the_rule_size_advisory() {
    let run = sized_rule_run("rule-size-scoped", Some("src/**"), 40_001, None);
    assert_eq!(
        run.output
            .matches("rule.when.loads=on-demand.extent")
            .count(),
        1,
        "a scoped rule over the limit draws one size advisory, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("truncated"),
        "the advisory names the truncation, got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "the clause ships advisory ⇒ zero, got:\n{}",
        run.output
    );
}

/// A rule with no `paths` loads at launch and arrives whole, so the same size draws no
/// size advisory: the guard holds only where the rule loads on demand.
#[test]
fn an_unscoped_rule_past_the_on_demand_size_limit_draws_no_rule_size_advisory() {
    let run = sized_rule_run("rule-size-unscoped", None, 40_001, Some("github"));
    assert_checked(&run, &["rule (1"]);
    assert!(
        !run.output.contains("rule.when.loads=on-demand"),
        "a launch-loaded rule is not cut, so no size advisory, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// A rule of `lines` short lines at `path`, its frontmatter scoped by `paths` or not.
fn long_rule_run(
    slug: &str,
    path: &str,
    paths: Option<&str>,
    lines: usize,
    reporter: Option<&str>,
) -> common::CheckRun {
    let root = common::tmpdir(slug);
    let scope = paths.map_or_else(String::new, |glob| format!("paths: [\"{glob}\"]\n"));
    let body = "- an instruction\n".repeat(lines);
    common::write_sibling(&root, path, &format!("---\n{scope}---\n# Long\n\n{body}"));
    common::write_lock(&root, Declarations::default(), Vec::new());
    common::check_in(&root, &[], reporter)
}

/// The findings a run drew against the 200-line size target, whatever label the clause
/// carries: the line budget is the one `extent` whose finding names a line count.
fn line_budget_findings(run: &common::CheckRun) -> usize {
    run.output
        .lines()
        .filter(|line| line.contains("extent") && line.contains("lines"))
        .count()
}

/// The vacuity pin of a github-reported run: its `coverage.checked` census counts each of
/// `counts` (e.g. `"rule (1"`), so a silent verdict after it ranged over a real member.
fn assert_checked(run: &common::CheckRun, counts: &[&str]) {
    let findings = run.findings();
    let checked = common::findings_for(&findings, "coverage.checked");
    assert!(
        checked
            .iter()
            .any(|line| counts.iter().all(|count| line.contains(count))),
        "the run must check {counts:?} before its silence counts, got:\n{}",
        run.output
    );
}

/// A path-scoped rule loads on demand, paid only where it registers, so the launch line
/// budget does not judge it.
#[test]
fn a_paths_scoped_rule_past_two_hundred_lines_raises_no_extent_lines_finding() {
    let run = long_rule_run(
        "rule-lines-scoped",
        ".claude/rules/long.md",
        Some("src/**"),
        250,
        Some("github"),
    );
    assert_checked(&run, &["rule (1"]);
    assert_eq!(line_budget_findings(&run), 0, "got:\n{}", run.output);
    assert!(run.ok, "got:\n{}", run.output);
}

/// A rule under a subdirectory's own `.claude/rules/` registers on a read beneath that
/// directory, so even without `paths` it loads on demand and escapes the launch budget.
#[test]
fn a_rule_under_a_subdirectory_rules_directory_past_two_hundred_lines_raises_no_extent_lines_finding()
 {
    let run = long_rule_run(
        "rule-lines-nested",
        "apps/web/.claude/rules/long.md",
        None,
        250,
        Some("github"),
    );
    assert_checked(&run, &["rule (1"]);
    assert_eq!(line_budget_findings(&run), 0, "got:\n{}", run.output);
    assert!(run.ok, "got:\n{}", run.output);
}

/// A root rule without `paths` loads at launch and rides every session, so the line
/// budget judges it — one advisory, and the run stays zero.
#[test]
fn a_root_rule_without_paths_past_two_hundred_lines_raises_an_extent_lines_finding() {
    let run = long_rule_run("rule-lines-root", ".claude/rules/long.md", None, 250, None);
    assert_eq!(line_budget_findings(&run), 1, "got:\n{}", run.output);
    assert!(run.ok, "advisory ⇒ zero, got:\n{}", run.output);
}

/// The rule built-in is itself admissible — it passes the second green.
/// It carries
/// only closed-vocabulary clauses with no vacuous list, so `engine::admissibility`
/// returns nothing.
#[test]
fn the_rule_builtin_is_admissible() {
    let diagnostics =
        engine::admissibility(&common::builtin_floor("rule"), &engine::Locus::Document);
    assert!(
        diagnostics.is_empty(),
        "the rule built-in should be admissible, got: {diagnostics:?}",
    );
}

/// A harness of one rule and one skill at the given loci, the lock carrying only
/// `mention` from the rule to the skill — the nested counterpart of [`bare_harness_run`].
fn placed_harness_run(
    slug: &str,
    (rule_path, rule_paths): (&str, Option<&str>),
    (skill_dir, skill_paths): (&str, Option<&str>),
    mention: (&str, &str),
) -> common::CheckRun {
    let root = common::tmpdir(slug);
    common::write_sibling(&root, rule_path, &common::scoped_rule(rule_paths));
    common::write_sibling(
        &root,
        &format!("{skill_dir}/SKILL.md"),
        &common::gated_skill("standards", skill_paths),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention(mention.0, mention.1)],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::check_in(&root, &[], Some("github"))
}

/// The run's `mention-reachable` findings, whatever field label the clause carries.
fn mention_reachable_findings(run: &common::CheckRun) -> Vec<String> {
    run.findings()
        .into_iter()
        .filter(|line| line.contains(".mention-reachable."))
        .collect()
}

/// The mention resolved, so a silent verdict ranged over a real edge.
fn assert_mention_resolved(run: &common::CheckRun) {
    assert_checked(run, &["rule (1", "skill (1"]);
    assert!(
        !run.output.contains("resolves to no member"),
        "the mention must resolve before its verdict counts, got:\n{}",
        run.output
    );
}

/// A nested skill is listed once any file beneath its subdirectory is read, so it is
/// gated even with no `paths`, and an unscoped root rule's mention of it can fire where
/// it cannot be invoked.
#[test]
fn an_unscoped_rule_mentioning_a_nested_skill_that_declares_no_paths_draws_a_mention_reachable_finding()
 {
    let run = placed_harness_run(
        "rule-mr-nested-skill-unscoped",
        (".claude/rules/style.md", None),
        ("apps/web/.claude/skills/standards", None),
        ("rule:style", "skill:apps:web:standards"),
    );
    assert_mention_resolved(&run);
    let reachable = mention_reachable_findings(&run);
    assert_eq!(reachable.len(), 1, "got:\n{}", run.output);
    assert!(
        reachable[0].contains("apps/web/**"),
        "the gate named is the skill's subdirectory, got:\n{}",
        run.output
    );
    assert!(run.ok, "advisory ⇒ zero, got:\n{}", run.output);
}

/// A nested rule with no `paths` still loads only once a file beneath its subdirectory is
/// read, so an unscoped root rule's mention of it is gated by that subdirectory.
#[test]
fn an_unscoped_rule_mentioning_a_nested_rule_that_declares_no_paths_draws_a_mention_reachable_finding()
 {
    let root = common::tmpdir("rule-mr-nested-rule-unscoped");
    common::write_sibling(&root, ".claude/rules/style.md", &common::scoped_rule(None));
    common::write_sibling(
        &root,
        "apps/web/.claude/rules/local.md",
        &common::scoped_rule(None),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "rule:apps:web:local")],
            ..Declarations::default()
        },
        Vec::new(),
    );
    let run = common::check_in(&root, &[], Some("github"));
    assert_checked(&run, &["rule (2"]);
    assert!(
        !run.output.contains("resolves to no member"),
        "the mention must resolve before its verdict counts, got:\n{}",
        run.output
    );
    let reachable = mention_reachable_findings(&run);
    assert_eq!(reachable.len(), 1, "got:\n{}", run.output);
    assert!(
        reachable[0].contains("apps/web/**") && reachable[0].contains("subdirectory"),
        "the gate named is the nested rule's subdirectory, got:\n{}",
        run.output
    );
    assert!(run.ok, "advisory ⇒ zero, got:\n{}", run.output);
}

/// A nested skill's `paths` gate nothing: a rule scoped to its subdirectory mentions it
/// exactly where it is listed, even when its globs name an area no read beneath that
/// subdirectory could match.
#[test]
fn a_rule_scoped_beneath_a_nested_skills_subdirectory_mentioning_it_is_silent_whatever_the_skills_paths_say()
 {
    let run = placed_harness_run(
        "rule-mr-nested-skill-scoped",
        (".claude/rules/style.md", Some("apps/web/**")),
        ("apps/web/.claude/skills/standards", Some("zzz/**")),
        ("rule:style", "skill:apps:web:standards"),
    );
    assert_mention_resolved(&run);
    assert!(
        !run.output.contains("mention-reachable") && !run.output.contains("trigger-agrees"),
        "the scope and the subdirectory gate agree, got:\n{}",
        run.output
    );
}

/// A nested rule's `paths` match from its subdirectory: `src/**` under `apps/web/` is
/// `apps/web/src/**`, inside a root skill gated there and outside one gated to `src/**`.
#[test]
fn a_nested_rules_scope_is_judged_from_its_subdirectory_against_a_root_skills_gate() {
    let inside = placed_harness_run(
        "rule-mr-nested-rule-inside",
        ("apps/web/.claude/rules/style.md", Some("src/**")),
        (".claude/skills/standards", Some("apps/web/src/**")),
        ("rule:apps:web:style", "skill:standards"),
    );
    assert_mention_resolved(&inside);
    assert!(
        !inside.output.contains("mention-reachable") && !inside.output.contains("trigger-agrees"),
        "`src/**` beneath `apps/web/` is the skill's gate, got:\n{}",
        inside.output
    );

    let outside = placed_harness_run(
        "rule-mr-nested-rule-outside",
        ("apps/web/.claude/rules/style.md", Some("src/**")),
        (".claude/skills/standards", Some("src/**")),
        ("rule:apps:web:style", "skill:standards"),
    );
    assert_mention_resolved(&outside);
    let reachable = mention_reachable_findings(&outside);
    assert_eq!(reachable.len(), 1, "got:\n{}", outside.output);
    assert!(
        reachable[0].contains("apps/web/src/**"),
        "the scope is named from the root, got:\n{}",
        outside.output
    );
}
