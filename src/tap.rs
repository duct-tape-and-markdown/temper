//! `temper tap` — the advisory telemetry recorder.
//!
//! The tap reads a Claude Code hook payload and appends one machine-written
//! record to the per-machine, uncommitted event log. A record is an event's
//! identity and its minimal discriminant — the member or path it names, the
//! load reason, the session and agent ids, and for a lazy or included load the path that
//! triggered it or the file that included it — and never captured prose. The
//! record is the engine's own, not a member: bespoke-parsed and versioned in
//! lockstep with the binary that both writes and reads it. One home for its IO:
//! the append writer, the version-tolerant reader, and the log-path locator
//! ride together.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

use crate::builtin_kind;

/// The tap record's on-disk version, bumped in lockstep with the binary that
/// both writes and reads it. A reader meeting a record an older tap wrote
/// tolerates it and counts it against this.
pub const TAP_RECORD_VERSION: u32 = 3;

/// Filename of the per-machine event log under the workspace — uncommitted,
/// machine-written, never an emit input or target.
pub(crate) const LOG_FILENAME: &str = "tap.jsonl";

/// The lifecycle event a record names — its minimal discriminant, one of the
/// hook events the tap recognizes. The payload's prose (file content, tool
/// output, prompt text) never reaches this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TapEvent {
    /// A `CLAUDE.md` / `.claude/rules/*.md` file loaded into context — identity
    /// is its path.
    InstructionsLoaded,
    /// A skill invoked through the `Skill` tool, surfaced under `PostToolUse` —
    /// identity is the skill name.
    SkillInvoked,
    /// A user-typed command expanded into a prompt — identity is the command
    /// name.
    UserPromptExpansion,
    /// A tool call completed — identity is the tool name.
    ToolUse,
    /// A context compaction — identity is its trigger (`manual` or `auto`). It
    /// names no member; a reader reads it as the boundary between the context
    /// before it and the context after.
    Compaction,
}

/// Map a TapEvent to its documented wire-name string — the exhaustive match that
/// forces any new TapEvent variant to declare its documented name.
pub(crate) const fn documented_name(event: TapEvent) -> &'static str {
    match event {
        TapEvent::InstructionsLoaded => "InstructionsLoaded",
        TapEvent::SkillInvoked => "SkillInvoked",
        TapEvent::UserPromptExpansion => "UserPromptExpansion",
        TapEvent::ToolUse => "ToolUse",
        TapEvent::Compaction => "Compaction",
    }
}

/// The canonical event names a telemetry verifier may name — every documented tap event
/// in [`builtin_kind::TAP_HOOK_BINDINGS`], read off the same table the SDK's registration
/// module is written from, so the set `check` admits and the set the SDK synthesizes a tap
/// hook for are one enumeration. A telemetry verifier declaring any other name is
/// inadmissible.
pub fn documented_event_names() -> &'static [&'static str] {
    const COUNT: usize = builtin_kind::TAP_HOOK_BINDINGS.len();
    const NAMES: [&str; COUNT] = {
        let mut names = [""; COUNT];
        let mut index = 0;
        while index < COUNT {
            names[index] = builtin_kind::TAP_HOOK_BINDINGS[index].name;
            index += 1;
        }
        names
    };
    &NAMES
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_event_names_are_the_canonical_tap_event_variants() {
        let names = documented_event_names();
        // The canonical event names derived from TapEvent's variants.
        assert_eq!(names.len(), 5);
        assert!(names.contains(&"InstructionsLoaded"));
        assert!(names.contains(&"SkillInvoked"));
        assert!(names.contains(&"UserPromptExpansion"));
        assert!(names.contains(&"ToolUse"));
        assert!(names.contains(&"Compaction"));
    }

    #[test]
    fn old_event_names_are_not_documented() {
        let names = documented_event_names();
        // The old raw-wire spelling and ad hoc shorthand are no longer admissible.
        assert!(!names.contains(&"PostToolUse"));
        assert!(!names.contains(&"Skill"));
    }
}

/// Which population of sessions a record came from — the primary checkout's, or a git
/// linked worktree's. Both write the one log the primary homes, so a reader states
/// each population's freshness apart: a log one keeps growing can hide the other gone
/// silent. Judged at append, where the log's home is judged, and never a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Population {
    /// A session in the primary checkout, or in a tree that is no git linked worktree.
    Primary,
    /// A session in a git linked worktree.
    LinkedWorktree,
}

