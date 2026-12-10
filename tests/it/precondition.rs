//! `temper guard` over a playbook precondition: a file tool call on the area refuses
//! until the tap log shows the area's skill in the call's context — this session, this
//! agent (or the main agent, for a fork), since the context's last compaction.

use std::fs;
use std::path::{Path, PathBuf};

use temper::tap::{TAP_RECORD_VERSION, TapEvent, TapRecord};

use crate::common;

const SKILL: &str = "skill:deploy-guide";
const SESSION: &str = "sess-1";

/// A harness whose `deploy` playbook requires `deploy-guide` before a file tool acts on
/// `infra/**`, with a `reviewer` subagent definition that preloads it and an `auditor`
/// one that does not.
fn harness(label: &str) -> PathBuf {
    let root = common::tmpdir(label);
    let agents = root.join(".claude/agents");
    fs::create_dir_all(&agents).unwrap();
    fs::write(
        agents.join("reviewer.md"),
        "---\nname: reviewer\ndescription: Reviews deploys.\nskills:\n  - deploy-guide\n---\nReview.\n",
    )
    .unwrap();
    fs::write(
        agents.join("auditor.md"),
        "---\nname: auditor\ndescription: Audits deploys.\n---\nAudit.\n",
    )
    .unwrap();
    common::GuardLock::declaring("warn")
        .member("rule", "deploy", ".claude/rules/deploy.md", "abc", "abc")
        .member(
            "agent",
            "reviewer",
            ".claude/agents/reviewer.md",
            "abc",
            "abc",
        )
        .member(
            "agent",
            "auditor",
            ".claude/agents/auditor.md",
            "abc",
            "abc",
        )
        .precondition_area("rule:deploy", &["infra/**"], SKILL)
        .write(&root);
    root
}

/// A record of `event` naming `identity`, fired in `SESSION` by `agent`.
fn record(event: TapEvent, identity: &str, agent: Option<&str>) -> TapRecord {
    TapRecord {
        session: SESSION.to_string(),
        agent: agent.map(str::to_string),
        ..common::tap_record(TAP_RECORD_VERSION, event, identity)
    }
}

/// Seed the tap log under `root` with `records`, in order.
fn seed(root: &Path, records: &[TapRecord]) {
    let lines: String = records
        .iter()
        .map(|record| serde_json::to_string(record).unwrap() + "\n")
        .collect();
    fs::write(root.join(temper::WORKSPACE_DIR).join("tap.jsonl"), lines).unwrap();
}

/// A `PreToolUse` `Write` to `infra/main.tf` in `SESSION`, from `agent` of `agent_type`.
fn write(agent: Option<(&str, &str)>) -> String {
    let mut payload = serde_json::json!({
        "hook_event_name": "PreToolUse",
        "session_id": SESSION,
        "tool_name": "Write",
        "tool_input": { "file_path": "infra/main.tf" },
    });
    if let Some((id, agent_type)) = agent {
        payload["agent_id"] = id.into();
        payload["agent_type"] = agent_type.into();
    }
    payload.to_string()
}

/// A record proving the tap records this session, naming nothing the precondition reads.
fn activity(agent: Option<&str>) -> TapRecord {
    record(TapEvent::ToolUse, "Read", agent)
}

fn assert_refused(root: &Path, payload: &str, why: &str) -> String {
    let (code, stderr) = common::run_guard(root, payload);
    assert_eq!(code, Some(2), "{why}: {stderr}");
    stderr
}

fn assert_admitted(root: &Path, payload: &str, why: &str) {
    let (code, output) = common::run_guard(root, payload);
    assert_eq!(code, Some(0), "{why}: {output}");
    assert!(
        !output.contains("precondition"),
        "an admitted call surfaces nothing: {output}"
    );
}

#[test]
fn a_precondition_refuses_a_file_tool_call_on_its_area_before_the_skill_is_invoked() {
    let root = harness("precondition-refuses");
    seed(&root, &[activity(None)]);
    let stderr = assert_refused(&root, &write(None), "no skill in context refuses");
    assert!(
        stderr.contains(&format!("`{SKILL}`")) && stderr.contains("Skill tool"),
        "the refusal names the skill and the remedy: {stderr}"
    );
    assert!(stderr.contains("`infra/**`"), "and the area glob: {stderr}");

    let (code, output) = common::run_guard(
        &root,
        &serde_json::json!({
            "hook_event_name": "PreToolUse",
            "session_id": SESSION,
            "tool_name": "Write",
            "tool_input": { "file_path": "src/lib.rs" },
        })
        .to_string(),
    );
    assert_eq!(code, Some(0), "a call off the area is not gated: {output}");
}

#[test]
fn a_precondition_admits_the_call_once_the_skill_is_invoked_in_the_same_session_and_agent() {
    let root = harness("precondition-admits");
    seed(
        &root,
        &[
            activity(None),
            record(TapEvent::SkillInvoked, "deploy-guide", None),
        ],
    );
    assert_admitted(&root, &write(None), "the main agent invoked the skill");

    seed(
        &root,
        &[
            TapRecord {
                session: "other".to_string(),
                ..record(TapEvent::SkillInvoked, "deploy-guide", None)
            },
            activity(None),
        ],
    );
    assert_refused(
        &root,
        &write(None),
        "another session's invocation is not evidence",
    );

    seed(
        &root,
        &[
            activity(None),
            record(TapEvent::SkillInvoked, "other-skill", None),
        ],
    );
    assert_refused(
        &root,
        &write(None),
        "another skill's invocation is not evidence",
    );
}

