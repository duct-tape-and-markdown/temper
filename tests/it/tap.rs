//! `temper tap` — the advisory telemetry recorder and its versioned JSONL
//! event record. The tap reads a hook payload from stdin and appends one
//! machine-written record (identity + minimal discriminant, never prose) to the
//! per-machine, uncommitted log; the record round-trips, appends interleave
//! without rewriting the file, and an older-version record reads tolerated.

use std::io::Write;
use std::process::Command;

use temper::tap::{self, LogReadout, TAP_RECORD_VERSION, TapEvent, TapRecord};

use crate::common;

const BIN: &str = env!("CARGO_BIN_EXE_temper");

/// Drive `temper tap <root>` with `payload` on stdin, returning the process exit
/// success and the log's readout under `<root>/.temper`.
fn tap(root: &std::path::Path, payload: &str) -> (bool, LogReadout) {
    let mut child = Command::new(BIN)
        .arg("tap")
        .arg(root)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    let ok = child.wait_with_output().unwrap().status.success();
    let readout = tap::read_log(&temper::bytes::Bytes::new(), &root.join(".temper")).unwrap();
    (ok, readout)
}

#[test]
fn tap_appends_one_record_carrying_identity_and_discriminant_and_no_prose() {
    // A sample `InstructionsLoaded` payload carries the loaded file's path, the
    // load reason, the session id — and the file's whole `content`, prose the
    // record must never capture. The tap appends exactly one record naming the
    // identity + discriminant, exits zero, and the log carries none of the prose.
    let root = common::tmpdir("tap-record");
    let content = "SECRET PROSE THAT MUST NEVER BE RECORDED";
    let payload = format!(
        "{{\"session_id\":\"sess-1\",\"hook_event_name\":\"InstructionsLoaded\",\
         \"file_path\":\".claude/rules/rust.md\",\"load_reason\":\"session_start\",\
         \"content\":\"{content}\"}}"
    );

    let (ok, readout) = tap(&root, &payload);
    assert!(ok, "a tap is advisory and always exits zero");
    assert_eq!(readout.records.len(), 1, "one payload appends one record");
    assert_eq!(readout.older_version, 0, "the current tap wrote it");

    let record = &readout.records[0];
    assert_eq!(record.version, TAP_RECORD_VERSION);
    assert_eq!(record.session, "sess-1");
    assert_eq!(record.event, TapEvent::InstructionsLoaded);
    assert_eq!(record.identity, ".claude/rules/rust.md");
    assert_eq!(record.reason.as_deref(), Some("session_start"));

    // No prose reaches the log — the raw bytes carry neither the file content nor
    // any prose field name.
    let raw = std::fs::read_to_string(root.join(".temper").join("tap.jsonl")).unwrap();
    assert!(!raw.contains(content), "the file's prose is never recorded");
    assert!(!raw.contains("content"), "no prose field is recorded");
}

#[test]
fn tap_extracts_each_lifecycle_event() {
    // Each recognized lifecycle event names its own identity: a skill invocation
    // rides `PostToolUse` (tool_name="Skill", skill under tool_input), a plain
    // tool use names the tool, a command expansion names the command — none
    // capturing the payload's prose (tool_response, expanded_prompt).
    let root = common::tmpdir("tap-events");

    let skill = "{\"session_id\":\"s\",\"hook_event_name\":\"PostToolUse\",\
         \"tool_name\":\"Skill\",\"tool_input\":{\"skill\":\"capture-friction\"},\
         \"tool_response\":\"OUTPUT PROSE\"}";
    let (_, readout) = tap(&root, skill);
    assert_eq!(readout.records[0].event, TapEvent::SkillInvoked);
    assert_eq!(readout.records[0].identity, "capture-friction");

    let tool = "{\"session_id\":\"s\",\"hook_event_name\":\"PostToolUse\",\
         \"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"ls\"},\
         \"tool_response\":\"OUTPUT PROSE\"}";
    let (_, readout) = tap(&root, tool);
    assert_eq!(readout.records[1].event, TapEvent::ToolUse);
    assert_eq!(readout.records[1].identity, "Bash");

    let expand = "{\"session_id\":\"s\",\"hook_event_name\":\"UserPromptExpansion\",\
         \"command_name\":\"grilling\",\"expanded_prompt\":\"PROMPT PROSE\"}";
    let (_, readout) = tap(&root, expand);
    assert_eq!(readout.records[2].event, TapEvent::UserPromptExpansion);
    assert_eq!(readout.records[2].identity, "grilling");

    let raw = std::fs::read_to_string(root.join(".temper").join("tap.jsonl")).unwrap();
    assert!(
        !raw.contains("PROSE"),
        "no prose from any event reaches the log"
    );
}