impl Population {
    /// Every population, in the order a reader states them.
    pub const ALL: [Self; 2] = [Self::Primary, Self::LinkedWorktree];

    /// The population's name in narration.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Primary => "primary checkout",
            Self::LinkedWorktree => "linked worktrees",
        }
    }
}

/// One tap event, the whole record: the version it was written at, the session
/// it fired in, the lifecycle event, the member or path it names, and the load
/// reason plus triggering paths an `InstructionsLoaded` event carries. Serialized
/// one-per-line as JSONL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TapRecord {
    /// The on-disk version this record was written at.
    pub version: u32,
    /// The session the event fired in (`session_id`).
    pub session: String,
    /// The population the session belongs to, stamped at append; absent from every
    /// record an older tap wrote, which a reader counts out loud and places in neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub population: Option<Population>,
    /// The subagent the event fired in (`agent_id`); absent for the main agent,
    /// whose events carry none, and from every record an older tap wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// Which lifecycle event fired.
    pub event: TapEvent,
    /// The member or path the event names — repo-relative for file paths,
    /// skill/command/tool name otherwise.
    pub identity: String,
    /// ISO-8601 UTC timestamp when the record was written.
    /// Defaults to empty string for older records.
    #[serde(default)]
    pub ts: String,
    /// The load reason an `InstructionsLoaded` event carries (`session_start`,
    /// `nested_traversal`, …); absent for every other event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The raw absolute path Claude Code sent (debug field, never dropped).
    /// Present only for `InstructionsLoaded` events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_path: Option<String>,
    /// The path whose match triggered a lazy `InstructionsLoaded` load, repo-relative
    /// like the identity; absent for every other load and event. A discriminant only
    /// because it is a path the lock's members are joined by — never prose.
    /// Absent from every record an older tap wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger_path: Option<String>,
    /// The file an `include` load was pulled from, repo-relative like the identity;
    /// absent for every other load and event. A discriminant on the same terms as
    /// `trigger_path`. Absent from every record an older tap wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_path: Option<String>,
}

/// Errors raised writing or reading the tap log.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum TapError {
    /// The log could not be appended to (its parent unwritable, or the write
    /// failed).
    #[error("failed to append to the tap log at `{path}`")]
    LogAppend {
        /// The log path the append targeted.
        path: PathBuf,
        /// The underlying filesystem error.
        #[source]
        source: std::io::Error,
    },
    /// A record could not be encoded — a build invariant, since the record is
    /// plain data.
    #[error("failed to encode a tap record")]
    Encode {
        /// The underlying serialization error.
        #[source]
        source: serde_json::Error,
    },
    /// The log exists but could not be read.
    #[error("failed to read the tap log at `{path}`")]
    LogRead {
        /// The log path the read targeted.
        path: PathBuf,
        /// The underlying filesystem error.
        #[source]
        source: std::io::Error,
    },
    /// The log carries a line at the current version that the current schema
    /// cannot parse — genuine corruption, distinct from a tolerated older-version
    /// record.
    #[error("the tap log at `{path}` carries an unparseable current-version line")]
    LogParse {
        /// The log path the read targeted.
        path: PathBuf,
        /// The underlying deserialization error.
        #[source]
        source: serde_json::Error,
    },
}

/// The per-machine event log's path under a workspace directory — the one home
/// for locating the log, shared by the writer and the reader.
pub(crate) fn log_path(bytes: &crate::bytes::Bytes, workspace_dir: &Path) -> PathBuf {
    locate(bytes, workspace_dir).0
}

/// The log's path under `workspace_dir`, and the population a session running there
/// belongs to — judged by the one git read, so a record's population and the log it
/// lands in cannot disagree.
///
/// When the harness root (workspace_dir's parent) is a git linked worktree — its git
/// dir differs from its common dir — the session is the linked worktrees' and the log
/// homes under the primary checkout (the common dir's parent), so telemetry records
/// persist across worktree deletion; where that primary is not a directory, the log
/// homes where the tap runs. Every other tree is the primary checkout's.
fn locate(bytes: &crate::bytes::Bytes, workspace_dir: &Path) -> (PathBuf, Population) {
    let local = workspace_dir.join(LOG_FILENAME);
    let Some(dirs) = workspace_dir
        .parent()
        .and_then(|root| crate::import::git_dirs(bytes, root))
    else {
        return (local, Population::Primary);
    };
    if dirs.git_dir == dirs.common_dir {
        return (local, Population::Primary);
    }
    let path = match dirs.common_dir.parent() {
        Some(primary_root) if primary_root.is_dir() => {
            primary_root.join(crate::WORKSPACE_DIR).join(LOG_FILENAME)
        }
        _ => local,
    };
    (path, Population::LinkedWorktree)
}

