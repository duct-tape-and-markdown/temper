//! Telemetry field strand — narrate the local telemetry the tap recorded, per-event
//! counts joined to members through the corpus the gate reads, and judge a member's
//! loads against its declared load condition.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Component, Path};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::contract::LoadMoment;
use crate::extract::{Features, fold_file_id};
use crate::tap::{Population, TapEvent, TapRecord};

/// A member's declared load condition — what the field strand judges its loads against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadCondition {
    /// The moment its kind's channels load it at its placement.
    pub moment: LoadMoment,
    /// The globs its path-matching channel declares; empty where no glob holds it back.
    pub globs: Vec<String>,
    /// The directory its globs match from, project-relative: empty for the root, a nested
    /// member's own subdirectory otherwise.
    pub home: String,
    /// The kind whose load model the condition is read from.
    pub kind: String,
    /// The fact that kind cites for its load model, where it cites one.
    pub cite: Option<String>,
}

/// Each member's [`LoadCondition`], by member id; a member absent from it is not judged.
pub type LoadConditions = BTreeMap<String, LoadCondition>;

/// Event statistics for requirement-grain telemetry: (count, distinct_members, distinct_sessions, satisfiers_with_records)
type EventStats = (usize, BTreeSet<String>, BTreeSet<String>, BTreeSet<String>);

/// Extract a member ID from an InstructionsLoaded record's repo-relative file path, both
/// sides of the join derived by the one path→id folder the crate owns. The path-to-id map
/// carries every discovered unit's and emitted lock row's id, already folded from the
/// harness root (`apps/web/.claude/rules/x.md` → `apps:web:x`), so a hit is that
/// derivation read back; a miss — a path no member was read from — re-runs it against
/// the identity's own parent, the one fold base carrying no placement, so the fold
/// degrades to the documented bare stem (`.claude/rules/rust.md` → `rust`). The raw
/// identity stands only where the fold raises a [`crate::extract::UnitIdFault`]: a source
/// with no filename stem at all. A path outside the project root ([`is_off_root`]) joins
/// no member: [`None`], never a stem folded by basename.
fn normalize_instructions_loaded_identity(
    identity: &str,
    path_to_id: &BTreeMap<String, String>,
) -> Option<String> {
    if let Some(id) = path_to_id.get(identity) {
        return Some(id.clone());
    }
    if is_off_root(identity) {
        return None;
    }
    let path = Path::new(identity);
    let base = path.parent().unwrap_or(path);
    Some(fold_file_id(base, path).unwrap_or_else(|_| identity.to_string()))
}

/// Whether a load's path lies outside the project root — a scope temper does not read.
/// The reader relativizes in-tree paths against the root first, so what is still
/// absolute, or climbs out through `..`, names a file beyond it.
fn is_off_root(identity: &str) -> bool {
    let path = Path::new(identity);
    path.has_root()
        || path
            .components()
            .any(|component| component == Component::ParentDir)
}

/// Normalize a record's identity for member-index lookup: InstructionsLoaded records
/// use path-to-id normalization, a compaction names no member, and the rest use the
/// identity as-is. [`None`] for a load outside the project root or a compaction.
fn normalized_record_identity(
    record: &TapRecord,
    path_to_id: &BTreeMap<String, String>,
) -> Option<String> {
    match record.event {
        TapEvent::InstructionsLoaded => {
            normalize_instructions_loaded_identity(&record.identity, path_to_id)
        }
        TapEvent::SkillInvoked | TapEvent::UserPromptExpansion | TapEvent::ToolUse => {
            Some(record.identity.clone())
        }
        TapEvent::Compaction => None,
    }
}

