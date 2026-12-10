//! `temper deliver` — attach a path-scoped rule a shell touch reached but did not load.
//!
//! The verb reads one Claude Code hook payload. An `InstructionsLoaded` load and the
//! delivery's own attachments make a rule held in the firing agent's context; a
//! `PostCompact` clears that context's held set; a `PostToolUse` search or shell command
//! touches the rules whose area its path or a literal command word names, and each touched rule the context does not hold
//! attaches, its frontmatter dropped, under one line naming it and the path: whole, or
//! in whole parts owed across calls when it would cross the `additionalContext` cap.
//! The held set is ephemeral, one file per session in the system temp directory.
//! The verb never blocks and never judges: a payload it cannot read attaches nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

use crate::builtin_kind;
use crate::kind::{CustomKind, Registration};
use crate::reporter::ADDITIONAL_CONTEXT_CAP;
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
    /// The project directory whose own harness holds the rule: empty at the root, the
    /// subdirectory for a nested rule, which the runtime loads only once Claude works
    /// there, so a path outside it never reaches the rule.
    home: PathBuf,
    globs: Vec<String>,
    body: String,
}

/// What one agent's context holds: the rules it holds whole, the rules the delivery
/// began or was due to attach but could not fit, each with what it still owes, and the
/// guard findings it has been told ([`tell_once`]).
#[derive(Default, Serialize, Deserialize)]
struct Context {
    #[serde(default)]
    held: BTreeSet<String>,
    #[serde(default)]
    owed: BTreeMap<String, Owed>,
    #[serde(default)]
    told: BTreeSet<String>,
}

/// A rule's remaining debt: the next part to attach, and the path whose touch incurred it.
#[derive(Clone, Serialize, Deserialize)]
struct Owed {
    next: usize,
    path: String,
}

/// The contexts of one session, keyed by agent.
type Held = BTreeMap<String, Context>;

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
            let _lock = lock_store(&store);
            let mut held = read_held(&store);
            let context = held.entry(firing.agent).or_default();
            context.owed.remove(&loaded);
            context.held.insert(loaded);
            write_held(&store, &held);
            None
        }
        TapEvent::Compaction => {
            let _lock = lock_store(&store);
            let mut held = read_held(&store);
            if held.remove(&firing.agent).is_some() {
                write_held(&store, &held);
            }
            None
        }
        TapEvent::ToolUse if classified.identity == builtin_kind::GREP_TOOL => {
            // A pathless Grep searches the working directory, wider than any rule's
            // base, so it touches nothing; it still pays what is owed.
            let cwd =
                builtin_kind::hook_payload_cwd(&value).map_or_else(|| root.clone(), PathBuf::from);
            let touched: Vec<(String, bool)> =
                builtin_kind::hook_payload_tool_input(&value, builtin_kind::GREP_PATH_KEY)
                    .and_then(|word| project_path(&root, &roots, &cwd, word))
                    .into_iter()
                    .collect();
            attach(&root, &store, &firing.agent, &touched)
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
            attach(&root, &store, &firing.agent, &touched)
        }
        TapEvent::ToolUse | TapEvent::SkillInvoked | TapEvent::UserPromptExpansion => None,
    }
}