/// Build a record from a raw Claude Code hook payload, when the payload names a
/// recognized lifecycle event. Extracts identity + minimal discriminant only —
/// the payload's prose fields (`content`, `tool_response`, `expanded_prompt`)
/// are never read into the record. Returns the raw identity in a field for later
/// relativization by `append`.
///
/// Returns [`None`] for a payload that does not parse, names no recognized
/// event, or lacks the identity field its event needs: a tap is advisory, so an
/// unrecognized payload records nothing rather than failing.
#[must_use]
pub fn record_from_payload(payload: &str) -> Option<TapRecord> {
    let value: JsonValue = serde_json::from_str(payload).ok()?;
    let session = builtin_kind::hook_payload_session_id(&value);
    let agent = builtin_kind::hook_payload_agent_id(&value);

    let classified = builtin_kind::classify_claude_code_hook_payload(&value)?;

    // For InstructionsLoaded events, store the raw absolute path; it will be
    // relativized by append. For other events (skill, command, tool names),
    // raw_path stays None.
    let raw_path = match classified.event {
        TapEvent::InstructionsLoaded => Some(classified.identity.clone()),
        TapEvent::SkillInvoked
        | TapEvent::UserPromptExpansion
        | TapEvent::ToolUse
        | TapEvent::Compaction => None,
    };

    Some(TapRecord {
        version: TAP_RECORD_VERSION,
        session,
        population: None,
        agent,
        event: classified.event,
        identity: classified.identity,
        ts: String::new(),
        reason: classified.reason,
        raw_path,
        trigger_path: classified.trigger_path,
        parent_path: classified.parent_path,
    })
}

/// Append one record as a single JSONL line to the per-machine log under
/// `workspace_dir`, creating the log (and its parent) if absent. Relativizes
/// every path an `InstructionsLoaded` record carries against the root the tap ran
/// from, adds an ISO-8601 UTC timestamp, and stamps the session's [`Population`]. An append never rewrites the file —
/// it opens in append mode and writes one line — so parallel sessions interleave
/// lines safely rather than clobbering each other.
///
/// # Errors
///
/// Returns a [`TapError`] if the record cannot be encoded or the log's parent is
/// unwritable or the append fails.
pub fn append(workspace_dir: &Path, record: &TapRecord) -> Result<(), TapError> {
    let (path, population) = locate(&crate::bytes::Bytes::new(), workspace_dir);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| TapError::LogAppend {
            path: path.clone(),
            source,
        })?;
    }

    // Finalize the record: add timestamp and relativize identity if needed.
    let mut finalized = record.clone();
    finalized.ts = iso8601_utc_timestamp();
    finalized.population = Some(population);

    // For InstructionsLoaded, relativize every path the record carries against the
    // root the tap ran from — the parent of the `.temper/` workspace it was given.
    // Not the log's own root: `log_path` redirects a linked worktree's log to the
    // primary checkout, and a file loaded inside the worktree is under neither the
    // primary root nor any prefix of it, so stripping that root leaves the path
    // absolute and one rule reads as N members, one per worktree.
    if record.event == TapEvent::InstructionsLoaded {
        let roots = workspace_dir.parent().map(run_roots).unwrap_or_default();
        relativize_record(&mut finalized, &roots);
    }

    let mut line =
        serde_json::to_string(&finalized).map_err(|source| TapError::Encode { source })?;
    line.push('\n');
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|source| TapError::LogAppend {
            path: path.clone(),
            source,
        })?;
    file.write_all(line.as_bytes())
        .map_err(|source| TapError::LogAppend { path, source })?;
    Ok(())
}

/// The roots the tap ran from — the parent of the `.temper/` workspace it was
/// given — that a recorded path relativizes against, resolved once, canonically,
/// as `drift.rs` resolves the SDK entry: the emitted hook runs `temper tap .`, so
/// the workspace arrives as `./.temper` and its literal parent `.` strips nothing
/// off an absolute payload path. An absolute parent as given stays a candidate
/// ahead of its canonical form, so a payload spelled through a symlinked root (a
/// macOS `/var` temp dir) still strips; a root that cannot be canonicalized
/// contributes only what was given.
pub(crate) fn run_roots(parent: &Path) -> Vec<PathBuf> {
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    let mut roots = Vec::new();
    if parent.is_absolute() {
        roots.push(parent.to_path_buf());
    }
    if let Ok(canonical) = fs::canonicalize(parent) {
        let canonical = crate::drift::strip_verbatim_prefix(&canonical);
        if !roots.contains(&canonical) {
            roots.push(canonical);
        }
    }
    roots
}