/// The log's freshness stated per [`Population`], never per log: each population's
/// last record's age as of `now`, or its absence — beside the declared wiring when
/// `declared` holds, evidence and never a verdict. A log that keeps growing from one
/// population can hide another gone silent, so each is stated apart. No window is
/// declared: the reader judges the age. A record carrying no population (an older tap
/// wrote it) is counted out loud and placed in neither.
#[must_use]
pub fn freshness(records: &[TapRecord], declared: bool, now: SystemTime) -> String {
    let now = now
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let mut out = String::from("Tap populations, each by its last record's age:\n");
    for population in Population::ALL {
        let placed: Vec<&TapRecord> = records
            .iter()
            .filter(|record| record.population == Some(population))
            .collect();
        let label = population.label();
        if placed.is_empty() {
            let wiring = if declared {
                " — the lock declares tap registrations, so the declared wiring stands \
                 against an empty population"
            } else {
                ""
            };
            let _ = writeln!(out, "  • {label} — no records{wiring}");
            continue;
        }
        let count = format!(
            "{} record{}",
            placed.len(),
            crate::display::plural(placed.len())
        );
        match placed
            .iter()
            .filter_map(|record| epoch_secs(&record.ts))
            .max()
        {
            Some(last) => {
                let age = render_age(now.saturating_sub(last));
                let _ = writeln!(out, "  • {label} — last record {age} ago ({count})");
            }
            None => {
                let _ = writeln!(out, "  • {label} — {count}, none carrying a timestamp");
            }
        }
    }
    let unplaced = records
        .iter()
        .filter(|record| record.population.is_none())
        .count();
    if unplaced > 0 {
        let _ = writeln!(
            out,
            "  {unplaced} record{} carry no population (an older tap wrote {}) — counted, \
             placed in neither.",
            crate::display::plural(unplaced),
            if unplaced == 1 { "it" } else { "them" }
        );
    }
    out
}

/// An age in whole seconds, in the largest unit it fills.
fn render_age(secs: u64) -> String {
    let (count, unit) = match secs {
        0..60 => return "under a minute".to_string(),
        60..3_600 => (secs / 60, "minute"),
        3_600..86_400 => (secs / 3_600, "hour"),
        _ => (secs / 86_400, "day"),
    };
    format!(
        "{count} {unit}{}",
        crate::display::plural(usize::try_from(count).unwrap_or(usize::MAX))
    )
}

/// Seconds since the Unix epoch of a record's ISO-8601 UTC timestamp, as the tap writes
/// it (`YYYY-MM-DDTHH:MM:SS[.ffffff]Z`); [`None`] for any other spelling, an older
/// record's empty one included.
fn epoch_secs(ts: &str) -> Option<u64> {
    let (date, time) = ts.strip_suffix('Z')?.split_once('T')?;
    let mut date = date.split('-').map(str::parse::<u64>);
    let (year, month, day) = (date.next()?.ok()?, date.next()?.ok()?, date.next()?.ok()?);
    let time = time.split_once('.').map_or(time, |(whole, _)| whole);
    let mut time = time.split(':').map(str::parse::<u64>);
    let (hour, minute, second) = (time.next()?.ok()?, time.next()?.ok()?, time.next()?.ok()?);
    if year < 1970 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Days from the civil date (Howard Hinnant's `days_from_civil`), shifted so the
    // year starts in March and the leap day falls last.
    let (y, m) = if month <= 2 {
        (year - 1, month + 9)
    } else {
        (year, month - 3)
    };
    let era = y / 400;
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = (era * 146_097 + doe).checked_sub(719_468)?;
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second)
}

