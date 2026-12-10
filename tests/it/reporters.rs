//! The reporter family — machine formats over one diagnostic source.
//!
//! The layers of proof. First, the library reporters ([`temper::reporter::github`]
//! / [`temper::reporter::sarif`]) are driven over a hand-built diagnostic set: the
//! `github` reporter emits one `::error`/`::warning::` workflow-command line per
//! finding carrying the rule as `title=`, and the `sarif` reporter emits a SARIF
//! 2.1.0 log with driver `temper` and one `results` entry per diagnostic with the
//! severity mapped `required`->`error` / `advisory`->`warning` and the rule as `ruleId`.
//! Both derive purely from the diagnostic set — they re-judge nothing.
//!
//! Second, a CLI-level assertion (over the real process boundary, as `tests/it/cli.rs`
//! does) pins the verdict invariant: `check --reporter sarif` on a *failing*
//! surface prints SARIF and *still exits non-zero* — a reporter reshapes
//! presentation, never the gate's exit code.
//!
//! Third, also at the CLI, the **announcement**: a run judged by an input the
//! committed harness does not carry names it — every active local member, every
//! dialed clause, every joined lock — and a run judged by the committed harness
//! alone says nothing extra. The resolved harness root rides the same channel where
//! it is not the path the invocation named, keyed as its own family on every face.
//!
//! Fourth, the one-source claim across every reporter (terminal, github,
//! SARIF, session-start): one non-empty diagnostic set, read back out of each
//! rendering, is the same finding set every time.

use crate::common;

use temper::check::{Announcement, Diagnostic};
use temper::drift::{ClauseRow, Declarations, PayloadMember};
use temper::reporter;

/// A mixed diagnostic set — one blocking error and one advisory warn — so a single
/// render exercises both severity mappings.
fn diagnostic_set() -> Vec<Diagnostic> {
    vec![
        Diagnostic::error(
            "allowed-chars",
            "Coordinate",
            "name has characters outside [a-z0-9-]",
        ),
        Diagnostic::warn("extent", "coordinate", "body is over the line budget"),
    ]
}

#[test]
fn github_emits_one_workflow_command_line_per_finding_with_the_rule_as_title() {
    let diagnostics = diagnostic_set();
    let rendered = reporter::github(&diagnostics, &Announcement::default());

    let lines: Vec<&str> = rendered.lines().collect();
    assert_eq!(
        lines.len(),
        diagnostics.len(),
        "one workflow-command line per finding, got:\n{rendered}"
    );

    // The error maps to `::error` and the warn to `::warning`, each carrying its
    // rule as the annotation `title=` and its message in the body.
    assert!(
        lines[0].starts_with("::error title=allowed-chars::"),
        "an error finding is an ::error line titled with its rule, got: {}",
        lines[0]
    );
    assert!(
        lines[0].contains("name has characters outside [a-z0-9-]"),
        "the message rides the command body, got: {}",
        lines[0]
    );
    assert!(
        lines[1].starts_with("::warning title=extent::"),
        "a warn finding is a ::warning line titled with its rule, got: {}",
        lines[1]
    );
}

#[test]
fn github_escapes_workflow_command_metacharacters() {
    // A message with a newline and a `%` must not break out of its single line.
    let diagnostics = vec![Diagnostic::error(
        "rule",
        "artifact",
        "first line\nsecond line 100%",
    )];
    let rendered = reporter::github(&diagnostics, &Announcement::default());

    assert_eq!(
        rendered.lines().count(),
        1,
        "an embedded newline is escaped, never spilled onto a new line: {rendered}"
    );
    assert!(rendered.contains("%0A"), "the newline is percent-encoded");
    assert!(
        rendered.contains("%25"),
        "the percent sign is percent-encoded"
    );
}