/// Rewrite every path an `InstructionsLoaded` record carries relative to the first
/// of `roots` it lies under; a path under none stays as it was.
fn relativize_record(record: &mut TapRecord, roots: &[PathBuf]) {
    if let Some(rel) = relativize(&record.identity, roots) {
        record.identity = rel;
    }
    for path in [&mut record.trigger_path, &mut record.parent_path] {
        if let Some(absolute) = path
            && let Some(rel) = relativize(absolute, roots)
        {
            *absolute = rel;
        }
    }
}

/// Relativize every `InstructionsLoaded` record's paths against `project_root` at
/// read time, resolved as the tap resolves its run root, so a record an older tap
/// wrote absolute for a file inside the project joins as an in-tree load. A path
/// outside the root stays absolute — the reader's mark of a load from outside the
/// project.
pub fn relativize_against(records: &mut [TapRecord], project_root: &Path) {
    let roots = run_roots(project_root);
    for record in records
        .iter_mut()
        .filter(|record| record.event == TapEvent::InstructionsLoaded)
    {
        relativize_record(record, &roots);
    }
}

/// `path` rewritten relative to the first of `roots` it lies under, or [`None`]
/// when it lies under none (already relative, or a file outside the running
/// checkout) — the caller keeps what it had.
pub(crate) fn relativize(path: &str, roots: &[PathBuf]) -> Option<String> {
    roots.iter().find_map(|root| {
        let relative = Path::new(path).strip_prefix(root).ok()?;
        Some(crate::path::HarnessRelativePath::from_path(relative).into())
    })
}

/// Generate an ISO-8601 UTC timestamp for the current system time.
fn iso8601_utc_timestamp() -> String {
    match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
        Ok(duration) => {
            let secs = duration.as_secs();
            let nanos = duration.subsec_nanos();
            let secs_per_day = 86400;
            let days_since_epoch = secs / secs_per_day;
            let seconds_today = secs % secs_per_day;

            let hours = seconds_today / 3600;
            let minutes = (seconds_today % 3600) / 60;
            let secs_in_minute = seconds_today % 60;

            let days_since_1970 = days_since_epoch;
            let mut y = 1970;
            let mut remaining_days = days_since_1970;

            loop {
                let days_in_year = if is_leap_year(y) { 366 } else { 365 };
                if remaining_days < days_in_year {
                    break;
                }
                remaining_days -= days_in_year;
                y += 1;
            }

            let days_in_months = if is_leap_year(y) {
                [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
            } else {
                [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
            };

            let mut m = 1;
            let mut day = remaining_days + 1;
            for days_in_month in days_in_months {
                if day <= days_in_month {
                    break;
                }
                day -= days_in_month;
                m += 1;
            }

            format!(
                "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z",
                y,
                m,
                day,
                hours,
                minutes,
                secs_in_minute,
                nanos / 1000
            )
        }
        Err(_) => String::from("1970-01-01T00:00:00.000000Z"),
    }
}

fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

/// The result of reading the whole log: every record the current and tolerated
/// older versions yielded, plus a count of records an older `TAP_RECORD_VERSION`
/// wrote — surfaced, never silently skipped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LogReadout {
    /// Every record read, in file (append) order.
    pub records: Vec<TapRecord>,
    /// How many log lines an older `TAP_RECORD_VERSION` wrote — the count a
    /// reader narrates out loud rather than dropping in silence.
    pub older_version: usize,
}