#[test]
fn a_subagent_s_tap_record_carries_its_agent_id() {
    // A subagent's calls carry the parent's session id plus their own agent id; a fork
    // is one more subagent (`agent_type: "fork"`). The record keeps the id so a reader
    // can scope evidence to the context that produced it, and never the agent type.
    let root = common::tmpdir("tap-agent-id");
    for (agent, agent_type) in [("agent-7", "Explore"), ("agent-fork", "fork")] {
        let payload = format!(
            "{{\"session_id\":\"parent\",\"agent_id\":\"{agent}\",\
             \"agent_type\":\"{agent_type}\",\"hook_event_name\":\"PostToolUse\",\
             \"tool_name\":\"Skill\",\"tool_input\":{{\"skill\":\"harness-map\"}}}}"
        );
        let (ok, _) = tap(&root, &payload);
        assert!(ok);
    }
    let readout = tap::read_log(&temper::bytes::Bytes::new(), &root.join(".temper")).unwrap();
    let agents: Vec<_> = readout
        .records
        .iter()
        .map(|record| (record.session.as_str(), record.agent.as_deref()))
        .collect();
    assert_eq!(
        agents,
        [("parent", Some("agent-7")), ("parent", Some("agent-fork"))]
    );
    let raw = std::fs::read_to_string(root.join(".temper").join("tap.jsonl")).unwrap();
    assert!(!raw.contains("Explore"), "the agent type is not recorded");
}

#[test]
fn a_main_agent_s_tap_record_carries_no_agent_id() {
    // The main agent's payloads carry no `agent_id`, so its record carries none — and
    // writes no `agent` key at all, so its line reads as an older tap's did.
    let root = common::tmpdir("tap-main-agent");
    let payload = "{\"session_id\":\"s\",\"hook_event_name\":\"PostToolUse\",\
         \"tool_name\":\"Skill\",\"tool_input\":{\"skill\":\"harness-map\"}}";
    let (ok, readout) = tap(&root, payload);
    assert!(ok);
    assert_eq!(readout.records.len(), 1);
    assert_eq!(readout.records[0].agent, None);
    let raw = std::fs::read_to_string(root.join(".temper").join("tap.jsonl")).unwrap();
    assert!(!raw.contains("\"agent\""), "no agent key is written: {raw}");
}

#[test]
fn a_compaction_is_recorded_as_its_own_tap_event() {
    // A completed compaction fires `PostCompact`; the tap records it as its own event,
    // identified by its trigger, and never the summary prose the payload carries.
    let root = common::tmpdir("tap-compaction");
    let payload = "{\"session_id\":\"s\",\"hook_event_name\":\"PostCompact\",\
         \"trigger\":\"auto\",\"compact_summary\":\"SUMMARY PROSE\"}";
    let (ok, readout) = tap(&root, payload);
    assert!(ok);
    assert_eq!(readout.records.len(), 1);
    let record = &readout.records[0];
    assert_eq!(record.event, TapEvent::Compaction);
    assert_eq!(record.identity, "auto");
    assert_eq!(record.session, "s");
    let raw = std::fs::read_to_string(root.join(".temper").join("tap.jsonl")).unwrap();
    assert!(
        !raw.contains("PROSE"),
        "the summary is never recorded: {raw}"
    );
    assert!(raw.contains("\"event\":\"compaction\""), "{raw}");
}