#[test]
fn sarif_is_valid_json_with_the_temper_driver_and_one_result_per_diagnostic() {
    let diagnostics = diagnostic_set();
    let log: serde_json::Value =
        serde_json::from_str(&reporter::sarif(&diagnostics, &Announcement::default()))
            .expect("SARIF must be valid JSON");

    assert_eq!(log["version"], "2.1.0");
    assert_eq!(
        log["runs"][0]["tool"]["driver"]["name"], "temper",
        "the SARIF driver names the tool"
    );

    let results = log["runs"][0]["results"]
        .as_array()
        .expect("results is an array");
    assert_eq!(
        results.len(),
        diagnostics.len(),
        "one results entry per diagnostic"
    );

    // The error diagnostic: ruleId from the rule, level mapped error->error,
    // message text and the artifact location all carried from the diagnostic.
    assert_eq!(results[0]["ruleId"], "allowed-chars");
    assert_eq!(results[0]["level"], "error");
    assert_eq!(
        results[0]["message"]["text"],
        "name has characters outside [a-z0-9-]"
    );
    assert_eq!(
        results[0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
        "Coordinate"
    );

    // The warn diagnostic maps warn->warning.
    assert_eq!(results[1]["ruleId"], "extent");
    assert_eq!(results[1]["level"], "warning");
}

#[test]
fn the_sarif_driver_information_uri_is_the_package_repository() {
    let repository = env!("CARGO_PKG_REPOSITORY");
    assert!(
        !repository.is_empty(),
        "the package manifest names its repository"
    );
    let log: serde_json::Value =
        serde_json::from_str(&reporter::sarif(&[], &Announcement::default())).unwrap();
    assert_eq!(
        log["runs"][0]["tool"]["driver"]["informationUri"], repository,
        "the SARIF driver links the tool to the project repository"
    );
}

#[test]
fn both_reporters_are_pure_presentations_of_the_diagnostic_set() {
    // An empty diagnostic set: github emits nothing, and sarif is still a valid
    // one-run log with an empty results array — neither invents a finding.
    assert_eq!(reporter::github(&[], &Announcement::default()), "");

    let log: serde_json::Value =
        serde_json::from_str(&reporter::sarif(&[], &Announcement::default()))
            .expect("empty SARIF is valid JSON");
    assert_eq!(log["runs"][0]["tool"]["driver"]["name"], "temper");
    assert_eq!(
        log["runs"][0]["results"]
            .as_array()
            .expect("results is an array")
            .len(),
        0,
        "no diagnostics ⇒ no results"
    );
}

#[test]
fn sarif_keys_the_resolved_harness_root_and_omits_it_when_the_run_stayed_put() {
    let announcement = Announcement {
        harness_root: Some("/repo".to_string()),
        joined_locks: vec!["/org/lock.toml".to_string()],
        ..Default::default()
    };
    let log: serde_json::Value = serde_json::from_str(&reporter::sarif(&[], &announcement))
        .expect("an announced SARIF log is valid JSON");
    let properties = &log["runs"][0]["properties"];
    assert_eq!(
        properties["harnessRoot"], "/repo",
        "the resolved root rides its own properties key, never folded into another \
         family; got:\n{properties}"
    );
    assert_eq!(properties["joinedLocks"][0], "/org/lock.toml");

    // The same bag over a run that read the root it was given: the key is absent, not
    // null — an announcement is only ever something to say.
    let announcement = Announcement {
        joined_locks: vec!["/org/lock.toml".to_string()],
        ..Default::default()
    };
    let log: serde_json::Value =
        serde_json::from_str(&reporter::sarif(&[], &announcement)).unwrap();
    let properties = &log["runs"][0]["properties"];
    assert!(
        properties.get("harnessRoot").is_none(),
        "no re-rooting ⇒ no key; got:\n{properties}"
    );
}

// --- CLI-level: presentation changes, verdict does not -----------------------

/// A skill that violates `required` clauses (uppercase `name` outside `[a-z0-9-]`,
/// and no longer equal to its directory) — a failing surface, so `check` exits
/// non-zero whichever reporter renders it.
const ERROR_SKILL: &str = "---\n\
name: Coordinate\n\
description: Use when coordinating agents across axes; not for single-axis work.\n\
---\n\
# Coordinate\n\
\n\
Drive the team through the playbook.\n";

#[test]
fn check_reporter_sarif_prints_sarif_and_still_exits_non_zero_on_a_failing_surface() {
    let harness = common::tmpdir("sarif-src");
    common::write_skill(&harness, "coordinate", ERROR_SKILL);

    // CWD is the harness root, carrying no adopted lock, so `check .` reads built-in
    // kind members live off harness disk and no ambient project assembly at the
    // process CWD — e.g. temper's own — can leak in. Mirrors the `schema`/`cli` tests'
    // isolation.
    let run = common::check_in(&harness, &["."], Some("sarif"));

    // Presentation: stdout is a valid SARIF log naming the temper driver.
    let log: serde_json::Value = serde_json::from_str(run.stdout.trim())
        .expect("--reporter sarif must print valid SARIF JSON");
    assert_eq!(log["runs"][0]["tool"]["driver"]["name"], "temper");
    assert!(
        log["runs"][0]["results"]
            .as_array()
            .expect("results is an array")
            .iter()
            .any(|r| r["level"] == "error"),
        "the failing surface's error finding is present in the SARIF results"
    );

    // Verdict: the reporter reshapes presentation, never the exit code — a failing
    // surface still exits non-zero.
    assert!(
        !run.ok,
        "check --reporter sarif on a failing surface must still exit non-zero"
    );
}

#[test]
fn check_reporter_sarif_renders_a_load_fault_as_a_result_and_still_exits_non_zero() {
    // CI's reporter is a **hard** placement, and the lowering that lets the advisory
    // session-start placement speak a load fault must leave it hard: a
    // `.claude/settings.json` the manifest read refuses still exits non-zero, and now
    // rides the SARIF results rather than only stderr — the same log a code-scanning
    // ingest reads. The twin of the failing-surface case above, over a harness that
    // never reaches a clause at all.
    let harness = common::tmpdir("sarif-load-fault");
    let settings = harness.join(".claude/settings.json");
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    std::fs::write(&settings, "{ \"hooks\": ").unwrap();

    let run = common::check_in(&harness, &["."], Some("sarif"));

    let log: serde_json::Value = serde_json::from_str(run.stdout.trim())
        .expect("a load fault must still print valid SARIF JSON");
    let results = log["runs"][0]["results"]
        .as_array()
        .expect("results is an array");
    assert_eq!(
        results.len(),
        1,
        "a load fault is the run's single diagnostic, got:\n{}",
        run.stdout
    );
    assert_eq!(results[0]["level"], "error");
    assert!(
        results[0]["message"]["text"]
            .as_str()
            .expect("a result carries message text")
            .contains("settings.json"),
        "the result names the file that could not be read, got:\n{}",
        run.stdout
    );

    assert!(
        !run.ok,
        "a harness that cannot be loaded must still exit non-zero under SARIF"
    );
}

// --- The announcement: which inputs judged this run ---------------------------

/// A dial naming a clause the shipped `skill` contract really carries, so the entry
/// reaches one and is announced — a label that reached nothing is a refusal, and
/// nothing was judged through it.
const DIAL: &str = "name = \"workstation\"\n\
\n\
[[clause]]\n\
id = \"skill.extent\"\n\
severity = \"required\"\n";

#[test]
fn a_run_announces_every_local_member_dialed_clause_and_joined_lock() {
    // A clean surface: what the run announces is independent of its verdict, so the
    // three announced inputs here are all there is to read.
    let harness = common::tmpdir("announce-all-three");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    common::write_lock(&harness, Declarations::default(), Vec::new());
    // The dial document is both thirds this machine contributes: a local member of the
    // shipped `dial` kind, and the source of the dialed clause.
    common::write_sibling(&harness, ".temper/dial.toml", DIAL);

    // An org corpus whose lock the invocation joins. It declares no clause of its own:
    // the announcement names the lock that was joined, never the clauses it carried, and
    // an empty one joined the run just the same.
    let org = common::tmpdir("announce-org");
    common::write_lock(&org, Declarations::default(), Vec::new());
    let layer = org.join(".temper").join("lock.toml");

    let run = common::check_in(
        &harness,
        &[
            "--harness",
            harness.to_str().unwrap(),
            "--layer",
            layer.to_str().unwrap(),
        ],
        Some("github"),
    );
    let announced = run.announcements().join("\n");

    assert!(
        announced.contains("local member: dial:workstation"),
        "the local member's document is uncommitted, so the run says it read it, \
         got:\n{announced}"
    );
    assert!(
        announced.contains("dialed clause: skill.extent"),
        "the machine re-weighed a clause, so the run says which, got:\n{announced}"
    );
    assert!(
        announced.contains(&format!("joined lock: {}", layer.display())),
        "the invocation joined a lock, so the run says so — spelled as the `--layer` \
         argument named it, got:\n{announced}"
    );
}

#[test]
fn a_run_judged_by_the_committed_harness_alone_announces_nothing() {
    let harness = common::tmpdir("announce-nothing");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    common::write_lock(&harness, Declarations::default(), Vec::new());

    let run = common::check_harness_in(&harness, Some("github"));

    assert!(
        run.announcements().is_empty(),
        "no local member, no dial, no joined lock ⇒ nothing beyond the committed \
         harness judged this run, and nothing extra is said:\n{}",
        run.output
    );
}

// ---- One identity, printed on both faces ---------

#[test]
fn a_clause_finding_prints_its_label_and_explain_narrates_the_same_one() {
    // The whole point of the address: read the annoying finding, read its label, and
    // find that exact label on the member's contract in `explain` — with no lookup
    // table in between. So the two faces must print one string, not two spellings.
    let harness = common::tmpdir("clause-label-faces");
    common::write_skill(&harness, "coordinate", ERROR_SKILL);
    common::write_lock(&harness, temper::drift::Declarations::default(), Vec::new());

    let findings = common::check_in(&harness, &[], Some("github")).findings();
    let charset = findings
        .iter()
        .find(|line| line.contains("characters outside"))
        .expect("the uppercase name trips the skill floor's charset clause");
    assert!(
        charset.starts_with("::error title=skill.allowed-chars.name::"),
        "the finding's diagnostic code is the clause's address, not the bare \
         predicate key, got: {charset}"
    );

    let narration = common::explain_in(&harness, "coordinate");
    assert!(
        narration.contains("skill.allowed-chars.name"),
        "`explain` narrates the governing contract's clauses by the same address the \
         finding printed, got:\n{narration}"
    );
}

/// One finding as every reporter carries it: `(severity word, rule, artifact, message)`.
type Finding = (String, String, String, String);

/// Strip ANSI SGR escapes so the terminal render reads as plain text whatever theme
/// the graphical handler picked for this host.
fn strip_ansi(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn all_four_reporters_render_the_same_non_empty_finding_set() {
    // One finding per severity, every field distinct, so a reporter that drops,
    // duplicates, or cross-wires a finding cannot still match.
    let diagnostics = vec![
        Diagnostic::error("alpha-rule", "alpha-artifact", "alpha message"),
        Diagnostic::warn("beta-rule", "beta-artifact", "beta message"),
        Diagnostic::note("gamma-rule", "gamma-artifact", "gamma message"),
    ];
    let announcement = Announcement::default();
    let word = |severity: &str| severity.to_string();
    let mut source: Vec<Finding> = vec![
        (
            word("error"),
            "alpha-rule".into(),
            "alpha-artifact".into(),
            "alpha message".into(),
        ),
        (
            word("warn"),
            "beta-rule".into(),
            "beta-artifact".into(),
            "beta message".into(),
        ),
        (
            word("note"),
            "gamma-rule".into(),
            "gamma-artifact".into(),
            "gamma message".into(),
        ),
    ];
    source.sort();
    assert!(!source.is_empty(), "the pin is over a non-empty set");

    // github: one workflow-command line per finding, `::<cmd> title=<rule>::<artifact>: <message>`.
    let mut github: Vec<Finding> = reporter::github(&diagnostics, &announcement)
        .lines()
        .map(|line| {
            let rest = line.strip_prefix("::").expect("a workflow command line");
            let (command, rest) = rest.split_once(" title=").expect("a title property");
            let (rule, body) = rest.split_once("::").expect("a command body");
            let (artifact, message) = body.split_once(": ").expect("artifact: message");
            let severity = match command {
                "error" => "error",
                "warning" => "warn",
                "notice" => "note",
                other => panic!("unexpected workflow command {other}"),
            };
            (word(severity), rule.into(), artifact.into(), message.into())
        })
        .collect();
    github.sort();

    // sarif: one result per finding.
    let log: serde_json::Value =
        serde_json::from_str(&reporter::sarif(&diagnostics, &announcement))
            .expect("SARIF is valid JSON");
    let mut sarif: Vec<Finding> = log["runs"][0]["results"]
        .as_array()
        .expect("results is an array")
        .iter()
        .map(|result| {
            let severity = match result["level"].as_str().expect("a level") {
                "error" => "error",
                "warning" => "warn",
                "note" => "note",
                other => panic!("unexpected SARIF level {other}"),
            };
            (
                word(severity),
                result["ruleId"].as_str().expect("a ruleId").into(),
                result["locations"][0]["physicalLocation"]["artifactLocation"]["uri"]
                    .as_str()
                    .expect("an artifact uri")
                    .into(),
                result["message"]["text"]
                    .as_str()
                    .expect("a message")
                    .into(),
            )
        })
        .collect();
    sarif.sort();

    // session-start: `  - [<rule>] <artifact>: <message>` bullets under a heading per
    // severity, except advisories, which collapse to `  - [<rule>] <n> finding(s) …` per
    // clause — so the pin compares them as per-clause counts of the source's warns.
    let payload: serde_json::Value =
        serde_json::from_str(&reporter::session_start(&diagnostics, &announcement))
            .expect("the session-start payload is valid JSON");
    let context = payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("a failing run injects additionalContext");
    let mut heading = "";
    let mut session: Vec<Finding> = Vec::new();
    let mut session_clauses: Vec<(String, usize)> = Vec::new();
    for line in context.lines() {
        match line {
            "Blocking findings:" => heading = "error",
            "Advisory findings:" => heading = "warn",
            "Checked:" => heading = "note",
            _ => {
                if let Some(bullet) = line.strip_prefix("  - [") {
                    let (rule, rest) = bullet.split_once("] ").expect("a bracketed rule");
                    if heading == "warn" {
                        let (count, _) = rest.split_once(' ').expect("a clause count");
                        session_clauses.push((rule.into(), count.parse().expect("a count")));
                        continue;
                    }
                    let (artifact, message) = rest.split_once(": ").expect("artifact: message");
                    assert!(!heading.is_empty(), "a bullet sits under a heading: {line}");
                    session.push((word(heading), rule.into(), artifact.into(), message.into()));
                }
            }
        }
    }
    session.sort();

    assert_eq!(github, source, "github renders the source set");
    assert_eq!(sarif, source, "sarif renders the source set");
    let (source_warn, source_whole): (Vec<Finding>, Vec<Finding>) =
        source.iter().cloned().partition(|f| f.0 == "warn");
    let mut source_clauses: Vec<(String, usize)> = Vec::new();
    for (_, rule, _, _) in &source_warn {
        match source_clauses.iter_mut().find(|(r, _)| r == rule) {
            Some((_, n)) => *n += 1,
            None => source_clauses.push((rule.clone(), 1)),
        }
    }
    source_clauses.sort();
    session_clauses.sort();
    assert!(!source_clauses.is_empty(), "the pin covers an advisory");
    assert_eq!(
        session, source_whole,
        "session-start renders the blocking and disclosed source set whole"
    );
    assert_eq!(
        session_clauses, source_clauses,
        "session-start renders each advisory clause with its count"
    );

    // terminal: miette's graphical render is prose, not a parseable record, so the
    // pin reads it per finding — every field of every source finding present, each
    // rule exactly once, and no finding beyond the source.
    let terminal = strip_ansi(&temper::check::render(&diagnostics, &announcement));
    for (_, rule, artifact, message) in &source {
        assert_eq!(
            terminal.matches(rule.as_str()).count(),
            1,
            "the terminal names {rule} once, got:\n{terminal}"
        );
        assert!(
            terminal.contains(artifact.as_str()),
            "{artifact} in:\n{terminal}"
        );
        assert!(
            terminal.contains(message.as_str()),
            "{message} in:\n{terminal}"
        );
    }
    assert_eq!(
        terminal.matches("-rule").count(),
        source.len(),
        "the terminal renders no finding beyond the source, got:\n{terminal}"
    );
}

#[test]
fn a_finding_reports_its_severity_as_required_or_advisory() {
    // The wire levels stay each format's own (SARIF `error`/`warning`); temper's word
    // for the severity is what the terminal prints and what SARIF carries beside it.
    let diagnostics = diagnostic_set();
    let announcement = Announcement::default();

    let terminal = strip_ansi(&temper::check::render(&diagnostics, &announcement));
    assert!(terminal.contains("severity: required"), "{terminal}");
    assert!(terminal.contains("severity: advisory"), "{terminal}");

    let log: serde_json::Value =
        serde_json::from_str(&reporter::sarif(&diagnostics, &announcement))
            .expect("SARIF is valid JSON");
    let results = &log["runs"][0]["results"];
    assert_eq!(results[0]["properties"]["severity"], "required");
    assert_eq!(results[1]["properties"]["severity"], "advisory");
}

// ---- Every finding points to the temper skill ---------

/// Commit a lock over `harness` that declares the `temper` skill under the gate-guide
/// role the reference pattern marks it with when `map` is set — the program's own emit,
/// so the row is the one a harness declaring the map carries — beside a skill whose
/// uppercase name fails the shipped contract, so there is a finding to point.
fn failing_harness(label: &str, map: bool) -> std::path::PathBuf {
    let harness = common::tmpdir(label);
    common::write_skill(&harness, "coordinate", ERROR_SKILL);
    let members = if map {
        // Read off the wire shape the SDK writes, `role` included.
        vec![
            serde_json::from_value::<PayloadMember>(serde_json::json!({
                "kind": "skill",
                "name": "temper",
                "role": "gate-guide",
                "fields": [
                    ["name", "temper"],
                    ["description", "Use when operating the temper gate on this harness or reading a finding."],
                ],
                "body": "# temper\n\nHow to read a finding.\n",
            }))
            .expect("a skill payload member"),
        ]
    } else {
        Vec::new()
    };
    // The skill kind's fact rides both fixtures, so the two differ by the map alone.
    common::write_lock(
        &harness,
        Declarations {
            kinds: vec![common::skill_kind_facts(None, &[])],
            ..Declarations::default()
        },
        members,
    );
    harness
}

#[test]
fn a_findings_skill_pointer_names_the_temper_skill() {
    let harness = failing_harness("map-declared", true);
    let map = ".claude/skills/temper/SKILL.md";
    assert!(
        harness.join(map).is_file(),
        "the fixture's emit projects the map where the pointer will name it"
    );

    let run = common::check_harness_in(&harness, Some("github"));
    assert!(
        !run.ok,
        "the uppercase skill fails the run:\n{}",
        run.output
    );
    assert!(
        !run.findings().is_empty(),
        "there is a finding to point, got:\n{}",
        run.output
    );
    let pointers = run.skill_pointers();
    assert_eq!(
        pointers.len(),
        1,
        "one pointer per report, never one per finding, got:\n{}",
        run.output
    );
    assert!(
        pointers[0].contains("`temper` skill") && pointers[0].contains(map),
        "the pointer names the skill and where this harness projects it, got: {}",
        pointers[0]
    );

    // The same pointer on every other face of the same run.
    let terminal = strip_ansi(&common::check_harness_in(&harness, None).output);
    assert!(
        terminal.contains("`temper` skill") && terminal.contains(map),
        "the terminal points at the map, got:\n{terminal}"
    );
    let sarif: serde_json::Value = serde_json::from_str(
        common::check_harness_in(&harness, Some("sarif"))
            .stdout
            .trim(),
    )
    .expect("SARIF is valid JSON");
    assert_eq!(
        sarif["runs"][0]["properties"]["temperSkill"]["path"], map,
        "SARIF keys the map on the run's property bag, got: {sarif}"
    );
    let payload: serde_json::Value = serde_json::from_str(
        common::check_harness_in(&harness, Some("session-start"))
            .stdout
            .trim(),
    )
    .expect("the session-start payload is valid JSON");
    let context = payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("a failing run injects additionalContext");
    let pointer_at = context
        .find("`temper` skill")
        .expect("the injected verdict points at the map");
    assert!(
        pointer_at < context.find("Blocking findings:").unwrap(),
        "the pointer leads the finding list, so a cap's cut never eats it, got:\n{context}"
    );
}

#[test]
fn a_check_finding_names_no_temper_skill_where_none_is_declared() {
    let harness = failing_harness("map-absent", false);
    for reporter in [None, Some("github"), Some("sarif"), Some("session-start")] {
        let run = common::check_harness_in(&harness, reporter);
        assert!(!run.stdout.is_empty(), "the run renders its findings");
        assert!(
            !run.stdout.contains("`temper` skill") && !run.stdout.contains("temperSkill"),
            "a pointer is only true for a reader who has the skill it names, so a \
             harness declaring no map is pointed at none ({reporter:?}), got:\n{}",
            run.stdout
        );
    }
}

#[test]
fn check_names_no_temper_skill_for_a_declared_skill_named_temper_that_the_reference_pattern_did_not_emit()
 {
    // An emit-owned `temper` skill row, projected and declared, that carries no role:
    // an author's own skill sharing the reference's name, which the pointer never names.
    let row = |role: &str| -> toml_edit::DocumentMut {
        format!(
            "[[skill]]\nname = \"temper\"\n{role}source_path = \".claude/skills/temper/SKILL.md\"\n\
             source_hash = \"00\"\nemit_hash = \"00\"\n"
        )
        .parse()
        .expect("a lock document")
    };
    assert!(
        temper::check::declared_temper_skill(&row("role = \"gate-guide\"\n")).is_some(),
        "the reader finds a skill row the reference's role marks, so the unmarked case \
         below judges a populated row"
    );
    assert!(
        temper::check::declared_temper_skill(&row("")).is_none(),
        "a `temper` skill the lock records with no role is not the findings' guide"
    );
}

// --- The announcement: shipped clauses a declared contract leaves out --------

/// A harness whose lock declares the `skill` contract as `[]` — declared, restating no
/// shipped clause — beside one clean skill, with the addresses that declaration drops.
fn skill_contract_left_empty(slug: &str) -> (std::path::PathBuf, Vec<String>) {
    let harness = common::tmpdir(slug);
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    common::write_lock(
        &harness,
        Declarations {
            assembly: vec![common::contract_marker(Some("skill"))],
            ..Declarations::default()
        },
        Vec::new(),
    );
    let shipped: Vec<String> = temper::builtin::contract("skill")
        .expect("temper ships a skill contract")
        .clauses
        .into_iter()
        .map(|clause| clause.label)
        .collect();
    assert!(
        !shipped.is_empty(),
        "the shipped skill contract has clauses"
    );
    (harness, shipped)
}

#[test]
fn check_announces_each_shipped_clause_a_declared_kind_contract_leaves_out() {
    let (harness, shipped) = skill_contract_left_empty("left-out-kind");

    let github = common::check_harness_in(&harness, Some("github"));
    let announced = github.announcements().join("\n");
    let terminal = strip_ansi(&common::check_harness_in(&harness, None).output);
    let session = common::check_harness_in(&harness, Some("session-start"));
    let context: serde_json::Value = serde_json::from_str(session.stdout.trim())
        .expect("the session-start reporter prints one JSON payload");
    let context = context["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("an announced run carries additionalContext");

    for address in &shipped {
        let line = format!("left-out shipped clause: {address}");
        assert!(
            announced.contains(&line),
            "github names `{address}`, got:\n{announced}"
        );
        assert!(
            terminal.contains(&line),
            "the terminal names `{address}`, got:\n{terminal}"
        );
        assert!(
            context.contains(&line),
            "session-start names `{address}`, got:\n{context}"
        );
    }
    assert!(
        github
            .findings()
            .iter()
            .all(|line| !line.contains("left-out")),
        "a dropped clause is an announcement, never a finding, got:\n{}",
        github.output
    );
}

#[test]
fn the_sarif_report_lists_the_shipped_clauses_a_declared_contract_leaves_out() {
    let (harness, shipped) = skill_contract_left_empty("left-out-sarif");

    let run = common::check_harness_in(&harness, Some("sarif"));
    let log: serde_json::Value =
        serde_json::from_str(run.stdout.trim()).expect("the SARIF log is valid JSON");
    let listed: Vec<&str> = log["runs"][0]["properties"]["leftOutClauses"]
        .as_array()
        .expect("the run's properties carry the left-out family")
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();
    for address in &shipped {
        assert!(
            listed.contains(&address.as_str()),
            "SARIF lists `{address}`, got: {listed:?}"
        );
    }
}

#[test]
fn check_never_announces_a_shipped_clause_restated_at_its_id_under_another_severity_as_left_out() {
    let tuned = "skill.required.name";
    let harness = common::tmpdir("left-out-tuned");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    common::write_lock(
        &harness,
        Declarations {
            assembly: vec![common::contract_marker(Some("skill"))],
            clauses: vec![ClauseRow {
                id: Some(tuned.to_string()),
                kind: Some("skill".to_string()),
                field: Some("name".to_string()),
                ..common::clause("required", "advisory")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );
    let shipped = temper::builtin::contract("skill").expect("temper ships a skill contract");
    let original = shipped
        .clauses
        .iter()
        .find(|clause| clause.label == tuned)
        .unwrap_or_else(|| panic!("the shipped skill contract carries `{tuned}`"));
    assert_eq!(
        original.severity,
        temper::contract::Severity::Required,
        "the advisory restatement must differ in severity from the shipped clause"
    );

    let announced = common::check_harness_in(&harness, Some("github"))
        .announcements()
        .join("\n");

    // Non-vacuity: the declaration still drops the clauses it does not restate.
    let dropped = shipped
        .clauses
        .iter()
        .find(|clause| clause.label != tuned)
        .expect("the shipped skill contract carries a clause beside the tuned one");
    assert!(
        announced.contains(&format!("left-out shipped clause: {}", dropped.label)),
        "an unrestated shipped clause is announced, got:\n{announced}"
    );
    assert!(
        !announced.contains(&format!("left-out shipped clause: {tuned}")),
        "a clause restated at its id is tuned, never left out, got:\n{announced}"
    );
}

#[test]
fn check_announces_no_left_out_clause_for_a_kind_whose_contract_is_not_declared() {
    // The same harness with the marker absent: silence, so the shipped contract applies
    // whole and nothing is dropped.
    let harness = common::tmpdir("left-out-undeclared");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    common::write_lock(&harness, Declarations::default(), Vec::new());

    let run = common::check_harness_in(&harness, None);
    assert!(
        !run.output.contains("left-out shipped clause"),
        "an undeclared contract drops nothing, got:\n{}",
        run.output
    );
}