/// Read the whole per-machine log under `workspace_dir` into a [`LogReadout`]:
/// every record, plus a count of the older-version records tolerated. A missing
/// log yields an empty readout — absent evidence is no error. A line an older
/// tap wrote is tolerated: read into a record when the current schema still
/// materializes it, and counted; one it cannot materialize is still counted
/// (never a silent skip) rather than aborting the read. Only an unparseable line
/// self-identifying as the *current* version is genuine corruption and errors.
///
/// # Errors
///
/// Returns a [`TapError`] if the log exists but cannot be read, or carries a
/// current-version line the schema cannot parse.
pub fn read_log(bytes: &crate::bytes::Bytes, workspace_dir: &Path) -> Result<LogReadout, TapError> {
    let path = log_path(bytes, workspace_dir);
    let text = match bytes.read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Ok(LogReadout::default());
        }
        Err(source) => return Err(TapError::LogRead { path, source }),
    };

    let mut readout = LogReadout::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<TapRecord>(line) {
            Ok(record) => {
                if record.version < TAP_RECORD_VERSION {
                    readout.older_version += 1;
                }
                readout.records.push(record);
            }
            // A line the current schema cannot materialize is tolerated only when
            // it self-identifies as an older version — counted out loud, never
            // dropped and never aborting the read. Anything else is corruption.
            Err(source) => match probe_version(line) {
                Some(version) if version < TAP_RECORD_VERSION => readout.older_version += 1,
                _ => {
                    return Err(TapError::LogParse {
                        path: path.clone(),
                        source,
                    });
                }
            },
        }
    }
    Ok(readout)
}

/// The `version` field of a log line read on its own — the probe that decides
/// whether a line the full schema rejected is a tolerated older record or genuine
/// corruption.
fn probe_version(line: &str) -> Option<u32> {
    serde_json::from_str::<JsonValue>(line)
        .ok()?
        .get("version")?
        .as_u64()
        .and_then(|version| u32::try_from(version).ok())
}

/// The context a guarded tool call fires in, read off its hook payload: the session, the
/// subagent (none for the main agent), and whether that subagent is a fork, which inherits
/// the main agent's context where a fresh subagent starts without it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextScope {
    /// The session the call fires in (`session_id`).
    pub session: String,
    /// The subagent the call fires in (`agent_id`); `None` for the main agent.
    pub agent: Option<String>,
    /// The subagent's type (`agent_type`) — its definition's name, or `fork`.
    pub agent_type: Option<String>,
}

impl ContextScope {
    /// Read the scope a hook `payload` fires in.
    #[must_use]
    pub fn from_payload(payload: &JsonValue) -> Self {
        Self {
            session: builtin_kind::hook_payload_session_id(payload),
            agent: builtin_kind::hook_payload_agent_id(payload),
            agent_type: builtin_kind::hook_payload_agent_type(payload),
        }
    }

    /// Whether the call fires in a fork.
    #[must_use]
    pub fn is_fork(&self) -> bool {
        self.agent.is_some() && self.agent_type.as_deref() == Some(builtin_kind::FORK_AGENT_TYPE)
    }

    /// Whether a record from `agent` in this session is this context's own: the same
    /// agent, or the main agent's for a fork.
    fn holds(&self, agent: Option<&str>) -> bool {
        agent == self.agent.as_deref() || (agent.is_none() && self.is_fork())
    }
}

/// What the log says about a skill being in one context.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillEvidence {
    /// The skill entered this context since its last compaction.
    Present,
    /// The log records this session, but not the skill in this context since its last
    /// compaction.
    Absent,
    /// The log holds no record from this session at all — the tap is not recording it.
    Unrecorded,
}

/// Whether the log's `records` put a skill in `scope`'s context: a `Skill` call or a typed
/// command `names` accepts, in this session and context, after the context's last
/// compaction. `preloaded` is evidence held from the context's start (a subagent whose
/// definition preloads the skill), which a compaction resets like any other.
///
/// A fork reads the main agent's records as its own, so a main-agent compaction after the
/// fork resets its evidence too — a stricter reading than the fork's own context. A
/// main-agent record written after the fork reads as the fork's evidence as well.
#[must_use]
pub fn skill_evidence(
    records: &[TapRecord],
    scope: &ContextScope,
    preloaded: bool,
    names: impl Fn(&str) -> bool,
) -> SkillEvidence {
    let mut recorded = false;
    let mut present = preloaded;
    for record in records
        .iter()
        .filter(|record| record.session == scope.session)
    {
        recorded = true;
        if !scope.holds(record.agent.as_deref()) {
            continue;
        }
        match record.event {
            TapEvent::Compaction => present = false,
            TapEvent::SkillInvoked if names(&record.identity) => present = true,
            TapEvent::UserPromptExpansion if names(record.identity.trim_start_matches('/')) => {
                present = true;
            }
            TapEvent::SkillInvoked
            | TapEvent::UserPromptExpansion
            | TapEvent::InstructionsLoaded
            | TapEvent::ToolUse => {}
        }
    }
    match (recorded, present) {
        (_, true) => SkillEvidence::Present,
        (true, false) => SkillEvidence::Absent,
        (false, false) => SkillEvidence::Unrecorded,
    }
}
