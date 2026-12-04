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
fn parallel_instructions_loaded_firings_against_one_session_each_leave_their_rule_held() {
    const RULES: usize = 16;
    let project = Project::new("deliver-parallel-loads");
    for i in 0..RULES {
        common::write_sibling(
            &project.root,
            &format!(".claude/rules/area{i}.md"),
            &format!("---\npaths:\n  - \"area{i}/**\"\n---\n# Area {i}\n"),
        );
        common::write_sibling(&project.root, &format!("area{i}/f.txt"), "x\n");
    }

    // Every process starts before any reads its payload, so the loads run as one burst.
    let children: Vec<_> = (0..RULES)
        .map(|_| {
            Command::new(BIN)
                .arg("deliver")
                .arg(&project.root)
                .env("TMPDIR", &project.temp)
                .env("TMP", &project.temp)
                .env("TEMP", &project.temp)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap()
        })
        .collect();
    let children: Vec<_> = children
        .into_iter()
        .enumerate()
        .map(|(i, mut child)| {
            let payload = project.loaded(&format!(".claude/rules/area{i}.md"));
            child
                .stdin
                .take()
                .unwrap()
                .write_all(payload.as_bytes())
                .unwrap();
            child
        })
        .collect();
    for child in children {
        assert!(child.wait_with_output().unwrap().status.success());
    }

    let words: Vec<String> = (0..RULES).map(|i| format!("area{i}/f.txt")).collect();
    let (ok, context) = project.deliver(&project.bash(&format!("cat {}", words.join(" "))));
    assert!(ok);
    assert_eq!(context, None, "every rule a parallel load named is held");

    // The burst's touch is a real one: a fresh session is attached every rule.
    let (ok, fresh) = project.deliver(
        &project
            .bash(&format!("cat {}", words.join(" ")))
            .replace("sess-deliver", "sess-fresh"),
    );
    assert!(ok);
    let fresh = fresh.expect("an unheld session gets the rules");
    assert_eq!(fresh.matches("# Area ").count(), RULES);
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
fn a_subdirectory_s_own_rule_does_not_attach_for_a_path_outside_that_subdirectory_its_globs_match()
{
    const NESTED_BODY: &str = "# Web conventions\n\nNested rule body.\n";
    let project = Project::new("deliver-nested-rule");
    common::write_sibling(
        &project.root,
        "apps/web/.claude/rules/web.md",
        &format!("---\npaths:\n  - \"**/*.rs\"\n---\n{NESTED_BODY}"),
    );
    common::write_sibling(&project.root, "apps/web/src/main.rs", "fn main() {}\n");

    // The root path matches the nested rule's globs, but lies outside its subdirectory:
    // only the root rule attaches.
    let (ok, context) = project.deliver(&project.grep("src/lib.rs", None));
    assert!(ok);
    let context = assert_attaches_rust_rule(context.as_deref());
    assert!(
        !context.contains(NESTED_BODY),
        "a nested rule never attaches outside its subdirectory: {context}"
    );

    // A path beneath the subdirectory still reaches it.
    let (ok, context) = project.deliver(&project.grep("apps/web/src/main.rs", None));
    assert!(ok);
    let context = context.expect("the nested rule attaches inside its subdirectory");
    assert!(context.contains(NESTED_BODY), "{context}");
}

const WEB_BODY: &str = "# Web conventions\n\nSpelled from its subdirectory.\n";

/// A project whose `apps/web` subdirectory holds its own rule over `paths`, with a source
/// file at `apps/web/src/x.rs` and one at the root's `src/x.rs`.
fn nested_rule_project(label: &str, paths: &str) -> Project {
    let project = Project::new(label);
    common::write_sibling(
        &project.root,
        "apps/web/.claude/rules/web.md",
        &format!("---\npaths:\n  - \"{paths}\"\n---\n{WEB_BODY}"),
    );
    common::write_sibling(&project.root, "apps/web/src/x.rs", "fn x() {}\n");
    common::write_sibling(&project.root, "apps/web/src/deep/y.rs", "fn y() {}\n");
    common::write_sibling(&project.root, "src/x.rs", "fn x() {}\n");
    project
}

fn attaches_web(project: &Project, payload: &str) -> bool {
    let (ok, context) = project.deliver(payload);
    assert!(ok);
    context.is_some_and(|context| context.contains(WEB_BODY))
}

#[test]
fn a_nested_rule_s_glob_spelled_from_its_subdirectory_attaches_on_a_touch_beneath_that_subdirectory()
 {
    let project = nested_rule_project("deliver-nested-home", "src/**/*.rs");
    assert!(attaches_web(
        &project,
        &project.grep("apps/web/src/x.rs", None)
    ));
}

#[test]
fn a_nested_rule_s_glob_does_not_attach_on_the_root_path_its_spelling_names() {
    let project = nested_rule_project("deliver-nested-root-path", "src/**/*.rs");
    let (ok, context) = project.deliver(&project.grep("src/x.rs", None));
    assert!(ok);
    // The root rule over the same spelling attaches, so the touch was judged.
    let context = assert_attaches_rust_rule(context.as_deref());
    assert!(!context.contains(WEB_BODY), "{context}");
}

#[test]
fn a_nested_rule_s_glob_spelled_from_the_project_root_attaches_on_no_touch() {
    let project = nested_rule_project("deliver-nested-root-spelling", "apps/web/src/**/*.rs");
    for payload in [
        project.grep("apps/web/src/x.rs", None),
        project.grep("src/x.rs", None),
        project.bash("cat apps/web/src/deep/y.rs"),
        project.bash("find apps/web/src/deep -name '*.rs'"),
    ] {
        assert!(!attaches_web(&project, &payload), "{payload}");
    }
}

#[test]
fn a_bash_word_naming_a_directory_inside_a_nested_rule_s_literal_base_from_its_subdirectory_attaches_the_rule()
 {
    let project = nested_rule_project("deliver-nested-dir", "src/**/*.rs");
    assert!(attaches_web(
        &project,
        &project.bash("find apps/web/src -name '*.rs' | wc -l")
    ));
    let project = nested_rule_project("deliver-nested-dir-deep", "src/**/*.rs");
    assert!(attaches_web(
        &project,
        &project.bash("find apps/web/src/deep -name '*.rs'")
    ));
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
fn a_directory_word_wider_than_a_wildcard_free_glob_touches_no_rule() {
    let project = Project::new("deliver-literal-base");
    common::write_sibling(
        &project.root,
        ".claude/rules/release.md",
        "---\npaths:\n  - \"sdk/package.json\"\n---\n# Release\n\nBump every version home.\n",
    );
    common::write_sibling(
        &project.root,
        ".claude/rules/sdk.md",
        "---\npaths:\n  - \"sdk/**/*.ts\"\n---\n# SDK\n\nStrict tsc.\n",
    );
    common::write_sibling(&project.root, "sdk/package.json", "{}\n");
    common::write_sibling(&project.root, "sdk/src/index.ts", "export {};\n");
    let (ok, context) = project.deliver(&project.bash("cd sdk && ls"));
    assert!(ok);
    let context = context.expect("`sdk` lies inside the `sdk/**/*.ts` rule's base");
    assert!(context.contains("Strict tsc."), "{context}");
    assert!(
        !context.contains("Bump every version home."),
        "`sdk` is wider than `sdk/package.json`: {context}"
    );
    // The file the wildcard-free glob names still touches its rule.
    let (ok, context) = project.deliver(&project.bash("cat sdk/package.json"));
    assert!(ok);
    let context = context.expect("the named file touches its rule");
    assert!(context.contains("Bump every version home."), "{context}");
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

/// Claude Code's `additionalContext` cap, in characters.
const CAP: usize = 10_000;

/// One top-level section of `chars` characters or so, headed `# {heading}`.
fn section(heading: &str, chars: usize) -> String {
    format!("# {heading}\n\n{}\n", "word ".repeat(chars / 5))
}

impl Project {
    /// Add a path rule at `.claude/rules/{name}.md` over `docs/{name}/**`, with `body`,
    /// and a file in its area, returning that file's repo-relative path.
    fn with_rule(&self, name: &str, body: &str) -> String {
        common::write_sibling(
            &self.root,
            &format!(".claude/rules/{name}.md"),
            &format!("---\npaths:\n  - \"docs/{name}/**\"\n---\n{body}"),
        );
        let file = format!("docs/{name}/guide.md");
        common::write_sibling(&self.root, &file, "guide\n");
        file
    }

    /// Run a delivery over `payload`, asserting it exits zero and stays within the cap.
    fn attached(&self, payload: &str) -> Option<String> {
        let (ok, context) = self.deliver(payload);
        assert!(ok, "a delivery never blocks");
        if let Some(context) = &context {
            assert!(
                context.chars().count() <= CAP,
                "no delivered value exceeds the cap: {}",
                context.chars().count()
            );
        }
        context
    }
}

#[test]
fn bodies_attach_whole_in_rule_order_while_the_attached_value_stays_within_the_additional_context_cap()
 {
    let project = Project::new("deliver-cap-whole");
    let first = section("First", 6_000);
    let second = section("Second", 6_000);
    project.with_rule("a", &first);
    project.with_rule("b", &second);
    let context = project
        .attached(&project.bash("cat docs/a/guide.md docs/b/guide.md"))
        .expect("the first touched rule attaches");
    assert!(context.ends_with(&format!("its text follows.\n{first}")));
    assert!(context.contains(".claude/rules/a.md"), "{context}");
    assert!(
        !context.contains(".claude/rules/b.md"),
        "a rule that would cross the cap does not attach beside it"
    );
}

#[test]
fn a_rule_whose_body_would_cross_the_additional_context_cap_attaches_as_whole_parts_split_at_its_top_level_headings()
 {
    let project = Project::new("deliver-cap-parts");
    let (a, b, c) = (
        section("Alpha", 4_000),
        format!("{}## Alpha child\n\nnested\n", section("Beta", 3_500)),
        section("Gamma", 4_000),
    );
    let body = format!("{a}{b}{c}");
    assert!(body.chars().count() > CAP);
    let file = project.with_rule("big", &body);
    let context = project
        .attached(&project.grep(&file, None))
        .expect("the over-cap rule attaches in parts");
    let expected = format!(
        "part 1 of 3 of its text follows.\n{a}\n\ntemper: the path rule `.claude/rules/big.md` applies to `{file}`, which a call touched; part 2 of 3 of its text follows.\n{b}"
    );
    assert!(
        context.ends_with(&expected),
        "parts 1 and 2 attach whole, split at the top-level headings, the nested heading staying in its part: {context}"
    );
    assert!(!context.contains("# Gamma"), "the third part does not fit");
}

#[test]
fn each_attached_part_s_line_names_the_rule_and_its_part_number_out_of_the_part_count() {
    let project = Project::new("deliver-part-lines");
    let file = project.with_rule(
        "big",
        &format!(
            "{}{}{}",
            section("A", 6_000),
            section("B", 6_000),
            section("C", 6_000)
        ),
    );
    for (n, call) in [
        project.grep(&file, None),
        project.bash("true"),
        project.bash("true"),
    ]
    .iter()
    .enumerate()
    {
        let context = project.attached(call).expect("one part per call");
        let line = context.lines().next().unwrap();
        assert!(line.contains(".claude/rules/big.md"), "{line}");
        assert!(line.contains(&format!("part {} of 3", n + 1)), "{line}");
    }
}

#[test]
fn parts_a_call_could_not_fit_attach_on_the_next_bash_or_grep_call_whatever_that_call_touched() {
    let project = Project::new("deliver-owed-next");
    let gamma = section("Gamma", 4_000);
    let file = project.with_rule(
        "big",
        &format!(
            "{}{}{gamma}",
            section("Alpha", 4_000),
            section("Beta", 4_000)
        ),
    );
    let first = project.attached(&project.grep(&file, None)).unwrap();
    assert!(!first.contains("# Gamma"));
    // A call that touches no rule's area still drains the debt, ahead of the touched rule.
    let next = project
        .attached(&project.bash("echo hi && cat src/lib.rs"))
        .expect("the owed part attaches");
    assert!(
        next.starts_with("temper: the path rule `.claude/rules/big.md`"),
        "owed parts precede newly touched rules: {next}"
    );
    assert!(next.contains(&format!("part 3 of 3 of its text follows.\n{gamma}")));
    assert!(next.contains(RUST_RULE_BODY), "the touched rule follows");
    // A Grep call over a path outside every area drains it too.
    let other = Project::new("deliver-owed-grep");
    let file = other.with_rule(
        "big",
        &format!(
            "{}{}{gamma}",
            section("Alpha", 4_000),
            section("Beta", 4_000)
        ),
    );
    other.attached(&other.grep(&file, None)).unwrap();
    let next = other.attached(&other.grep("missing", None)).unwrap();
    assert!(next.contains("part 3 of 3"), "{next}");
}

#[test]
fn parts_still_owed_attach_on_a_grep_call_that_names_no_path() {
    let project = Project::new("deliver-owed-pathless-grep");
    let gamma = section("Gamma", 4_000);
    let file = project.with_rule(
        "big",
        &format!(
            "{}{}{gamma}",
            section("Alpha", 4_000),
            section("Beta", 4_000)
        ),
    );
    project.attached(&project.grep(&file, None)).unwrap();
    let mut pathless: serde_json::Value = serde_json::from_str(&project.grep("", None)).unwrap();
    pathless["tool_input"]
        .as_object_mut()
        .unwrap()
        .remove("path");
    let next = project
        .attached(&pathless.to_string())
        .expect("the owed part attaches on a pathless Grep");
    assert!(
        next.contains(&format!("part 3 of 3 of its text follows.\n{gamma}")),
        "{next}"
    );
}

#[test]
fn a_rule_with_parts_still_owed_is_held_only_once_its_last_part_attaches() {
    let project = Project::new("deliver-owed-held");
    let file = project.with_rule(
        "big",
        &format!(
            "{}{}{}",
            section("A", 6_000),
            section("B", 6_000),
            section("C", 6_000)
        ),
    );
    for part in 1..=3 {
        let context = project
            .attached(&project.grep(&file, None))
            .expect("a rule still owed is not held");
        assert!(context.contains(&format!("part {part} of 3")), "{context}");
    }
    assert_eq!(
        project.attached(&project.grep(&file, None)),
        None,
        "held once its last part attached"
    );
}

#[test]
fn a_runtime_load_of_a_rule_settles_the_parts_still_owed_for_it() {
    let project = Project::new("deliver-owed-loaded");
    let file = project.with_rule(
        "big",
        &format!("{}{}", section("A", 6_000), section("B", 6_000)),
    );
    let first = project.attached(&project.grep(&file, None)).unwrap();
    assert!(first.contains("part 1 of 2"), "{first}");
    assert_eq!(
        project.attached(&project.loaded(".claude/rules/big.md")),
        None
    );
    assert_eq!(
        project.attached(&project.bash("true")),
        None,
        "nothing owed"
    );
    assert_eq!(project.attached(&project.grep(&file, None)), None, "held");
}

#[test]
fn a_single_section_over_the_additional_context_cap_attaches_as_one_line_telling_the_agent_to_read_the_rule_s_file_with_the_read_tool()
 {
    let project = Project::new("deliver-cap-read");
    let file = project.with_rule("huge", &section("Only", 11_000));
    let context = project
        .attached(&project.grep(&file, None))
        .expect("the over-cap section attaches as a read line");
    assert_eq!(context.lines().count(), 1, "{context}");
    assert!(context.contains("Read tool"), "{context}");
    let rule_file = project.root.join(".claude/rules/huge.md");
    assert!(
        context.contains(&rule_file.display().to_string()),
        "{context}"
    );
    assert_eq!(
        project.attached(&project.bash("true")),
        None,
        "the read line counts as the attachment"
    );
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