#[test]
fn an_unrecognized_payload_records_nothing_and_exits_zero() {
    // A payload naming no recognized event, and one that is not even JSON, both
    // record nothing — advisory, so an unrecognized input is inert, never a fail.
    let root = common::tmpdir("tap-noop");

    let (ok, readout) = tap(
        &root,
        "{\"session_id\":\"s\",\"hook_event_name\":\"Stop\",\"last_assistant_message\":\"hi\"}",
    );
    assert!(ok);
    assert_eq!(
        readout.records.len(),
        0,
        "an unrecognized event records nothing"
    );

    let (ok, readout) = tap(&root, "not json at all");
    assert!(ok, "a non-JSON payload never gates");
    assert_eq!(readout.records.len(), 0);
}

#[test]
fn a_record_round_trips_through_append_and_read() {
    // The record the writer serializes reads back with its fields populated by
    // `append` (ts is set by append, identity may be relativized).
    let root = common::tmpdir("tap-roundtrip");
    let workspace = root.join(".temper");
    std::fs::create_dir_all(&workspace).unwrap();

    let record = common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "verify");
    tap::append(&workspace, &record).unwrap();

    let readout = tap::read_log(&temper::bytes::Bytes::new(), &workspace).unwrap();
    assert_eq!(readout.records.len(), 1, "one append produces one record");
    assert_eq!(readout.older_version, 0, "the current tap wrote it");

    let read_record = &readout.records[0];
    assert_eq!(read_record.version, TAP_RECORD_VERSION);
    assert_eq!(read_record.session, "sess");
    assert_eq!(read_record.event, TapEvent::SkillInvoked);
    assert_eq!(read_record.identity, "verify");
    assert!(!read_record.ts.is_empty(), "ts is populated by append");
    assert_eq!(read_record.reason, None);
    assert_eq!(read_record.raw_path, None);
}

#[test]
fn an_instructions_loaded_identity_relativizes_against_the_checkout_root() {
    // The v2 contract: `append` rewrites an absolute InstructionsLoaded path
    // under the checkout root to the repo-relative id, keeping the absolute
    // original in `raw_path` — the worktree-collapse half of the schema bump.
    let root = common::tmpdir("tap-relativize");
    let workspace = root.join(".temper");
    std::fs::create_dir_all(&workspace).unwrap();

    let absolute = root.join(".claude").join("rules").join("rust.md");
    let record = TapRecord {
        reason: Some("session_start".to_string()),
        raw_path: Some(absolute.to_string_lossy().into_owned()),
        ..common::tap_record(
            TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            &absolute.to_string_lossy(),
        )
    };
    tap::append(&workspace, &record).unwrap();

    let readout = tap::read_log(&temper::bytes::Bytes::new(), &workspace).unwrap();
    let read_record = &readout.records[0];
    assert_eq!(
        std::path::Path::new(&read_record.identity),
        std::path::Path::new(".claude/rules/rust.md"),
        "identity is the repo-relative id, not the absolute path"
    );
    assert_eq!(
        read_record.raw_path.as_deref(),
        Some(absolute.to_string_lossy().as_ref()),
        "the raw absolute path survives in raw_path"
    );
}

/// Drive `temper tap .` from `root` as the emitted hook does (`cd
/// $CLAUDE_PROJECT_DIR && temper tap .`), returning the log's readout.
fn tap_relative(root: &std::path::Path, payload: &str) -> LogReadout {
    let mut child = Command::new(BIN)
        .arg("tap")
        .arg(".")
        .current_dir(root)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    assert!(child.wait_with_output().unwrap().status.success());
    tap::read_log(&temper::bytes::Bytes::new(), &root.join(".temper")).unwrap()
}

