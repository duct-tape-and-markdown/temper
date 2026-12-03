//! `temper deliver` — the shell-touch delivery of path rules a search reached but the
//! runtime did not load, held per session and agent, cleared by a compaction.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::common;

const BIN: &str = env!("CARGO_BIN_EXE_temper");

const RUST_RULE_BODY: &str = "# Rust conventions\n\nNo unwrap on real code paths.\n";

/// A project with one path rule over `src/**/*.rs`, one unscoped rule, and a source
/// file in the rule's area, plus its own temp directory for the held set.
struct Project {
    root: PathBuf,
    temp: PathBuf,
}

impl Project {
    fn new(label: &str) -> Self {
        let root = common::tmpdir(label);
        common::write_sibling(
            &root,
            ".claude/rules/rust.md",
            &format!("---\npaths:\n  - \"src/**/*.rs\"\n---\n{RUST_RULE_BODY}"),
        );
        common::write_sibling(
            &root,
            ".claude/rules/collaboration.md",
            "# Collaboration\n\nAlways loaded.\n",
        );
        common::write_sibling(&root, "src/lib.rs", "pub fn f() {}\n");
        let temp = common::tmpdir(&format!("{label}-temp"));
        Self { root, temp }
    }

    /// Run `temper deliver` over `payload`, returning whether it exited zero and the
    /// `additionalContext` it attached, if any.
    fn deliver(&self, payload: &str) -> (bool, Option<String>) {
        let mut child = Command::new(BIN)
            .arg("deliver")
            .arg(&self.root)
            .env("TMPDIR", &self.temp)
            .env("TMP", &self.temp)
            .env("TEMP", &self.temp)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(payload.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        let context = (!stdout.trim().is_empty()).then(|| {
            let value: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap();
            assert_eq!(value["hookSpecificOutput"]["hookEventName"], "PostToolUse");
            value["hookSpecificOutput"]["additionalContext"]
                .as_str()
                .unwrap()
                .to_string()
        });
        (output.status.success(), context)
    }

    /// A `Grep` call's `PostToolUse` payload searching `path`, fired in `agent`.
    fn grep(&self, path: &str, agent: Option<&str>) -> String {
        let mut value = serde_json::json!({
            "session_id": "sess-deliver",
            "hook_event_name": "PostToolUse",
            "cwd": self.root,
            "tool_name": "Grep",
            "tool_input": { "pattern": "fn", "path": path },
            "tool_response": {},
        });
        if let Some(agent) = agent {
            value["agent_id"] = agent.into();
        }
        value.to_string()
    }

    /// A `Bash` call's `PostToolUse` payload running `command` in the main agent.
    fn bash(&self, command: &str) -> String {
        serde_json::json!({
            "session_id": "sess-deliver",
            "hook_event_name": "PostToolUse",
            "cwd": self.root,
            "tool_name": "Bash",
            "tool_input": { "command": command },
            "tool_response": {},
        })
        .to_string()
    }

    /// An `InstructionsLoaded` payload loading `rel` in the main agent.
    fn loaded(&self, rel: &str) -> String {
        serde_json::json!({
            "session_id": "sess-deliver",
            "hook_event_name": "InstructionsLoaded",
            "file_path": self.root.join(rel),
            "load_reason": "path_glob_match",
        })
        .to_string()
    }
}

fn compacted() -> String {
    serde_json::json!({
        "session_id": "sess-deliver",
        "hook_event_name": "PostCompact",
        "trigger": "auto",
        "compact_summary": "",
    })
    .to_string()
}

fn assert_attaches_rust_rule(context: Option<&str>) -> &str {
    let context = context.expect("the touched rule attaches");
    assert!(
        context.contains(RUST_RULE_BODY),
        "the rule's body attaches: {context}"
    );
    context
}

#[test]
fn a_grep_call_whose_path_lies_in_a_rule_s_area_attaches_that_rule_s_body() {
    let project = Project::new("deliver-grep-file");
    let (ok, context) = project.deliver(&project.grep("src/lib.rs", None));
    assert!(ok);
    let context = assert_attaches_rust_rule(context.as_deref());
    assert!(
        !context.contains("Always loaded."),
        "a rule with no paths is never delivered"
    );

    // A directory inside the glob's literal base is a touch too.
    let other = Project::new("deliver-grep-dir");
    let (ok, context) = other.deliver(&other.grep("src", None));
    assert!(ok);
    assert_attaches_rust_rule(context.as_deref());
}

#[test]
fn the_attached_rule_carries_no_frontmatter_under_a_line_naming_the_rule_and_its_touching_path() {
    let project = Project::new("deliver-shape");
    let (ok, context) = project.deliver(&project.grep("src/lib.rs", None));
    assert!(ok);
    let context = assert_attaches_rust_rule(context.as_deref());
    let (line, body) = context.split_once('\n').unwrap();
    assert!(line.contains(".claude/rules/rust.md"), "{line}");
    assert!(line.contains("src/lib.rs"), "{line}");
    assert_eq!(body, RUST_RULE_BODY);
    assert!(!context.contains("paths:"), "no frontmatter attaches");
    assert!(
        !context.contains("---"),
        "no frontmatter delimiter attaches"
    );
}

#[test]
fn a_rule_the_runtime_loaded_in_the_session_is_not_attached_on_a_later_touch() {
    let project = Project::new("deliver-runtime-held");
    let (ok, context) = project.deliver(&project.loaded(".claude/rules/rust.md"));
    assert!(ok);
    assert_eq!(context, None, "a load attaches nothing");
    let (ok, context) = project.deliver(&project.grep("src/lib.rs", None));
    assert!(ok);
    assert_eq!(context, None, "a rule the runtime loaded is held");
}

#[test]
fn a_rule_the_delivery_attached_is_not_attached_again_in_the_same_agent_context() {
    let project = Project::new("deliver-self-held");
    let (ok, first) = project.deliver(&project.grep("src/lib.rs", None));
    assert!(ok);
    assert_attaches_rust_rule(first.as_deref());
    let (ok, second) = project.deliver(&project.grep("src/lib.rs", None));
    assert!(ok);
    assert_eq!(second, None, "the context already holds what it was given");
}

#[test]
fn a_subagent_touching_a_rule_its_main_agent_holds_gets_the_rule_attached() {
    let project = Project::new("deliver-subagent");
    project.deliver(&project.loaded(".claude/rules/rust.md"));
    let (ok, main) = project.deliver(&project.grep("src/lib.rs", None));
    assert!(ok);
    assert_eq!(main, None, "the main agent holds the rule");
    let (ok, sub) = project.deliver(&project.grep("src/lib.rs", Some("agent-1")));
    assert!(ok);
    assert_attaches_rust_rule(sub.as_deref());
}

#[test]
fn a_compaction_clears_the_held_set_so_the_next_touch_attaches_the_rule_again() {
    let project = Project::new("deliver-compaction");
    let (_, first) = project.deliver(&project.grep("src/lib.rs", None));
    assert_attaches_rust_rule(first.as_deref());
    let (_, held) = project.deliver(&project.grep("src/lib.rs", None));
    assert_eq!(held, None);
    let (ok, context) = project.deliver(&compacted());
    assert!(ok);
    assert_eq!(context, None, "a compaction attaches nothing");
    let (ok, again) = project.deliver(&project.grep("src/lib.rs", None));
    assert!(ok);
    assert_attaches_rust_rule(again.as_deref());
}

#[test]
fn a_grep_over_a_directory_wider_than_a_rule_s_base_attaches_nothing() {
    let project = Project::new("deliver-wide");
    for wide in [".", project.root.to_str().unwrap()] {
        let (ok, context) = project.deliver(&project.grep(wide, None));
        assert!(ok);
        assert_eq!(context, None, "a search over `{wide}` works in no one area");
    }
    // The same project still delivers on a touch inside the area: the miss is the width.
    let (ok, context) = project.deliver(&project.grep("src", None));
    assert!(ok);
    assert_attaches_rust_rule(context.as_deref());
}

#[test]
fn a_delivery_whose_payload_does_not_parse_attaches_nothing_and_exits_zero() {
    let project = Project::new("deliver-garbage");
    for payload in ["not json", "{\"hook_event_name\":\"PostToolUse\"}", ""] {
        let (ok, context) = project.deliver(payload);
        assert!(ok, "a delivery never blocks: {payload:?}");
        assert_eq!(context, None, "{payload:?}");
    }
}

#[test]
fn a_grep_path_that_does_not_exist_or_lies_outside_the_project_attaches_nothing() {
    let project = Project::new("deliver-absent");
    let outside = common::tmpdir("deliver-outside");
    std::fs::write(outside.join("x.rs"), "").unwrap();
    for path in [
        "src/missing.rs".to_string(),
        outside.join("x.rs").display().to_string(),
    ] {
        let (ok, context) = project.deliver(&project.grep(&path, None));
        assert!(ok);
        assert_eq!(context, None, "{path}");
    }
}

#[test]
fn a_quoted_path_word_in_a_piped_bash_command_attaches_the_matching_rule() {
    let project = Project::new("deliver-bash-quoted");
    let (ok, context) = project.deliver(&project.bash("cat 'src/lib.rs' | head -n 5"));
    assert!(ok);
    let context = assert_attaches_rust_rule(context.as_deref());
    assert!(context.contains("`src/lib.rs`"), "{context}");
}

#[test]
fn a_bash_word_naming_a_directory_inside_a_rule_s_literal_base_attaches_the_rule() {
    let project = Project::new("deliver-bash-dir");
    common::write_sibling(&project.root, "src/nested/mod.rs", "\n");
    let (ok, context) = project.deliver(&project.bash("find \"src/nested\" -name '*.rs' | wc -l"));
    assert!(ok);
    assert_attaches_rust_rule(context.as_deref());
}

#[test]
fn a_bash_word_naming_a_path_absent_after_the_call_touches_nothing() {
    let project = Project::new("deliver-bash-absent");
    // The call removed the file it names; the delivery sees the tree it left.
    std::fs::remove_file(project.root.join("src/lib.rs")).unwrap();
    let (ok, context) = project.deliver(&project.bash("rm src/lib.rs && cat src/missing.rs"));
    assert!(ok);
    assert_eq!(
        context, None,
        "no word names a path that exists after the call"
    );
    // The same project delivers once a word names a file that exists.
    common::write_sibling(&project.root, "src/lib.rs", "pub fn f() {}\n");
    let (ok, context) = project.deliver(&project.bash("rm src/missing.rs; cat src/lib.rs"));
    assert!(ok);
    assert_attaches_rust_rule(context.as_deref());
}

#[test]
fn a_variable_a_shell_glob_and_a_heredoc_body_in_a_bash_command_touch_nothing() {
    let project = Project::new("deliver-bash-unexpanded");
    for command in [
        "cat \"$PWD/src/lib.rs\"",
        "cat ${ROOT}src/lib.rs",
        "wc -l src/*.rs",
        "cat > /dev/null <<'EOF'\nsrc/lib.rs\nEOF",
        "python3 -c 'open(\"src/lib.rs\")'",
    ] {
        let (ok, context) = project.deliver(&project.bash(command));
        assert!(ok);
        assert_eq!(context, None, "{command:?} touches nothing");
    }
    // The same project delivers on the literal word: the miss is the expansion.
    let (ok, context) = project.deliver(&project.bash("cat src/lib.rs"));
    assert!(ok);
    assert_attaches_rust_rule(context.as_deref());
}

#[test]
fn a_recursive_grep_over_the_project_root_in_bash_touches_no_rule() {
    let project = Project::new("deliver-bash-wide");
    let root = project.root.display().to_string();
    for command in [
        "grep -rn fn . | head".to_string(),
        format!("grep -rn fn \"{root}\""),
    ] {
        let (ok, context) = project.deliver(&project.bash(&command));
        assert!(ok);
        assert_eq!(context, None, "{command:?} works in no one area");
    }
    let (ok, context) = project.deliver(&project.bash("grep -rn fn src"));
    assert!(ok);
    assert_attaches_rust_rule(context.as_deref());
}