/// `explain`'s **field** strand — narrate the local telemetry the tap recorded for
/// `member`: its per-event counts against the denominators they range over, joined to
/// members through the same member index the gate reads, then its load conformance
/// judged against `condition`, its declared load condition. The judgment
/// never gates: no verdict enters an exit code.
///
/// An absent or empty log narrates no field strand at all — an empty string, so the
/// caller joins nothing: absent evidence is silence, not a section reading "zero". A
/// present log naming no member still narrates the strand, stating plainly that nothing
/// named it. A record an older tap wrote surfaces as a counted line, never a silent skip.
///
/// When the log is absent/empty and the lock declares tap registrations (via `has_declared_telemetry`),
/// the absence is narrated against the declared wiring, evidence of what was declared but not recorded.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn field(
    records: &[TapRecord],
    older_version: usize,
    member_index: &BTreeMap<&str, Vec<(&str, &Features)>>,
    member: &str,
    has_declared_telemetry: bool,
    path_to_id: &BTreeMap<String, String>,
    condition: Option<&LoadCondition>,
    now: SystemTime,
) -> String {
    // Absent/empty log with no declared telemetry: no evidence to narrate.
    if records.is_empty() && older_version == 0 {
        // If the lock declares tap registrations but the log is empty, narrate the absence
        // against the declared wiring.
        if has_declared_telemetry {
            let mut out = String::new();
            let _ = writeln!(out, "Member `{member}` — its local telemetry:\n");
            out.push_str(&freshness(records, true, now));
            return out;
        }
        return String::new();
    }

    // Per event: this member's count (numerator) against every lock-joined record's count
    // (denominator). A `BTreeMap` keyed by the event's documented name for stable output.
    // A record enters a denominator only when its identity names a member the lock declares
    // (through the member_index), so an event naming a tool or path no kind declares never
    // counts against the members: the join is through the lock, never a raw string tally.
    let mut tallies: BTreeMap<&'static str, (usize, usize)> = BTreeMap::new();
    let mut outside_project = 0usize;
    for record in records {
        // Normalize InstructionsLoaded identities from repo-relative paths to member IDs
        // before comparing against the member_index (which is keyed by member ID).
        let Some(normalized_identity) = normalized_record_identity(record, path_to_id) else {
            if record.event == TapEvent::InstructionsLoaded {
                outside_project += 1;
            }
            continue;
        };
        if !member_index.contains_key(normalized_identity.as_str()) {
            continue;
        }
        let entry = tallies
            .entry(crate::tap::documented_name(record.event))
            .or_default();
        entry.1 += 1;
        if normalized_identity == member {
            entry.0 += 1;
        }
    }

    let mut out = String::new();
    let _ = writeln!(out, "Member `{member}` — its local telemetry:\n");

    let named: Vec<(&str, usize, usize)> = tallies
        .iter()
        .filter(|(_, (numerator, _))| *numerator > 0)
        .map(|(label, (numerator, denominator))| (*label, *numerator, *denominator))
        .collect();
    if named.is_empty() {
        let _ = writeln!(out, "No tap event in the log names it.");
    } else {
        let _ = writeln!(
            out,
            "Tap events naming it, each counted against every event of that kind the log \
             joins to a declared member:"
        );
        for (label, numerator, denominator) in named {
            let _ = writeln!(out, "  • `{label}` — {numerator} of {denominator}");
        }
    }

    if outside_project > 0 {
        let _ = writeln!(
            out,
            "Outside the project: {outside_project} `InstructionsLoaded` record{} naming a \
             path outside the project root — a scope temper does not read, joined to no member.",
            crate::display::plural(outside_project)
        );
    }

    if older_version > 0 {
        let _ = writeln!(
            out,
            "Older records: {older_version} line{} an older tap wrote — counted, never \
             silently skipped.",
            crate::display::plural(older_version)
        );
    }

    if let Some(condition) = condition {
        out.push_str(&conformance(records, path_to_id, member, condition.moment));
        out.push_str(&provider_face(records, path_to_id, member, condition));
    }

    out.push_str(&freshness(records, has_declared_telemetry, now));
    out
}