#[test]
fn a_tap_given_a_relative_root_records_an_instructions_loaded_identity_relative_to_the_project_root()
 {
    // The payload's path is absolute, as Claude Code sends it; the root arrives as
    // `.`. The run root resolves canonically, so the absolute path strips.
    let root = std::fs::canonicalize(common::tmpdir("tap-relative-root")).unwrap();
    std::fs::create_dir_all(root.join(".temper")).unwrap();
    let rule = root.join(".claude").join("rules").join("rust.md");
    let outside = root.parent().unwrap().join("elsewhere").join("CLAUDE.md");
    for file in [&rule, &outside] {
        let payload = serde_json::json!({
            "session_id": "s",
            "hook_event_name": "InstructionsLoaded",
            "file_path": file,
            "load_reason": "session_start",
        })
        .to_string();
        tap_relative(&root, &payload);
    }
    let readout = tap::read_log(&temper::bytes::Bytes::new(), &root.join(".temper")).unwrap();
    assert_eq!(
        std::path::Path::new(&readout.records[0].identity),
        std::path::Path::new(".claude/rules/rust.md"),
        "identity is relative to the project root, not absolute"
    );
    assert_eq!(
        std::path::Path::new(&readout.records[1].identity),
        outside.as_path(),
        "a path outside the root stays absolute"
    );
}

#[test]
fn a_tap_given_a_relative_root_relativizes_the_trigger_path_and_the_parent_path() {
    let root = std::fs::canonicalize(common::tmpdir("tap-relative-trigger")).unwrap();
    std::fs::create_dir_all(root.join(".temper")).unwrap();
    let rule = root.join(".claude").join("rules").join("rust.md");
    let trigger = root.join("src").join("tap.rs");
    let memory = root.join("CLAUDE.md");
    let parent = root.join("docs").join("ledger.md");
    tap_relative(
        &root,
        &serde_json::json!({
            "session_id": "s",
            "hook_event_name": "InstructionsLoaded",
            "file_path": rule,
            "load_reason": "path_glob_match",
            "trigger_file_path": trigger,
        })
        .to_string(),
    );
    let readout = tap_relative(
        &root,
        &serde_json::json!({
            "session_id": "s",
            "hook_event_name": "InstructionsLoaded",
            "file_path": memory,
            "load_reason": "include",
            "parent_file_path": parent,
        })
        .to_string(),
    );
    assert_eq!(
        readout.records[0]
            .trigger_path
            .as_deref()
            .map(std::path::Path::new),
        Some(std::path::Path::new("src/tap.rs")),
    );
    assert_eq!(
        std::path::Path::new(&readout.records[1].identity),
        std::path::Path::new("CLAUDE.md"),
    );
    assert_eq!(
        readout.records[1]
            .parent_path
            .as_deref()
            .map(std::path::Path::new),
        Some(std::path::Path::new("docs/ledger.md")),
    );
}

