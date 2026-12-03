//! `temper deliver` — attach a path-scoped rule a shell touch reached but did not load.
//!
//! The verb reads one Claude Code hook payload. An `InstructionsLoaded` load and the
//! delivery's own attachments make a rule held in the firing agent's context; a
//! `PostCompact` clears that context's held set; a `PostToolUse` search or shell command
//! touches the rules whose area its path or a literal command word names, and each touched rule the context does not hold
//! attaches whole, its frontmatter dropped, under one line naming it and the path.
//! The held set is ephemeral, one file per session in the system temp directory.
//! The verb never blocks and never judges: a payload it cannot read attaches nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value as JsonValue;

use crate::builtin_kind;
use crate::kind::{CustomKind, Registration};
use crate::tap::TapEvent;

/// What one hook payload asks of the delivery: the context it fired in and the event.
struct Firing {
    session: String,
    /// The agent key: the subagent's `agent_id`, or empty for the main agent.
    agent: String,
}

/// One path-scoped rule on disk: its repo-relative path, its globs and its body.
struct PathRule {
    path: String,
    globs: Vec<String>,
    body: String,
}

/// The held sets of one session, keyed by agent: the rules each context holds.
type Held = BTreeMap<String, BTreeSet<String>>;

/// Run the delivery for `payload` against the project at `root`, returning the
/// `additionalContext` text to attach, or `None` when nothing attaches.
///
/// A payload that does not parse, a tree that cannot be read, or a held set that cannot
/// be stored never fails the call: the first two attach nothing, the last costs at most
/// a rule delivered twice.
#[must_use]
pub fn deliver(root: &Path, payload: &str) -> Option<String> {
    let value: JsonValue = serde_json::from_str(payload).ok()?;
    let classified = builtin_kind::classify_claude_code_hook_payload(&value)?;
    let firing = Firing {
        session: builtin_kind::hook_payload_session_id(&value),
        agent: builtin_kind::hook_payload_agent_id(&value).unwrap_or_default(),
    };
    let root = fs::canonicalize(root).ok()?;
    let root = crate::drift::strip_verbatim_prefix(&root);
    let roots = crate::tap::run_roots(&root);
    let store = store_path(&firing.session);

    match classified.event {
        TapEvent::InstructionsLoaded => {
            let loaded = crate::tap::relativize(&classified.identity, &roots)?;
            let mut held = read_held(&store);
            held.entry(firing.agent).or_default().insert(loaded);
            write_held(&store, &held);
            None
        }
        TapEvent::Compaction => {
            let mut held = read_held(&store);
            if held.remove(&firing.agent).is_some() {
                write_held(&store, &held);
            }
            None
        }
        TapEvent::ToolUse if classified.identity == builtin_kind::GREP_TOOL => {
            let word = builtin_kind::hook_payload_tool_input(&value, builtin_kind::GREP_PATH_KEY)?;
            let cwd =
                builtin_kind::hook_payload_cwd(&value).map_or_else(|| root.clone(), PathBuf::from);
            let touched = project_path(&root, &roots, &cwd, word)?;
            attach(&root, &store, &firing.agent, &[touched])
        }
        TapEvent::ToolUse if classified.identity == builtin_kind::BASH_TOOL => {
            let command =
                builtin_kind::hook_payload_tool_input(&value, builtin_kind::BASH_COMMAND_KEY)?;
            let cwd =
                builtin_kind::hook_payload_cwd(&value).map_or_else(|| root.clone(), PathBuf::from);
            let mut touched: Vec<(String, bool)> = Vec::new();
            for word in crate::shell::command_words(command) {
                if let Some(path) = project_path(&root, &roots, &cwd, &word)
                    && !touched.contains(&path)
                {
                    touched.push(path);
                }
            }
            if touched.is_empty() {
                return None;
            }
            attach(&root, &store, &firing.agent, &touched)
        }
        TapEvent::ToolUse | TapEvent::SkillInvoked | TapEvent::UserPromptExpansion => None,
    }
}

/// A path word resolved against `cwd`, as it lies in the project after the call: its
/// repo-relative spelling and whether it is a directory. `None` for a path that does
/// not exist or lies outside the project.
fn project_path(root: &Path, roots: &[PathBuf], cwd: &Path, word: &str) -> Option<(String, bool)> {
    let resolved = fs::canonicalize(cwd.join(word)).ok()?;
    let resolved = crate::drift::strip_verbatim_prefix(&resolved);
    let is_dir = resolved.is_dir();
    if resolved == root {
        return Some((String::new(), is_dir));
    }
    let relative = crate::tap::relativize(resolved.to_str()?, roots)?;
    Some((relative.replace('\\', "/"), is_dir))
}