/// A member's load conformance: the harness's half of its load condition, judged given
/// the trigger the record shows. A **launch** member is judged in each live session —
/// one whose first record is a `session_start` load and that carries a `session_start`
/// load inside the project root, the one proof the tap was live for this project from
/// the session's opening — and a live session that never loads it is a finding. An
/// **on-demand** member reports each trigger the record shows (a load's trigger path, an
/// invocation) as coverage; one with no trigger shown is unexercised, never failing.
fn conformance(
    records: &[TapRecord],
    path_to_id: &BTreeMap<String, String>,
    member: &str,
    moment: LoadMoment,
) -> String {
    let names_member = |record: &TapRecord| {
        normalized_record_identity(record, path_to_id).as_deref() == Some(member)
    };
    let mut out = String::new();
    match moment {
        LoadMoment::Launch => {
            let is_launch_load = |record: &TapRecord| {
                record.event == TapEvent::InstructionsLoaded
                    && record.reason.as_deref()
                        == Some(crate::builtin_kind::SESSION_START_LOAD_REASON)
            };
            // Per session: whether its record opens with a launch load, whether any launch
            // load lies inside the project, and whether it loaded the member. A session
            // whose launch loads all lie off-tree proves nothing about the project's tap.
            let mut sessions: BTreeMap<&str, (bool, bool, bool)> = BTreeMap::new();
            for record in records {
                let (opens, in_project, loaded) = sessions
                    .entry(record.session.as_str())
                    .or_insert((is_launch_load(record), false, false));
                if !*opens || record.event != TapEvent::InstructionsLoaded {
                    continue;
                }
                *in_project |= is_launch_load(record) && !is_off_root(&record.identity);
                *loaded |= names_member(record);
            }
            let off_tree = sessions
                .values()
                .filter(|(opens, in_project, _)| *opens && !*in_project)
                .count();
            let live: Vec<(&str, bool)> = sessions
                .into_iter()
                .filter(|(_, (opens, in_project, _))| *opens && *in_project)
                .map(|(session, (_, _, loaded))| (session, loaded))
                .collect();
            if live.is_empty() {
                let _ = writeln!(
                    out,
                    "Load conformance: declared to load at launch, but no session's record \
                     opens with a launch load in the project, so no session proves the tap was \
                     live and its launch load is unjudged."
                );
            } else {
                let loaded = live.iter().filter(|(_, loaded)| *loaded).count();
                let _ = writeln!(
                    out,
                    "Load conformance: declared to load at launch, judged in the {} session{} \
                     whose record opens with a launch load — loaded in {loaded} of {}:",
                    live.len(),
                    crate::display::plural(live.len()),
                    live.len()
                );
                if loaded == live.len() {
                    let _ = writeln!(out, "  • conforms — every live session loaded it.");
                }
                for (session, _) in live.iter().filter(|(_, loaded)| !*loaded) {
                    let _ = writeln!(
                        out,
                        "  • finding — session `{session}` opened with a launch load but \
                         never loaded it."
                    );
                }
            }
            if off_tree > 0 {
                let _ = writeln!(
                    out,
                    "  Outside the project: {off_tree} session{} whose launch loads all lie \
                     outside the project root — no proof the tap was live in this project, \
                     so left out of the judgment.",
                    crate::display::plural(off_tree)
                );
            }
        }
        LoadMoment::OnDemand => {
            // Each trigger the record shows, by spelling, with its count. `BTreeMap` for
            // stable output.
            let mut triggers: BTreeMap<String, usize> = BTreeMap::new();
            for record in records.iter().filter(|record| names_member(record)) {
                let trigger = match (record.event, &record.trigger_path) {
                    (TapEvent::InstructionsLoaded, Some(path)) => {
                        format!("a read of `{path}`")
                    }
                    (TapEvent::SkillInvoked | TapEvent::UserPromptExpansion, _) => format!(
                        "an invocation (`{}`)",
                        crate::tap::documented_name(record.event)
                    ),
                    (
                        TapEvent::InstructionsLoaded | TapEvent::ToolUse | TapEvent::Compaction,
                        _,
                    ) => continue,
                };
                *triggers.entry(trigger).or_default() += 1;
            }
            if triggers.is_empty() {
                let _ = writeln!(
                    out,
                    "Load conformance: declared to load on demand; no record shows its \
                     trigger, so it is unexercised — never a failure."
                );
                return out;
            }
            let _ = writeln!(
                out,
                "Load conformance: declared to load on demand, its load given each trigger \
                 the record shows — coverage:"
            );
            for (trigger, count) in triggers {
                let _ = writeln!(
                    out,
                    "  • triggered by {trigger} — {count} load{}",
                    crate::display::plural(count)
                );
            }
        }
    }
    out
}