#[test]
fn a_lazy_load_records_its_trigger_path_and_an_included_load_its_parent() {
    // 0062: a lazy load names the path whose match pulled the rule in, an `include`
    // load the file that pulled it. Both are paths, so both relativize exactly as the
    // identity does — they are the paths the lock's members are joined by at read time.
    let root = common::tmpdir("tap-trigger");
    let workspace = root.join(".temper");
    std::fs::create_dir_all(&workspace).unwrap();

    let rule = root.join(".claude").join("rules").join("rust.md");
    let trigger = root.join("src").join("tap.rs");
    let payload = format!(
        "{{\"session_id\":\"s\",\"hook_event_name\":\"InstructionsLoaded\",\
         \"file_path\":\"{rule}\",\"load_reason\":\"path_glob_match\",\
         \"trigger_file_path\":\"{trigger}\",\"globs\":[\"src/**\"],\
         \"memory_type\":\"project\",\"content\":\"RULE PROSE\"}}",
        rule = rule.display(),
        trigger = trigger.display(),
    );
    let (ok, readout) = tap(&root, &payload);
    assert!(ok);
    let lazy = &readout.records[0];
    assert_eq!(lazy.reason.as_deref(), Some("path_glob_match"));
    assert_eq!(
        lazy.trigger_path.as_deref().map(std::path::Path::new),
        Some(std::path::Path::new("src/tap.rs")),
        "the trigger path is relativized like the identity"
    );
    assert_eq!(lazy.parent_path, None, "a lazy load has no including file");

    let memory = root.join("CLAUDE.md");
    let parent = root.join("docs").join("ledger.md");
    let payload = format!(
        "{{\"session_id\":\"s\",\"hook_event_name\":\"InstructionsLoaded\",\
         \"file_path\":\"{memory}\",\"load_reason\":\"include\",\
         \"parent_file_path\":\"{parent}\",\"content\":\"MEMORY PROSE\"}}",
        memory = memory.display(),
        parent = parent.display(),
    );
    let (ok, readout) = tap(&root, &payload);
    assert!(ok);
    let included = &readout.records[1];
    assert_eq!(included.reason.as_deref(), Some("include"));
    assert_eq!(
        included.parent_path.as_deref().map(std::path::Path::new),
        Some(std::path::Path::new("docs/ledger.md")),
        "the including file is relativized like the identity"
    );
    assert_eq!(
        included.trigger_path, None,
        "an included load has no trigger path"
    );

    // The rejected payload fields never reach the log, prose and non-prose alike.
    let raw = std::fs::read_to_string(workspace.join("tap.jsonl")).unwrap();
    assert!(!raw.contains("PROSE"), "no prose reaches the log");
    assert!(!raw.contains("globs"), "0062 rejects globs");
    assert!(!raw.contains("memory_type"), "0062 rejects memory_type");
}

#[test]
fn two_appends_interleave_as_two_lines_without_rewriting() {
    // An append is a single record: the second append never rewrites the file, so
    // both records survive as two lines — the parallel-safe interleave.
    let root = common::tmpdir("tap-append");
    let workspace = root.join(".temper");
    std::fs::create_dir_all(&workspace).unwrap();

    let first = TapRecord {
        session: "a".to_string(),
        ..common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "Read")
    };
    let second = TapRecord {
        session: "b".to_string(),
        identity: "Write".to_string(),
        ..first.clone()
    };
    tap::append(&workspace, &first).unwrap();
    tap::append(&workspace, &second).unwrap();

    let raw = std::fs::read_to_string(workspace.join("tap.jsonl")).unwrap();
    assert_eq!(raw.lines().count(), 2, "two appends produce two lines");

    let readout = tap::read_log(&temper::bytes::Bytes::new(), &workspace).unwrap();
    assert_eq!(readout.records.len(), 2);
    assert_eq!(readout.records[0].session, "a");
    assert_eq!(readout.records[0].identity, "Read");
    assert!(!readout.records[0].ts.is_empty());
    assert_eq!(readout.records[1].session, "b");
    assert_eq!(readout.records[1].identity, "Write");
    assert!(!readout.records[1].ts.is_empty());
}

#[test]
fn an_older_version_record_reads_tolerated_and_counted() {
    // A record an older `TAP_RECORD_VERSION` wrote deserializes tolerated: it is
    // read into the readout and counted, never silently skipped and never a hard
    // error. Written by hand to stand for a prior tap's output.
    let root = common::tmpdir("tap-skew");
    let workspace = root.join(".temper");
    std::fs::create_dir_all(&workspace).unwrap();

    let current = TapRecord {
        session: "now".to_string(),
        ..common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "Read")
    };
    // A line an older tap wrote: version 0, otherwise the current schema.
    let older = "{\"version\":0,\"session\":\"then\",\"event\":\"tool_use\",\"identity\":\"Grep\"}";
    let log = workspace.join("tap.jsonl");
    std::fs::write(
        &log,
        format!("{older}\n{}\n", serde_json::to_string(&current).unwrap()),
    )
    .unwrap();

    let readout = tap::read_log(&temper::bytes::Bytes::new(), &workspace).unwrap();
    assert_eq!(
        readout.records.len(),
        2,
        "the older record is read, not skipped"
    );
    assert_eq!(
        readout.older_version, 1,
        "the older record is counted out loud"
    );
    assert_eq!(readout.records[0].version, 0);
    assert_eq!(readout.records[0].identity, "Grep");
    assert_eq!(readout.records[1], current);
}

