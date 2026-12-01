//! `check` refuses a playbook precondition the agent could never satisfy: a skill the
//! model may not invoke, or an agent that reaches the area's file tools but never
//! `Skill`; and advises one whose skill's `paths` gate misses the area.

use std::path::PathBuf;

use crate::common;

/// A harness whose lock records one area over `infra/**` requiring `skill:deploy`, with
/// the skill's frontmatter carrying `skill_extra` and, when given, one agent `builder`
/// carrying `agent_extra`.
fn harness(label: &str, skill_extra: &str, agent_extra: Option<&str>) -> PathBuf {
    let root = common::tmpdir(label);
    common::write_skill(
        &root,
        "deploy",
        &format!(
            "---\n\
             name: deploy\n\
             description: Use when deploying the infrastructure; not for anything else.\n\
             {skill_extra}---\n\
             # deploy\n\
             \n\
             Body.\n"
        ),
    );
    if let Some(extra) = agent_extra {
        common::write_sibling(
            &root,
            ".claude/agents/builder.md",
            &format!(
                "---\n\
                 name: builder\n\
                 description: Use when building the infrastructure; not for anything else.\n\
                 {extra}---\n\
                 You build the infrastructure.\n"
            ),
        );
    }
    common::write_sibling(
        &root,
        ".temper/lock.toml",
        "[[declaration.area]]\n\
         rule = \"rule:deploy\"\n\
         paths = [\"infra/**\"]\n\
         precondition = \"skill:deploy\"\n",
    );
    root
}

fn findings(root: &std::path::Path, rule: &str) -> (Vec<String>, bool) {
    let (all, ok) = common::check_harness(root);
    let matched = common::findings_for(&all, rule)
        .into_iter()
        .cloned()
        .collect();
    (matched, ok)
}

/// The vacuity pin of a clean precondition verdict: the run checked the area's skill and
/// the agent the precondition is judged against, so its silence ranged over both.
fn assert_skill_and_agent_checked(all: &[String]) {
    assert!(
        common::findings_for(all, "coverage.checked")
            .iter()
            .any(|line| line.contains("skill (1") && line.contains("agent (1")),
        "the skill and the agent are checked before the silence counts: {all:#?}"
    );
}

#[test]
fn a_satisfiable_precondition_draws_no_finding() {
    let root = harness(
        "precondition-clean",
        "paths: [\"infra/**\"]\n",
        Some("tools: Read, Edit, Skill\n"),
    );
    let (all, _) = common::check_harness(&root);
    assert_skill_and_agent_checked(&all);
    assert!(
        all.iter().all(|line| !line.contains("title=precondition.")),
        "{all:#?}"
    );
}

#[test]
fn a_precondition_whose_skill_disables_model_invocation_is_refused() {
    let root = harness(
        "precondition-model-off",
        "disable-model-invocation: true\n",
        None,
    );
    let (refused, ok) = findings(&root, "precondition.admissibility");
    assert_eq!(refused.len(), 1, "{refused:#?}");
    assert!(refused[0].starts_with("::error"), "{refused:#?}");
    assert!(
        refused[0].contains("disable-model-invocation"),
        "{refused:#?}"
    );
    assert!(!ok);
}

#[test]
fn a_precondition_is_refused_where_an_agents_tools_omit_skill() {
    let root = harness("precondition-tools-omit", "", Some("tools: Read, Edit\n"));
    let (refused, ok) = findings(&root, "precondition.admissibility");
    assert_eq!(refused.len(), 1, "{refused:#?}");
    assert!(refused[0].contains("`tools` omit `Skill`"), "{refused:#?}");
    assert!(refused[0].contains("builder"), "{refused:#?}");
    assert!(!ok);

    // An agent that reaches no guarded file tool is never gated, so it owes no `Skill`.
    let read_only = harness(
        "precondition-tools-read-only",
        "",
        Some("tools: Read, Grep\n"),
    );
    let (all, _) = common::check_harness(&read_only);
    assert_skill_and_agent_checked(&all);
    assert!(
        common::findings_for(&all, "precondition.admissibility").is_empty(),
        "{all:#?}"
    );
}

#[test]
fn a_precondition_is_refused_where_an_agents_disallowed_tools_include_skill() {
    let root = harness(
        "precondition-disallowed",
        "",
        Some("disallowedTools: [Skill]\n"),
    );
    let (refused, ok) = findings(&root, "precondition.admissibility");
    assert_eq!(refused.len(), 1, "{refused:#?}");
    assert!(
        refused[0].contains("`disallowedTools` include `Skill`"),
        "{refused:#?}"
    );
    assert!(!ok);
}

#[test]
fn a_precondition_whose_skill_paths_miss_the_area_is_advised() {
    let root = harness("precondition-paths-miss", "paths: [\"docs/**\"]\n", None);
    let (advised, ok) = findings(&root, "precondition.reach");
    assert_eq!(advised.len(), 1, "{advised:#?}");
    assert!(advised[0].starts_with("::warning"), "{advised:#?}");
    assert!(advised[0].contains("infra/**"), "{advised:#?}");
    assert!(ok, "the reach finding is advisory");
}