/// Attach each rule a touched path reaches that `agent`'s context does not hold, in
/// rule order, while the attached text stays within Claude Code's `additionalContext`
/// cap; a rule that would cross it stays unheld for a later touch.
fn attach(root: &Path, store: &Path, agent: &str, touched: &[(String, bool)]) -> Option<String> {
    let rules = path_rules(root);
    let mut held = read_held(store);
    let holds = held.entry(agent.to_string()).or_default();
    let mut text = String::new();
    for rule in &rules {
        if holds.contains(&rule.path) {
            continue;
        }
        let Some((path, _)) = touched
            .iter()
            .find(|(path, is_dir)| touches(rule, path, *is_dir))
        else {
            continue;
        };
        let section = format!(
            "temper: the path rule `{}` applies to `{path}`, which this call touched; its text follows.\n{}",
            rule.path, rule.body
        );
        let joined = if text.is_empty() { 0 } else { 2 };
        if text.chars().count() + joined + section.chars().count()
            > crate::reporter::ADDITIONAL_CONTEXT_CAP
        {
            break;
        }
        if !text.is_empty() {
            text.push_str("\n\n");
        }
        text.push_str(&section);
        holds.insert(rule.path.clone());
    }
    if text.is_empty() {
        return None;
    }
    write_held(store, &held);
    Some(text)
}

/// Whether a touched project path reaches `rule`: a file its globs match, or a
/// directory inside one glob's literal base. The project root lies inside no base, so
/// a search over a directory wider than a rule's area touches nothing.
fn touches(rule: &PathRule, path: &str, is_dir: bool) -> bool {
    if path.is_empty() {
        return false;
    }
    if is_dir {
        let dir = Path::new(path);
        return rule.globs.iter().any(|glob| {
            let base = crate::glob::literal_base(glob);
            !base.is_empty() && dir.starts_with(&base)
        });
    }
    rule.globs
        .iter()
        .any(|glob| crate::glob::compile_glob(glob).is_some_and(|matcher| matcher.is_match(path)))
}

/// Every path-scoped rule under `root`: each member of a shipped kind registered to
/// activate on a matching path, read with its globs and its body as projected.
fn path_rules(root: &Path) -> Vec<PathRule> {
    let kinds = builtin_kind::definitions();
    let disc = crate::import::Discovery::new(root);
    let mut rules = Vec::new();
    for kind in kinds.values() {
        let Some(field) = paths_match_field(kind) else {
            continue;
        };
        let files = crate::import::discover_builtin(
            &disc,
            kind,
            &kinds,
            crate::import::LocalOverride::Honored,
        );
        for file in files {
            let Ok(member) = crate::frontmatter::Member::from_source(kind, &file) else {
                continue;
            };
            let globs = member
                .field(field)
                .map(|value| crate::graph::extract_globs(&crate::extract::json_to_feature(value)))
                .unwrap_or_default();
            let Ok(relative) = file.strip_prefix(root) else {
                continue;
            };
            if globs.is_empty() {
                continue;
            }
            rules.push(PathRule {
                path: relative.to_string_lossy().replace('\\', "/"),
                globs,
                body: member.body,
            });
        }
    }
    rules.sort_by(|a, b| a.path.cmp(&b.path));
    rules
}

/// The frontmatter field a kind's `paths-match` registration activates on, if it has one.
fn paths_match_field(kind: &CustomKind) -> Option<&str> {
    kind.registration.iter().find_map(|registration| {
        let Registration::PathsMatch { field } = registration else {
            return None;
        };
        Some(field.as_str())
    })
}

/// The held-set file for `session` in the system temp directory. The session id is
/// reduced to filename-safe characters, since it names a file.
fn store_path(session: &str) -> PathBuf {
    let safe: String = session
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    std::env::temp_dir().join(format!("temper-deliver-{safe}.json"))
}

/// The session's held sets; an absent or unreadable file holds nothing.
fn read_held(store: &Path) -> Held {
    fs::read_to_string(store)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Store the session's held sets, written whole through a rename so a concurrent hook
/// reads either the old set or the new one. A failed write is reported and dropped: an
/// unstored set costs at most a rule delivered twice.
fn write_held(store: &Path, held: &Held) {
    let staged = store.with_extension(format!("{}.tmp", std::process::id()));
    let written = serde_json::to_string(held)
        .map_err(std::io::Error::other)
        .and_then(|text| fs::write(&staged, text))
        .and_then(|()| fs::rename(&staged, store));
    if let Err(err) = written {
        let _ = fs::remove_file(&staged);
        eprintln!(
            "temper deliver: could not store the held set at `{}`: {err}",
            store.display()
        );
    }
}