/// The loads of `member` its declared condition does not admit: a load on a read its
/// globs do not match, or a load at session start its globs hold back. Each is the
/// provider face's load model disagreeing with the runtime — a finding about the face,
/// narrated with the fact its kind cites, never about the author. Empty where every load
/// is admitted or no glob holds the member back.
fn provider_face(
    records: &[TapRecord],
    path_to_id: &BTreeMap<String, String>,
    member: &str,
    condition: &LoadCondition,
) -> String {
    if condition.globs.is_empty() {
        return String::new();
    }
    let globs = condition
        .globs
        .iter()
        .map(|glob| format!("`{glob}`"))
        .collect::<Vec<_>>()
        .join(", ");
    // A glob `globset` cannot compile is treated as matching, so an unreadable pattern
    // never manufactures a disagreement.
    let unreadable = condition
        .globs
        .iter()
        .any(|glob| crate::glob::compile_glob(glob).is_none());
    let admits = |path: &str| {
        unreadable
            || crate::glob::globs_reach_from(
                Path::new(&condition.home),
                &condition.globs,
                Path::new(path),
                false,
            )
    };
    // Distinct (session, disagreement) pairs, `BTreeSet` for stable output.
    let mut findings: BTreeSet<(&str, String)> = BTreeSet::new();
    for record in records.iter().filter(|record| {
        record.event == TapEvent::InstructionsLoaded
            && normalized_record_identity(record, path_to_id).as_deref() == Some(member)
    }) {
        let disagreement = match (&record.trigger_path, record.reason.as_deref()) {
            (Some(path), _) if !admits(path) => {
                format!("loaded it on a read of `{path}`, which its globs ({globs}) do not match")
            }
            (None, Some(crate::builtin_kind::SESSION_START_LOAD_REASON)) => format!(
                "loaded it at session start, though its globs ({globs}) hold it back until a \
                 matching read"
            ),
            _ => continue,
        };
        findings.insert((record.session.as_str(), disagreement));
    }
    if findings.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Provider face: {} load{} its declared condition does not admit — the `{}` kind's \
         load model disagrees with the runtime, a finding about the face, never the author:",
        findings.len(),
        crate::display::plural(findings.len()),
        condition.kind
    );
    for (session, disagreement) in &findings {
        let _ = writeln!(out, "  • finding — session `{session}` {disagreement}.");
    }
    match &condition.cite {
        Some(cite) => {
            let _ = writeln!(
                out,
                "  The `{}` kind's load model cites: {cite}",
                condition.kind
            );
        }
        None => {
            let _ = writeln!(
                out,
                "  The `{}` kind cites no fact for its load model.",
                condition.kind
            );
        }
    }
    out
}