#[test]
fn a_current_version_record_without_the_trigger_paths_reads_clean() {
    // 0062's two paths are optional columns, not a schema bump: a current-version
    // record written before they existed — a tool use, which never carries either —
    // reads as a full record, neither counted older nor read as corruption.
    let root = common::tmpdir("tap-no-trigger");
    let workspace = root.join(".temper");
    std::fs::create_dir_all(&workspace).unwrap();

    let line = format!(
        "{{\"version\":{TAP_RECORD_VERSION},\"session\":\"s\",\"event\":\"tool_use\",\
         \"identity\":\"Grep\",\"ts\":\"2026-09-24T00:00:00.000000Z\"}}"
    );
    std::fs::write(workspace.join("tap.jsonl"), format!("{line}\n")).unwrap();

    let readout = tap::read_log(&temper::bytes::Bytes::new(), &workspace).unwrap();
    assert_eq!(readout.records.len(), 1, "the record reads, not rejected");
    assert_eq!(readout.older_version, 0, "it is a current-version record");
    assert_eq!(readout.records[0].identity, "Grep");
    assert_eq!(readout.records[0].trigger_path, None);
    assert_eq!(readout.records[0].parent_path, None);
}

#[test]
fn log_path_resolves_linked_worktree_to_primary_checkout() {
    // A workspace inside a linked worktree (where .git is a file pointing to the
    // admin directory with relative paths) resolves to the primary checkout's
    // .temper/tap.jsonl instead of the worktree's. This ensures telemetry persists
    // across worktree deletion. Uses a real `git worktree add` to ensure the fixture
    // matches git's actual layout with relative commondir and gitdir paths.
    let tmpdir = common::tmpdir("tap-worktree");
    let primary = tmpdir.join("primary");
    std::fs::create_dir_all(&primary).unwrap();

    // Initialize primary as a git repo
    Command::new("git")
        .arg("init")
        .arg("--initial-branch=main")
        .current_dir(&primary)
        .output()
        .expect("git init failed");

    let worktree = tmpdir.join("worktree");

    // Create a linked worktree using git worktree add, which will write relative
    // paths in the .git file and commondir file (the real git layout).
    Command::new("git")
        .arg("worktree")
        .arg("add")
        .arg(&worktree)
        .current_dir(&primary)
        .output()
        .expect("git worktree add failed");

    // Now append a record using the worktree's workspace and verify it lands in the
    // primary checkout's .temper/tap.jsonl.
    let worktree_workspace = worktree.join(".temper");
    let record = common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "TestTool");
    tap::append(&worktree_workspace, &record).unwrap();

    // The record should be in the primary checkout's log, not the worktree's.
    let primary_log = primary.join(".temper").join("tap.jsonl");
    assert!(
        primary_log.exists(),
        "log should be in primary checkout at {:?}",
        primary_log
    );

    let worktree_log = worktree.join(".temper").join("tap.jsonl");
    assert!(
        !worktree_log.exists(),
        "log should not be in worktree at {:?}",
        worktree_log
    );

    // Reading the log from the worktree workspace should read from the primary.
    let readout = tap::read_log(&temper::bytes::Bytes::new(), &worktree_workspace).unwrap();
    assert_eq!(
        readout.records.len(),
        1,
        "the record was appended to the primary checkout's log"
    );
    assert_eq!(readout.records[0].identity, "TestTool");

    // A `ToolUse` record carries no path, so it never exercises the rewrite. An
    // `InstructionsLoaded` append from the same worktree relativizes against the root
    // the tap ran from — the worktree — not the primary checkout the log homes in:
    // the loaded file lives under the worktree, so the primary root strips nothing and
    // an absolute identity would read as a member of its own, one per worktree.
    let loaded = worktree.join(".claude").join("rules").join("rust.md");
    let instructions = TapRecord {
        reason: Some("session_start".to_string()),
        raw_path: Some(loaded.to_string_lossy().into_owned()),
        ..common::tap_record(
            TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            &loaded.to_string_lossy(),
        )
    };
    tap::append(&worktree_workspace, &instructions).unwrap();

    let readout = tap::read_log(&temper::bytes::Bytes::new(), &worktree_workspace).unwrap();
    assert_eq!(
        readout.records.len(),
        2,
        "both records home in the primary log"
    );
    let read_record = &readout.records[1];
    assert_eq!(
        std::path::Path::new(&read_record.identity),
        std::path::Path::new(".claude/rules/rust.md"),
        "the identity is the same repo-relative id a primary-checkout append records"
    );
    assert_eq!(
        read_record.raw_path.as_deref(),
        Some(loaded.to_string_lossy().as_ref()),
        "the absolute original survives in raw_path"
    );
}