/// The keys of `standing` the context `payload` fired in has not yet been told, recording
/// `standing` as what it now holds told: a key that left `standing` leaves the told set,
/// so a finding that clears and returns is told again, and a `PostCompact` clears it with
/// the rest of the context. A store that cannot be read tells everything again.
pub(crate) fn tell_once(payload: &JsonValue, standing: &BTreeSet<String>) -> BTreeSet<String> {
    let store = store_path(&builtin_kind::hook_payload_session_id(payload));
    let agent = builtin_kind::hook_payload_agent_id(payload).unwrap_or_default();
    let _lock = lock_store(&store);
    let mut held = read_held(&store);
    let told = held.get(&agent).map(|context| &context.told);
    if told.is_none_or(BTreeSet::is_empty) && standing.is_empty() {
        return BTreeSet::new();
    }
    let untold: BTreeSet<String> = standing
        .iter()
        .filter(|key| told.is_none_or(|told| !told.contains(*key)))
        .cloned()
        .collect();
    let context = held.entry(agent).or_default();
    if &context.told != standing {
        context.told.clone_from(standing);
        write_held(&store, &held);
    }
    untold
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

/// Attach what `agent`'s context is owed, then each rule a touched path reaches that it
/// neither holds nor is owed, in rule order, while the attached value stays within
/// Claude Code's `additionalContext` cap. A rule whose text would cross the cap goes in
/// whole parts; whatever a call cannot fit stays owed to the next call. A rule is held
/// once its last part attaches.
fn attach(root: &Path, store: &Path, agent: &str, touched: &[(String, bool)]) -> Option<String> {
    let _lock = lock_store(store);
    let mut held = read_held(store);
    if touched.is_empty()
        && held
            .get(agent)
            .is_none_or(|context| context.owed.is_empty())
    {
        return None;
    }
    let rules = path_rules(root);
    let context = held.entry(agent.to_string()).or_default();
    let mut queue: Vec<(&PathRule, Owed)> = rules
        .iter()
        .filter_map(|rule| Some((rule, context.owed.get(&rule.path)?.clone())))
        .collect();
    for rule in &rules {
        if context.held.contains(&rule.path) || context.owed.contains_key(&rule.path) {
            continue;
        }
        if let Some((path, _)) = touched
            .iter()
            .find(|(path, is_dir)| touches(rule, path, *is_dir))
        {
            let path = path.clone();
            queue.push((rule, Owed { next: 0, path }));
        }
    }
    context
        .owed
        .retain(|owed, _| rules.iter().any(|rule| &rule.path == owed));

    let mut text = String::new();
    let mut full = false;
    for (rule, mut owed) in queue {
        let parts = rule_parts(rule, &owed.path);
        while !full && owed.next < parts.len() {
            let section = part_section(root, rule, &owed.path, owed.next, &parts);
            let joined = if text.is_empty() { 0 } else { 2 };
            if text.chars().count() + joined + section.chars().count() > ADDITIONAL_CONTEXT_CAP {
                full = true;
                break;
            }
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            text.push_str(&section);
            owed.next += 1;
        }
        if owed.next >= parts.len() {
            context.owed.remove(&rule.path);
            context.held.insert(rule.path.clone());
        } else {
            context.owed.insert(rule.path.clone(), owed);
        }
    }
    write_held(store, &held);
    (!text.is_empty()).then_some(text)
}

/// The line naming `rule` and the `path` that touched it, numbering the part when the
/// rule goes in more than one.
fn rule_line(rule: &PathRule, path: &str, part: Option<(usize, usize)>) -> String {
    let what = match part {
        Some((index, count)) => format!("part {} of {count} of its text", index + 1),
        None => "its text".to_string(),
    };
    format!(
        "temper: the path rule `{}` applies to `{path}`, which a call touched; {what} follows.\n",
        rule.path
    )
}

/// `rule`'s body as it attaches: whole when it fits the cap under its line, otherwise
/// split at its top-level headings.
fn rule_parts<'a>(rule: &'a PathRule, path: &str) -> Vec<&'a str> {
    let whole = rule_line(rule, path, None).chars().count() + rule.body.chars().count();
    if whole <= ADDITIONAL_CONTEXT_CAP {
        return vec![rule.body.as_str()];
    }
    crate::extract::body_top_level_parts(&rule.body)
}

/// The attached text of part `index` of `parts`: the part under its line, or, for a
/// single section over the cap, a line telling the agent to read the rule's file.
fn part_section(root: &Path, rule: &PathRule, path: &str, index: usize, parts: &[&str]) -> String {
    let numbered = (parts.len() > 1).then_some((index, parts.len()));
    let section = format!("{}{}", rule_line(rule, path, numbered), parts[index]);
    if section.chars().count() <= ADDITIONAL_CONTEXT_CAP {
        return section;
    }
    let which = numbered.map_or_else(String::new, |(index, count)| {
        format!(" (part {} of {count})", index + 1)
    });
    format!(
        "temper: the path rule `{}` applies to `{path}`, which a call touched; its text{which} is a single section over the context cap, so read `{}` with the Read tool.",
        rule.path,
        root.join(&rule.path).display()
    )
}

/// Whether a touched project path reaches `rule`, its globs read from the rule's home.
/// The home lies inside no base, so a search over a directory wider than a rule's area
/// touches nothing.
fn touches(rule: &PathRule, path: &str, is_dir: bool) -> bool {
    crate::glob::globs_reach_from(&rule.home, &rule.globs, Path::new(path), is_dir)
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
            let path: String = crate::path::HarnessRelativePath::from_path(relative).into();
            let home = crate::kind::member_home(&path)
                .map(Path::to_path_buf)
                .unwrap_or_default();
            rules.push(PathRule {
                path,
                home,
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

/// Take the session's exclusive lock on a sibling of `store`, held until the returned
/// file drops, so one hook's read-modify-write of the held sets never interleaves with
/// another's and loses its write. A lock that cannot be taken is reported and the
/// delivery runs unserialized, a store failure like an unstored set.
fn lock_store(store: &Path) -> Option<fs::File> {
    let path = store.with_extension("lock");
    let locked = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .and_then(|file| file.lock().map(|()| file));
    match locked {
        Ok(file) => Some(file),
        Err(err) => {
            eprintln!(
                "temper deliver: could not lock the held set at `{}`: {err}",
                path.display()
            );
            None
        }
    }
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