#[test]
fn a_typed_skill_expansion_satisfies_a_precondition() {
    let root = harness("precondition-typed");
    seed(
        &root,
        &[record(TapEvent::UserPromptExpansion, "other-skill", None)],
    );
    assert_refused(&root, &write(None), "another typed command is not evidence");
    seed(
        &root,
        &[record(TapEvent::UserPromptExpansion, "deploy-guide", None)],
    );
    assert_admitted(
        &root,
        &write(None),
        "a typed `/deploy-guide` puts the skill in context",
    );
}

#[test]
fn a_subagent_whose_definition_preloads_the_skill_satisfies_a_precondition() {
    let root = harness("precondition-preload");
    seed(&root, &[activity(Some("a1"))]);
    assert_admitted(
        &root,
        &write(Some(("a1", "reviewer"))),
        "the reviewer's definition preloads the skill",
    );
    assert_refused(
        &root,
        &write(Some(("a2", "auditor"))),
        "the auditor's definition preloads nothing",
    );
}

#[test]
fn a_subagent_does_not_inherit_its_parents_skill_evidence() {
    let root = harness("precondition-subagent");
    seed(
        &root,
        &[record(TapEvent::SkillInvoked, "deploy-guide", None)],
    );
    assert_refused(
        &root,
        &write(Some(("a2", "auditor"))),
        "the parent's invocation is not in a fresh subagent's context",
    );
    seed(
        &root,
        &[
            record(TapEvent::SkillInvoked, "deploy-guide", None),
            record(TapEvent::SkillInvoked, "deploy-guide", Some("a2")),
        ],
    );
    assert_admitted(
        &root,
        &write(Some(("a2", "auditor"))),
        "its own invocation is",
    );
    seed(
        &root,
        &[record(TapEvent::SkillInvoked, "deploy-guide", Some("a3"))],
    );
    assert_refused(
        &root,
        &write(None),
        "nor does the main agent inherit a subagent's",
    );
}

#[test]
fn a_fork_inherits_the_main_agents_skill_evidence() {
    let root = harness("precondition-fork");
    seed(&root, &[activity(None)]);
    assert_refused(
        &root,
        &write(Some(("f1", "fork"))),
        "a fork of a context without the skill lacks it too",
    );
    seed(
        &root,
        &[record(TapEvent::SkillInvoked, "deploy-guide", None)],
    );
    assert_admitted(
        &root,
        &write(Some(("f1", "fork"))),
        "a fork carries its parent's context",
    );
}

#[test]
fn a_compaction_resets_precondition_evidence() {
    let root = harness("precondition-compaction");
    seed(
        &root,
        &[
            record(TapEvent::SkillInvoked, "deploy-guide", None),
            record(TapEvent::Compaction, "auto", None),
        ],
    );
    assert_refused(
        &root,
        &write(None),
        "a compaction drops the skill's evidence",
    );

    seed(
        &root,
        &[
            record(TapEvent::SkillInvoked, "deploy-guide", None),
            record(TapEvent::Compaction, "auto", None),
            record(TapEvent::SkillInvoked, "deploy-guide", None),
        ],
    );
    assert_admitted(&root, &write(None), "an invocation after it restores it");

    seed(
        &root,
        &[
            activity(Some("a1")),
            record(TapEvent::Compaction, "auto", Some("a1")),
        ],
    );
    assert_refused(
        &root,
        &write(Some(("a1", "reviewer"))),
        "a compaction resets a preload too",
    );
}

#[test]
fn a_precondition_with_no_tap_recording_refuses_naming_the_tap() {
    let root = harness("precondition-no-tap");
    let stderr = assert_refused(&root, &write(None), "no log at all refuses");
    assert!(
        stderr.contains("tap") && stderr.contains("not recording"),
        "the refusal names the tap, not a missing invocation: {stderr}"
    );
    assert!(
        !stderr.contains("has not entered this context"),
        "and never claims the skill was not invoked: {stderr}"
    );

    seed(
        &root,
        &[TapRecord {
            session: "other".to_string(),
            ..activity(None)
        }],
    );
    let stderr = assert_refused(
        &root,
        &write(None),
        "only another session's records refuses",
    );
    assert!(stderr.contains("not recording"), "naming the tap: {stderr}");
}

#[test]
fn an_area_row_naming_no_precondition_is_refused() {
    let root = harness("precondition-area-no-skill");
    let lock = root.join(temper::WORKSPACE_DIR).join(temper::LOCK_FILENAME);
    let text = fs::read_to_string(&lock).unwrap();
    assert!(
        temper::drift::parse_declarations(&lock, &text).is_ok(),
        "the fixture lock reads before the row is added"
    );
    let text = format!(
        "{text}\n[[declaration.area]]\nrule = \"rule:x\"\npaths = [\"x/**\"]\nmode = \"refuse\"\n"
    );
    assert!(temper::drift::parse_declarations(&lock, &text).is_err());
}
