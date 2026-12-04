//! A `when` guard over the member's load moment: its body binds on a member the runtime
//! loads on demand and is silent on one it loads at launch. The moment is read off the
//! member's registration — a subdirectory's `CLAUDE.md` registers on a read beneath its
//! directory, a rule declaring `paths` on a read of a match — never off a field.

use std::path::Path;

use temper::drift::{AbsenceGateRow, BoundRow, ClauseRow, Declarations, KindFactRow};

use crate::common::{self, check_harness, write_sibling};

/// A body three lines long — past the one-line budget the guarded body declares.
const THREE_LINES: &str = "# Notes\n\nKeep it short.\n";

/// A lock whose `kind` contract is one `when(loads(moment), [extent(lines, 1)])`.
fn guard_lock(root: &Path, kind: &str, moment: &str) {
    common::write_lock(
        root,
        Declarations {
            clauses: vec![ClauseRow {
                kind: Some(kind.to_string()),
                values: Some(vec![moment.to_string()]),
                guard_predicate: Some("loads".to_string()),
                body: Some(vec![ClauseRow {
                    bound: Some(BoundRow {
                        min: None,
                        max: Some(1),
                        entry: None,
                    }),
                    unit: Some("lines".to_string()),
                    ..common::clause("extent", "advisory")
                }]),
                ..common::clause("when", "advisory")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );
}

/// A root and a subdirectory `CLAUDE.md`, both past the guarded body's budget.
fn memory_harness(label: &str, moment: &str) -> Vec<String> {
    let harness = common::tmpdir(label);
    write_sibling(&harness, "CLAUDE.md", THREE_LINES);
    write_sibling(&harness, "apps/web/CLAUDE.md", THREE_LINES);
    guard_lock(&harness, "memory", moment);
    let (findings, _) = check_harness(&harness);
    findings
}

fn guarded(findings: &[String], moment: &str) -> Vec<String> {
    common::findings_for(findings, &format!("memory.when.loads={moment}.extent"))
        .into_iter()
        .cloned()
        .collect()
}

#[test]
fn a_load_moment_guard_binds_its_body_on_a_member_that_loads_on_demand() {
    let findings = memory_harness("load-moment-on-demand", "on-demand");
    let fired = guarded(&findings, "on-demand");
    assert_eq!(
        fired.len(),
        1,
        "one finding, the subdirectory's: {findings:#?}"
    );
    assert!(
        fired[0].contains("::apps:web:CLAUDE:"),
        "the on-demand member is the subdirectory's `CLAUDE.md`: {findings:#?}"
    );
}

#[test]
fn a_load_moment_guard_is_silent_on_a_member_that_loads_at_launch() {
    let findings = memory_harness("load-moment-launch-silent", "on-demand");
    let fired = guarded(&findings, "on-demand");
    assert_eq!(
        fired.len(),
        1,
        "the guard judges the harness, binding its one on-demand member: {findings:#?}"
    );
    assert!(
        fired
            .iter()
            .all(|finding| finding.contains("::apps:web:CLAUDE:")),
        "the root `CLAUDE.md` loads at launch, so the guard is silent on it: {findings:#?}"
    );

    // The converse guard binds the launch-loaded member and nothing else.
    let findings = memory_harness("load-moment-launch-binds", "launch");
    let fired = guarded(&findings, "launch");
    assert_eq!(fired.len(), 1, "one finding, the root's: {findings:#?}");
    assert!(
        !fired[0].contains("::apps:web:CLAUDE:"),
        "the launch-loaded member is the root `CLAUDE.md`: {findings:#?}"
    );
}

#[test]
fn a_rule_declaring_paths_loads_on_demand_and_one_without_at_launch() {
    let harness = common::tmpdir("load-moment-rule-paths");
    write_sibling(
        &harness,
        ".claude/rules/scoped.md",
        &format!("---\npaths: \"src/**\"\n---\n{THREE_LINES}"),
    );
    write_sibling(&harness, ".claude/rules/always.md", THREE_LINES);
    write_sibling(&harness, "src/lib.rs", "");
    guard_lock(&harness, "rule", "on-demand");
    let (findings, _) = check_harness(&harness);
    let fired: Vec<&String> = common::findings_for(&findings, "rule.when.loads=on-demand.extent");
    assert_eq!(fired.len(), 1, "the scoped rule alone: {findings:#?}");
    assert!(fired[0].contains("scoped"), "{findings:#?}");
}

#[test]
fn a_load_moment_guard_as_a_clause_of_its_own_is_inadmissible() {
    let harness = common::tmpdir("load-moment-bare");
    write_sibling(&harness, "CLAUDE.md", THREE_LINES);
    common::write_lock(
        &harness,
        Declarations {
            clauses: vec![ClauseRow {
                kind: Some("memory".to_string()),
                values: Some(vec!["on-demand".to_string()]),
                ..common::clause("loads", "advisory")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );
    let (findings, ok) = check_harness(&harness);
    assert!(!ok, "a bare `loads` clause decides nothing: {findings:#?}");
    assert!(
        findings
            .iter()
            .any(|finding| finding.contains("`when` guard form only")),
        "{findings:#?}"
    );
}

#[test]
fn a_loads_on_demand_guard_binds_over_a_custom_kind_registering_always_behind_an_on_demand_absence_gate()
 {
    let harness = common::tmpdir("load-moment-custom-always-gated");
    write_sibling(&harness, "NOTES.md", THREE_LINES);
    write_sibling(&harness, "apps/web/NOTES.md", THREE_LINES);
    common::write_lock(
        &harness,
        Declarations {
            kinds: vec![KindFactRow {
                unit_shape: Some("file".to_string()),
                registration: vec!["always".to_string()],
                absence_gate: vec![AbsenceGateRow {
                    template: "**/NOTES.md".to_string(),
                    absent: vec!["SKIP.md".to_string()],
                }],
                ..common::kind_facts("notes", ".", "**/NOTES.md")
            }],
            clauses: vec![ClauseRow {
                kind: Some("notes".to_string()),
                values: Some(vec!["on-demand".to_string()]),
                guard_predicate: Some("loads".to_string()),
                body: Some(vec![ClauseRow {
                    bound: Some(BoundRow {
                        min: None,
                        max: Some(1),
                        entry: None,
                    }),
                    unit: Some("lines".to_string()),
                    ..common::clause("extent", "advisory")
                }]),
                ..common::clause("when", "advisory")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );
    let (findings, _) = check_harness(&harness);
    let fired = common::findings_for(&findings, "notes.when.loads=on-demand.extent");
    assert_eq!(
        fired.len(),
        1,
        "the subdirectory's member alone: {findings:#?}"
    );
    let subdirectory = fired[0];
    assert!(subdirectory.contains("apps:web"), "{findings:#?}");

    // `explain` states the same moment the guard judged, for both members.
    let subdirectory = common::explain_in(&harness, "apps:web:NOTES");
    assert!(
        subdirectory.contains("`always`: loaded on demand"),
        "{subdirectory}"
    );
    let root = common::explain_in(&harness, "NOTES");
    assert!(root.contains("`always`: loaded at launch"), "{root}");
}

/// The `on-demand` and `launch` guards' findings over one invoked member of `kind`.
fn invoked_findings(label: &str, kind: &str, path: &str, frontmatter: &str) -> [usize; 2] {
    ["on-demand", "launch"].map(|moment| {
        let harness = common::tmpdir(&format!("{label}-{moment}"));
        write_sibling(
            &harness,
            path,
            &format!("---\n{frontmatter}---\n{THREE_LINES}"),
        );
        guard_lock(&harness, kind, moment);
        let (findings, _) = check_harness(&harness);
        common::findings_for(&findings, &format!("{kind}.when.loads={moment}.extent")).len()
    })
}

#[test]
fn a_loads_on_demand_guard_binds_its_body_on_an_invoked_skill() {
    for (label, frontmatter) in [
        ("load-moment-skill", "description: Ship a release.\n"),
        (
            "load-moment-skill-paths",
            "description: Ship a release.\npaths: \"**\"\n",
        ),
    ] {
        let fired = invoked_findings(label, "skill", ".claude/skills/ship/SKILL.md", frontmatter);
        assert_eq!(fired, [1, 0], "on demand binds, launch is silent: {label}");
    }
}

#[test]
fn a_loads_on_demand_guard_binds_its_body_on_an_agent() {
    let fired = invoked_findings(
        "load-moment-agent",
        "agent",
        ".claude/agents/reviewer.md",
        "name: reviewer\ndescription: Review a diff.\n",
    );
    assert_eq!(fired, [1, 0], "on demand binds, launch is silent");
}

#[test]
fn a_loads_on_demand_guard_binds_its_body_on_a_command() {
    let fired = invoked_findings(
        "load-moment-command",
        "command",
        ".claude/commands/deploy.md",
        "description: Deploy the site.\n",
    );
    assert_eq!(fired, [1, 0], "on demand binds, launch is silent");
}

/// The shipped lock with one more `output-style` clause: `when(loads(moment),
/// [extent(lines, 1)])`. The shipped lock carries the `outputStyle` edges a selection is
/// read through, as an emitted lock of a program composing the built-ins does.
fn style_guard_lock(root: &Path, moment: &str) {
    let mut declarations = temper::builtin_lock::declarations().clone();
    declarations.clauses.push(ClauseRow {
        kind: Some("output-style".to_string()),
        values: Some(vec![moment.to_string()]),
        guard_predicate: Some("loads".to_string()),
        body: Some(vec![ClauseRow {
            bound: Some(BoundRow {
                min: None,
                max: Some(1),
                entry: None,
            }),
            unit: Some("lines".to_string()),
            ..common::clause("extent", "advisory")
        }]),
        ..common::clause("when", "advisory")
    });
    common::write_lock(root, declarations, Vec::new());
}

/// Two output styles past the guarded body's budget, `terse` and `verbose`, with a
/// committed settings file selecting `terse` alone; the findings the `moment` guard fires.
fn style_harness(label: &str, moment: &str) -> Vec<String> {
    let harness = common::tmpdir(label);
    write_sibling(&harness, ".claude/output-styles/terse.md", THREE_LINES);
    write_sibling(&harness, ".claude/output-styles/verbose.md", THREE_LINES);
    common::write_settings(&harness, "{ \"outputStyle\": \"terse\" }\n");
    style_guard_lock(&harness, moment);
    let (findings, _) = check_harness(&harness);
    common::findings_for(
        &findings,
        &format!("output-style.when.loads={moment}.extent"),
    )
    .into_iter()
    .cloned()
    .collect()
}

#[test]
fn a_loads_launch_guard_binds_its_body_on_an_output_style_a_settings_file_selects() {
    let fired = style_harness("load-moment-style-selected", "launch");
    assert_eq!(fired.len(), 1, "the selected style alone: {fired:#?}");
    assert!(
        fired[0].contains("terse"),
        "the selected style loads at launch: {fired:#?}"
    );
}

#[test]
fn a_loads_guard_is_silent_on_an_output_style_no_settings_file_selects() {
    let launch = style_harness("load-moment-style-unselected-launch", "launch");
    // Non-vacuity: the guard binds where a settings file selects the style.
    assert!(
        launch.iter().any(|finding| finding.contains("terse")),
        "the selected style is judged: {launch:#?}"
    );
    assert!(
        launch.iter().all(|finding| !finding.contains("verbose")),
        "no committed setting selects `verbose`, so no launch guard judges it: {launch:#?}"
    );
    let on_demand = style_harness("load-moment-style-unselected-on-demand", "on-demand");
    assert_eq!(
        on_demand,
        Vec::<String>::new(),
        "an output style never loads on demand: {on_demand:#?}"
    );
}

/// The shipped lock with one more `supporting-doc` clause: `when(loads(moment),
/// [extent(lines, 1)])`.
fn supporting_doc_guard_lock(root: &Path, moment: &str) {
    let mut declarations = temper::builtin_lock::declarations().clone();
    declarations.clauses.push(ClauseRow {
        kind: Some("supporting-doc".to_string()),
        values: Some(vec![moment.to_string()]),
        guard_predicate: Some("loads".to_string()),
        body: Some(vec![ClauseRow {
            bound: Some(BoundRow {
                min: None,
                max: Some(1),
                entry: None,
            }),
            unit: Some("lines".to_string()),
            ..common::clause("extent", "advisory")
        }]),
        ..common::clause("when", "advisory")
    });
    common::write_lock(root, declarations, Vec::new());
}

/// A skill whose body points at its `reference.md`, a supporting doc past the guarded
/// body's budget.
fn write_skill_with_reference(root: &Path) {
    common::write_skill(
        root,
        "review",
        "---\nname: review\ndescription: Reviews a change.\n---\n# Review\n\nRead [the reference](reference.md) before reviewing.\n",
    );
    write_sibling(root, ".claude/skills/review/reference.md", THREE_LINES);
}

/// The findings a `moment` guard over `supporting-doc` fires on a skill's reference doc.
fn supporting_doc_harness(label: &str, moment: &str) -> Vec<String> {
    let harness = common::tmpdir(label);
    write_skill_with_reference(&harness);
    supporting_doc_guard_lock(&harness, moment);
    let (findings, _) = check_harness(&harness);
    common::findings_for(
        &findings,
        &format!("supporting-doc.when.loads={moment}.extent"),
    )
    .into_iter()
    .cloned()
    .collect()
}

#[test]
fn a_loads_on_demand_guard_binds_its_body_on_a_supporting_doc() {
    let fired = supporting_doc_harness("load-moment-supporting-doc-on-demand", "on-demand");
    assert_eq!(fired.len(), 1, "the reference doc alone: {fired:#?}");
    assert!(
        fired[0].contains("reference"),
        "the supporting doc loads when read: {fired:#?}"
    );
}

#[test]
fn a_loads_launch_guard_is_silent_on_a_supporting_doc() {
    // Non-vacuity: the same doc is judged by the on-demand guard.
    let on_demand = supporting_doc_harness("load-moment-supporting-doc-nonvacuous", "on-demand");
    assert_eq!(on_demand.len(), 1, "{on_demand:#?}");
    let launch = supporting_doc_harness("load-moment-supporting-doc-launch", "launch");
    assert_eq!(
        launch,
        Vec::<String>::new(),
        "a supporting doc never loads at launch: {launch:#?}"
    );
}

#[test]
fn explain_narrates_a_supporting_doc_as_loading_when_its_skill_directs_a_read() {
    let harness = common::tmpdir("load-moment-supporting-doc-explain");
    write_skill_with_reference(&harness);
    common::write_lock(
        &harness,
        temper::builtin_lock::declarations().clone(),
        Vec::new(),
    );
    let narration = common::explain_in(&harness, "skill:review/supporting-doc/reference");
    assert!(
        narration
            .contains("`on-read`: loads on demand, when its skill's body directs a read of it."),
        "the supporting doc loads when its skill sends Claude to it, got: {narration}"
    );
}

#[test]
fn a_supporting_doc_no_skill_body_references_is_still_reported_unreachable() {
    let harness = common::tmpdir("load-moment-supporting-doc-unreferenced");
    common::write_skill(
        &harness,
        "review",
        "---\nname: review\ndescription: Reviews a change.\n---\n# Review\n",
    );
    write_sibling(&harness, ".claude/skills/review/orphan.md", THREE_LINES);
    common::write_lock(
        &harness,
        temper::builtin_lock::declarations().clone(),
        Vec::new(),
    );
    let (findings, _) = check_harness(&harness);
    let unreached = common::findings_for(&findings, "supporting-doc.degree");
    assert_eq!(unreached.len(), 1, "{findings:#?}");
    assert!(unreached[0].contains("orphan"), "{findings:#?}");
}

/// Whether `check` refuses a `loads` guard over `kind` as reading a content-less kind,
/// with the finding naming the kind.
fn refuses_contentless(findings: &[String], kind: &str) -> bool {
    findings.iter().any(|finding| {
        finding.contains(&format!("none of kind `{kind}`'s channels carries"))
            && finding.contains(&format!("{kind}.when.loads="))
    })
}

/// `check` over a harness whose lock carries a `loads` guard on `kind` alone.
fn guarded_kind_check(label: &str, kind: &str) -> (Vec<String>, bool) {
    let harness = common::tmpdir(label);
    write_sibling(&harness, "CLAUDE.md", THREE_LINES);
    guard_lock(&harness, kind, "launch");
    check_harness(&harness)
}

#[test]
fn a_loads_guard_over_a_kind_registering_only_content_less_channels_is_inadmissible() {
    // `hook` registers `event`, `mcp-server` `connection`: neither loads content.
    for kind in ["hook", "mcp-server"] {
        let (findings, ok) = guarded_kind_check(&format!("load-moment-contentless-{kind}"), kind);
        assert!(
            !ok,
            "a `loads` guard over `{kind}` decides nothing: {findings:#?}"
        );
        assert!(refuses_contentless(&findings, kind), "{findings:#?}");
    }

    // A custom kind registering only content-less channels refuses on the same terms.
    let harness = common::tmpdir("load-moment-contentless-custom");
    write_sibling(&harness, "SERVERS.md", THREE_LINES);
    common::write_lock(
        &harness,
        Declarations {
            kinds: vec![KindFactRow {
                unit_shape: Some("file".to_string()),
                registration: vec!["connection".to_string(), "registry".to_string()],
                ..common::kind_facts("servers", ".", "SERVERS.md")
            }],
            clauses: vec![ClauseRow {
                kind: Some("servers".to_string()),
                values: Some(vec!["launch".to_string()]),
                guard_predicate: Some("loads".to_string()),
                body: Some(vec![ClauseRow {
                    bound: Some(BoundRow {
                        min: None,
                        max: Some(1),
                        entry: None,
                    }),
                    unit: Some("lines".to_string()),
                    ..common::clause("extent", "advisory")
                }]),
                ..common::clause("when", "advisory")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );
    let (findings, ok) = check_harness(&harness);
    assert!(!ok, "{findings:#?}");
    assert!(refuses_contentless(&findings, "servers"), "{findings:#?}");
}

#[test]
fn a_loads_guard_over_a_kind_with_an_empty_registration_is_inadmissible() {
    let harness = common::tmpdir("load-moment-empty-registration");
    write_sibling(&harness, "NOTES.md", THREE_LINES);
    common::write_lock(
        &harness,
        Declarations {
            kinds: vec![KindFactRow {
                unit_shape: Some("file".to_string()),
                ..common::kind_facts("notes", ".", "NOTES.md")
            }],
            clauses: vec![ClauseRow {
                kind: Some("notes".to_string()),
                values: Some(vec!["on-demand".to_string()]),
                guard_predicate: Some("loads".to_string()),
                body: Some(vec![ClauseRow {
                    bound: Some(BoundRow {
                        min: None,
                        max: Some(1),
                        entry: None,
                    }),
                    unit: Some("lines".to_string()),
                    ..common::clause("extent", "advisory")
                }]),
                ..common::clause("when", "advisory")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );
    let (findings, ok) = check_harness(&harness);
    assert!(
        !ok,
        "a kind registering nothing loads nothing: {findings:#?}"
    );
    assert!(refuses_contentless(&findings, "notes"), "{findings:#?}");
}

#[test]
fn a_loads_guard_over_the_settings_kind_is_inadmissible() {
    let (findings, ok) = guarded_kind_check("load-moment-contentless-settings", "settings");
    assert!(!ok, "settings registers no channel: {findings:#?}");
    assert!(refuses_contentless(&findings, "settings"), "{findings:#?}");
}

#[test]
fn a_loads_guard_over_an_output_style_or_a_supporting_doc_is_admissible() {
    let style = common::tmpdir("load-moment-admissible-style");
    write_sibling(&style, ".claude/output-styles/terse.md", THREE_LINES);
    style_guard_lock(&style, "launch");
    let (findings, _) = check_harness(&style);
    assert!(
        !findings
            .iter()
            .any(|finding| finding.contains("channels carries")),
        "{findings:#?}"
    );

    let doc = common::tmpdir("load-moment-admissible-supporting-doc");
    write_skill_with_reference(&doc);
    supporting_doc_guard_lock(&doc, "on-demand");
    let (findings, _) = check_harness(&doc);
    assert!(
        !findings
            .iter()
            .any(|finding| finding.contains("channels carries")),
        "{findings:#?}"
    );
}

/// A harness holding one rule under `apps/web/.claude/rules/`, scoped to `src/**/*.rs`,
/// beside a nested rule no file reaches, a lock binding the root `reachable` clause, and
/// `file`: the `root.reachable` findings `check` reports over it.
fn nested_rule_reach(label: &str, file: &str) -> Vec<String> {
    let harness = common::tmpdir(label);
    write_sibling(
        &harness,
        "apps/web/.claude/rules/style.md",
        &common::scoped_rule(Some("src/**/*.rs")),
    );
    write_sibling(
        &harness,
        "apps/web/.claude/rules/stray.md",
        &common::scoped_rule(Some("never/**/*.xyz")),
    );
    write_sibling(&harness, file, "");
    common::write_lock(
        &harness,
        Declarations {
            clauses: vec![common::clause("reachable", "advisory")],
            ..Declarations::default()
        },
        Vec::new(),
    );
    let (findings, _) = check_harness(&harness);
    let reported: Vec<String> = common::findings_for(&findings, "root.reachable")
        .into_iter()
        .cloned()
        .collect();
    assert!(
        reported.iter().any(|finding| finding.contains("stray")),
        "the judge ranges over the nested rules, so the one no file reaches is reported: {findings:#?}"
    );
    reported
}

#[test]
fn a_nested_rule_whose_globs_match_a_file_beneath_its_subdirectory_is_reachable() {
    let reported = nested_rule_reach("nested-rule-reach-beneath", "apps/web/src/x.rs");
    assert!(
        !reported.iter().any(|finding| finding.contains("style")),
        "`src/**/*.rs` matches from `apps/web`, so `apps/web/src/x.rs` keeps the rule live: {reported:#?}"
    );
}

#[test]
fn a_nested_rule_whose_globs_match_only_a_root_path_outside_its_subdirectory_is_unreachable() {
    let reported = nested_rule_reach("nested-rule-reach-root-only", "src/x.rs");
    let style: Vec<&String> = reported
        .iter()
        .filter(|finding| finding.contains("style"))
        .collect();
    assert_eq!(
        style.len(),
        1,
        "the root's `src/x.rs` lies outside `apps/web`, so the rule is dead: {reported:#?}"
    );
    assert!(
        style[0].contains("beneath `apps/web`"),
        "the reason names the directory its globs match from: {}",
        style[0]
    );
}