/// `explain`'s **field** strand for a requirement — narrate the aggregated telemetry
/// for a requirement's satisfiers: per declared event, counts of records, distinct
/// members among the satisfiers, distinct sessions, and the satisfiers with zero
/// records.
///
/// If the log is empty and no declared events are provided, returns an empty string.
/// If no records match any satisfier, reports zero-hit satisfiers and the absence.
///
/// For a satisfier-less (unfilled) requirement, joins records and reports zero-hit
/// entries over the declared member corpus (via `member_index`) instead of the empty
/// satisfier set, matching the "declared wiring against the empty log" discipline.
#[must_use]
pub fn requirement_field(
    records: &[TapRecord],
    older_version: usize,
    satisfier_ids: &[String],
    declared_events: &[String],
    member_index: &BTreeMap<&str, Vec<(&str, &Features)>>,
    path_to_id: &BTreeMap<String, String>,
    now: SystemTime,
) -> String {
    if records.is_empty() && older_version == 0 && declared_events.is_empty() {
        return String::new();
    }

    // For an unfilled requirement, report against declared members; otherwise against satisfiers.
    let use_member_index = satisfier_ids.is_empty();

    // Build a set of satisfier ids (or member ids if unfilled) for fast lookup
    let check_set: BTreeSet<String> = if use_member_index {
        member_index.keys().map(|k| k.to_string()).collect()
    } else {
        satisfier_ids.iter().cloned().collect()
    };

    // Per declared event: counts of records, distinct members, distinct sessions,
    // and (satisfiers/members) with records
    let mut event_stats: BTreeMap<String, EventStats> = BTreeMap::new();

    for declared_event in declared_events {
        event_stats.insert(
            declared_event.clone(),
            (0, BTreeSet::new(), BTreeSet::new(), BTreeSet::new()),
        );
    }

    // Aggregate records: only count those naming a member in the check set
    for record in records {
        // Normalize InstructionsLoaded identities from repo-relative paths to member IDs
        // before comparing against the check set.
        let Some(normalized_identity) = normalized_record_identity(record, path_to_id) else {
            continue;
        };
        if !check_set.contains(&normalized_identity) {
            continue;
        }
        let event_name = crate::tap::documented_name(record.event).to_string();
        if let Some((count, members, sessions, entities_with_records)) =
            event_stats.get_mut(&event_name)
        {
            *count += 1;
            members.insert(normalized_identity.clone());
            sessions.insert(record.session.clone());
            entities_with_records.insert(normalized_identity.clone());
        }
    }

    let mut out = String::new();
    let _ = writeln!(out, "Requirement — its local telemetry:\n");

    // For unfilled requirements, narrate the absence of satisfiers
    if use_member_index {
        let _ = writeln!(
            out,
            "The requirement has no satisfiers (unfilled). Telemetry counts are reported \
             against the declared member corpus:"
        );
    }

    // Collect which entities (satisfiers or members) have no records
    let entities_with_no_records: Vec<String> = if use_member_index {
        member_index
            .keys()
            .filter(|id| {
                event_stats
                    .values()
                    .all(|(_, _, _, entities_with_records)| {
                        !entities_with_records.contains(&id.to_string())
                    })
            })
            .map(|k| k.to_string())
            .collect()
    } else {
        satisfier_ids
            .iter()
            .filter(|id| {
                event_stats
                    .values()
                    .all(|(_, _, _, entities_with_records)| !entities_with_records.contains(*id))
            })
            .cloned()
            .collect()
    };

    let has_any_records = event_stats.values().any(|(count, _, _, _)| *count > 0);

    if has_any_records {
        let _ = writeln!(
            out,
            "Per declared event, tap counts and the distinct members/sessions among the requirement's {entity_label}:",
            entity_label = if use_member_index {
                "declared members"
            } else {
                "satisfiers"
            }
        );
        for (event_name, (count, members, sessions, _)) in &event_stats {
            if *count > 0 {
                let _ = writeln!(
                    out,
                    "  • `{event_name}` — {count} record{record_plural}, {} distinct member{member_plural}, {} distinct session{session_plural}",
                    members.len(),
                    sessions.len(),
                    record_plural = crate::display::plural(*count),
                    member_plural = crate::display::plural(members.len()),
                    session_plural = crate::display::plural(sessions.len())
                );
            }
        }
    } else if use_member_index {
        let _ = writeln!(
            out,
            "No tap events in the log name any of the declared members."
        );
    } else {
        let _ = writeln!(
            out,
            "No tap events in the log name any of the requirement's satisfiers."
        );
    }

    if !entities_with_no_records.is_empty() {
        if has_any_records {
            let _ = writeln!(out);
        }
        let _ = writeln!(
            out,
            "{label} with zero records: {}",
            entities_with_no_records
                .iter()
                .map(|id| format!("`{}`", id))
                .collect::<Vec<_>>()
                .join(", "),
            label = if use_member_index {
                "Declared members"
            } else {
                "Satisfiers"
            }
        );
    }

    if older_version > 0 {
        let _ = writeln!(
            out,
            "Older records: {older_version} line{} an older tap wrote — counted, never \
             silently skipped.",
            crate::display::plural(older_version)
        );
    }

    // The requirement's telemetry verifier is itself declared tap wiring.
    out.push_str(&freshness(records, true, now));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_secs_reads_the_tap_s_timestamp_spelling() {
        assert_eq!(epoch_secs("1970-01-01T00:00:00.000000Z"), Some(0));
        assert_eq!(epoch_secs("2000-03-01T00:00:00Z"), Some(951_868_800));
        assert_eq!(
            epoch_secs("2024-02-29T12:34:56.789000Z"),
            Some(1_709_210_096)
        );
        assert_eq!(epoch_secs(""), None);
        assert_eq!(epoch_secs("2024-13-01T00:00:00Z"), None);
    }

    #[test]
    fn render_age_uses_the_largest_unit_it_fills() {
        assert_eq!(render_age(5), "under a minute");
        assert_eq!(render_age(60), "1 minute");
        assert_eq!(render_age(7_200), "2 hours");
        assert_eq!(render_age(86_400 * 3 + 5), "3 days");
    }
}