#[test]
fn log_path_unchanged_for_primary_checkout_with_git_directory() {
    // A primary checkout (where .git is a directory, not a file) resolves to its
    // own workspace unchanged — no linked-worktree chain to follow.
    let primary = common::tmpdir("tap-primary-git-dir");
    let primary_git = primary.join(".git");
    std::fs::create_dir_all(&primary_git).unwrap();

    let workspace = primary.join(".temper");
    let record = common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "Tool");
    tap::append(&workspace, &record).unwrap();

    let log = workspace.join("tap.jsonl");
    assert!(log.exists(), "log should be at the workspace path");
    let readout = tap::read_log(&temper::bytes::Bytes::new(), &workspace).unwrap();
    assert_eq!(readout.records.len(), 1);
    assert_eq!(readout.records[0].identity, "Tool");
}

#[test]
fn log_path_unchanged_for_non_git_directory() {
    // A non-git workspace (no .git file or directory) resolves to its own
    // workspace unchanged — no resolution needed.
    let root = common::tmpdir("tap-non-git");
    let workspace = root.join(".temper");

    let record = common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "Tool");
    tap::append(&workspace, &record).unwrap();

    let log = workspace.join("tap.jsonl");
    assert!(log.exists(), "log should be at the workspace path");
    let readout = tap::read_log(&temper::bytes::Bytes::new(), &workspace).unwrap();
    assert_eq!(readout.records.len(), 1);
    assert_eq!(readout.records[0].identity, "Tool");
}

/// A program whose only hook content is the tap a telemetry requirement synthesizes —
/// no authored hook member brings the hook kind for the tap row to resolve against.
const TAP_ONLY_PROGRAM: &str = r#"
import { harness, telemetry } from "@dtmd/temper";


const program = harness({
  members: [],
  require: {
    "skill-fires": { prose: "the skill fires", verifier: telemetry(["SkillInvoked"]) },
  },
});

export default program;
"#;

#[test]
fn a_program_whose_only_hook_content_is_a_telemetry_tap_emits() {
    let (harness, into) = common::wire_sdk_harness("tap-only-hook-content", TAP_ONLY_PROGRAM);
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect("the synthesized tap row brings the hook kind, so emit resolves it");

    let declarations = temper::drift::read_declarations(&into).unwrap();
    assert!(
        declarations.kinds.iter().any(|row| row.name == "hook"),
        "the lock carries the hook kind's fact row: {:?}",
        declarations
            .kinds
            .iter()
            .map(|row| &row.name)
            .collect::<Vec<_>>()
    );
    let settings = std::fs::read_to_string(harness.join(".claude").join("settings.json")).unwrap();
    assert!(
        settings.contains("PostToolUse") && settings.contains(" tap"),
        "the tap's registration reaches the manifest: {settings}"
    );
}

#[test]
fn a_synthesized_tap_handler_registers_without_async() {
    // An async hook is not awaited, so it races the next tool call and loses its record
    // when the session exits: every tap handler emit projects runs synchronously.
    let (harness, into) = common::wire_sdk_harness("tap-sync", TAP_ONLY_PROGRAM);
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default()).unwrap();
    let settings: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(harness.join(".claude").join("settings.json")).unwrap(),
    )
    .unwrap();
    let handlers: Vec<&serde_json::Value> = settings["hooks"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|groups| groups.as_array().unwrap())
        .flat_map(|group| group["hooks"].as_array().unwrap())
        .filter(|handler| {
            handler["command"]
                .as_str()
                .is_some_and(|command| command.contains(" tap"))
        })
        .collect();
    assert!(!handlers.is_empty(), "the tap registers: {settings}");
    for handler in handlers {
        assert!(
            handler.get("async").is_none() && handler.get("asyncRewake").is_none(),
            "a tap handler runs synchronously: {handler}"
        );
    }
}

#[test]
fn a_reader_relativizes_an_absolute_in_tree_load_against_the_project_root() {
    // An older tap wrote in-tree loads absolute; the reader relativizes them against the
    // project root so they join, and leaves a path outside the root absolute.
    let root = common::tmpdir("tap-read-relativize");
    let in_tree = root.join(".claude").join("rules").join("rust.md");
    let mut records = vec![
        common::tap_record(
            TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            &in_tree.to_string_lossy(),
        ),
        common::tap_record(
            TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            "/home/someone/.claude/CLAUDE.md",
        ),
    ];
    tap::relativize_against(&mut records, &root);
    assert_eq!(
        std::path::Path::new(&records[0].identity),
        std::path::Path::new(".claude/rules/rust.md"),
        "the in-tree load reads repo-relative"
    );
    assert_eq!(
        records[1].identity, "/home/someone/.claude/CLAUDE.md",
        "the off-root load stays absolute"
    );
}

#[test]
fn a_tap_record_appended_in_a_linked_worktree_reads_as_the_linked_worktrees_population() {
    // The population is judged at append, where the log's home is: a record a session
    // in a linked worktree writes is placed in the linked worktrees' population, one the
    // primary checkout writes in the primary's — both landing in the primary's one log.
    // A `ToolUse` record carries no path, so only the stamped discriminant can place it.
    let tmpdir = common::tmpdir("tap-population");
    let primary = tmpdir.join("primary");
    std::fs::create_dir_all(&primary).unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(args)
            .current_dir(&primary)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["init", "--initial-branch=main"]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "--allow-empty",
        "-m",
        "root",
    ]);
    let worktree = tmpdir.join("worktree");
    git(&["worktree", "add", "-b", "wt", worktree.to_str().unwrap()]);

    let record = common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "Read");
    tap::append(&primary.join(".temper"), &record).unwrap();
    tap::append(&worktree.join(".temper"), &record).unwrap();

    let readout = tap::read_log(&temper::bytes::Bytes::new(), &primary.join(".temper")).unwrap();
    let populations: Vec<_> = readout.records.iter().map(|r| r.population).collect();
    assert_eq!(
        populations,
        vec![
            Some(tap::Population::Primary),
            Some(tap::Population::LinkedWorktree)
        ],
        "each append is stamped with the population it ran in"
    );
    let raw = std::fs::read_to_string(primary.join(".temper").join("tap.jsonl")).unwrap();
    assert!(
        !raw.contains(worktree.to_str().unwrap()),
        "the discriminant is never a path: {raw}"
    );
}
