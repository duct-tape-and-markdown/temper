//! Acceptance for the advisory session-start gate.
//!
//! Two surfaces of the same gate. Session-start is a **reporter of `check`, not a
//! verb**: `temper check <harness>
//! --reporter session-start` reads the path as a harness root and is driven across the
//! real process boundary (the exit code and the stdout payload are observable only
//! there) — a failing contract yields a payload carrying the verdict plus the
//! notify-and-approve instruction, a clean harness yields the quiet payload, the output
//! is valid JSON under the 10k cap, and the run exits zero regardless (advisory, never
//! blocking). The **reporter** itself (`temper::reporter`) is exercised directly through
//! the library for the cap invariant, where a synthetic flood of diagnostics is easier
//! to construct than to provoke through a harness.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::common;

use temper::check::{Announcement, Diagnostic};
use temper::drift::{BoundRow, ClauseRow, Declarations, SatisfiesRow};
use temper::reporter::{self, ADDITIONAL_CONTEXT_CAP};

/// The binary under test, located by Cargo at compile time.
const BIN: &str = env!("CARGO_BIN_EXE_temper");

/// A skill that violates a `required` clause: the uppercase `name` is outside the
/// `[a-z0-9-]` `allowed-chars` set — a failing contract.
const ERROR_SKILL: &str = "---\n\
name: Coordinate\n\
description: Use when coordinating agents across axes; not for single-axis work.\n\
---\n\
# Coordinate\n\
\n\
Drive the team through the playbook.\n";

/// Run `temper check <harness> --reporter session-start` and return `(exit-zero, parsed
/// payload)`. The session-start reporter reads the positional path as a harness root.
fn run_session_start(harness: &Path) -> (bool, serde_json::Value) {
    let run = common::check_in(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &[harness.to_str().unwrap()],
        Some("session-start"),
    );
    // The gate owns its output contract: stdout is always valid JSON.
    let payload = serde_json::from_str(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "session-start stdout must be valid JSON ({e}):\n{}",
            run.stdout
        )
    });
    (run.ok, payload)
}

/// The `additionalContext` of a gate run that must stay quiet, asserted non-vacuous
/// first: `tally` is the coverage note's own per-kind count (`"rule (1"`), so a test
/// whose verdict is an *absence* proves the member it judged was walked at all.
/// Without it the negative assertions below pass over an empty corpus — a vacuous
/// green, and the one a lock declaring nothing lands the gate in.
fn checked(hook: &serde_json::Value, tally: &str) -> String {
    let context = hook["additionalContext"]
        .as_str()
        .expect("the coverage note rides additionalContext on every run")
        .to_string();
    assert!(
        context.contains(tally),
        "the gate must have judged the member this case rests on ({tally}) — a quiet \
         verdict over zero members proves nothing; got:\n{context}"
    );
    context
}

#[test]
fn a_failing_harness_emits_the_verdict_and_exits_zero() {
    let harness = common::tmpdir("failing-src");
    common::write_skill(&harness, "coordinate", ERROR_SKILL);

    let (ok, payload) = run_session_start(&harness);

    // Advisory: a failing contract never blocks the session.
    assert!(
        ok,
        "the session-start gate must exit zero even on a failure"
    );

    let hook = &payload["hookSpecificOutput"];
    assert_eq!(hook["hookEventName"], "SessionStart");
    let context = hook["additionalContext"]
        .as_str()
        .expect("a failing contract must carry additionalContext");
    // The verdict routes through the human, and names the offending clause.
    assert!(
        context.contains("approval before continuing"),
        "the verdict must carry the notify-and-approve instruction, got:\n{context}"
    );
    assert!(
        context.contains("allowed-chars"),
        "the verdict must name the failing clause, got:\n{context}"
    );
    // Under the 10k cap.
    assert!(context.chars().count() <= ADDITIONAL_CONTEXT_CAP);
}

#[test]
fn a_clean_harness_emits_the_quiet_payload_and_exits_zero() {
    let harness = common::tmpdir("clean-src");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));

    let (ok, payload) = run_session_start(&harness);

    assert!(ok, "a clean harness must exit zero");
    let hook = &payload["hookSpecificOutput"];
    assert_eq!(hook["hookEventName"], "SessionStart");
    // A clean harness with no errors has no blocking verdict — but advisory
    // findings (like install.gate-installed, coverage notes) may surface. The quiet
    // verdict is judged over the one skill written, so pin that it was walked.
    let context = checked(hook, "skill (1");
    assert!(
        !context.contains("approval before continuing"),
        "advisory-only context must not carry the blocking verdict instruction, got: {context}"
    );
}

#[test]
fn an_authored_surface_resolves_its_satisfies_fill_with_no_blocking_findings() {
    // The inbox false positive, repro'd: a harness whose committed lock declares a
    // `required` requirement plus the `satisfies` row filling it (the real SDK-emit
    // shape a converted harness carries) must emit ZERO blocking findings at
    // session-start — session-start itself never re-imports, so the lock-declared row
    // is the sole source naming the member as a filler.
    let harness = common::tmpdir("authored-surface-src");

    // The committed landscape file a prior `import` would have discovered — the gate
    // walks the lock's governs locus straight off the harness, so the member must exist here too, not just declared in
    // the lock below.
    let rules = harness.join(".claude").join("rules");
    fs::create_dir_all(&rules).unwrap();
    fs::write(
        rules.join("rust.md"),
        "---\n\
         paths:\n\
         \x20\x20- \"src/**/*.rs\"\n\
 ---\n\
         # Rust conventions\n\
 \n\
         The engineering bar.\n",
    )
    .unwrap();

    // The gate reads the assembly's requirements, and each member's `satisfies` fill,
    // off the lock's declaration rows — the fixture stands in for a prior `import`
    // having already written both — session-start itself still never re-imports.
    common::write_lock(
        &harness,
        Declarations {
            requirements: vec![common::requirement(
                "engineering-standards",
                true,
                Some("rule"),
            )],
            satisfies: vec![SatisfiesRow {
                member: "rust".to_string(),
                requirement: "engineering-standards".to_string(),
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let (ok, payload) = run_session_start(&harness);

    // Advisory, and — the point — the required requirement resolves via the
    // lock-declared `satisfies` row, so no blocking verdict is injected.
    assert!(ok, "the session-start gate must exit zero");
    let hook = &payload["hookSpecificOutput"];
    assert_eq!(hook["hookEventName"], "SessionStart");
    let context = checked(hook, "rule (1");
    assert!(
        !context.contains("approval before continuing"),
        "the lock-declared `satisfies` must fill the requirement ⇒ no blocking verdict, got: {context}"
    );
}

#[test]
fn a_custom_kind_synthesized_from_the_lock_resolves_its_requirement_with_no_false_admissibility_finding()
 {
    // The cascade field report, repro'd: a harness whose committed lock declares a
    // custom kind (`spec`) and a `required` requirement naming it must NOT emit the
    // false `requirement.admissibility` "does not model" finding roster.rs used to
    // raise when `by_kind` carried only `skill`/`rule` — the custom kind's own row is
    // synthesized into the same corpus, so the requirement resolves against it, its
    // member is walked and counted, and the run stays quiet.
    let harness = common::tmpdir("custom-kind-lock-src");

    common::write_lock(
        &harness,
        Declarations {
            kinds: vec![common::kind_facts("spec", "specs", "*.md")],
            clauses: vec![ClauseRow {
                kind: Some("spec".to_string()),
                bound: Some(BoundRow {
                    min: None,
                    max: Some(20),
                    entry: None,
                }),
                unit: Some("lines".to_string()),
                ..common::clause("extent", "advisory")
            }],
            requirements: vec![common::requirement("spec-coverage", true, Some("spec"))],
            satisfies: vec![SatisfiesRow {
                member: "00-intent".to_string(),
                requirement: "spec-coverage".to_string(),
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    // The real member on disk, at the lock-declared `governs` locus — the gate walks
    // this straight off the harness, exactly as it does a built-in's members. Its
    // `satisfies` fill is the lock-declared row above — the real SDK-emit shape a
    // converted harness carries.
    let specs = harness.join("specs");
    fs::create_dir_all(&specs).unwrap();
    fs::write(specs.join("00-intent.md"), "# Intent\n\nThe north star.\n").unwrap();

    let (ok, payload) = run_session_start(&harness);

    assert!(ok, "the session-start gate must exit zero");
    let hook = &payload["hookSpecificOutput"];
    assert_eq!(hook["hookEventName"], "SessionStart");
    let context = checked(hook, "spec (1");
    assert!(
        !context.contains("approval before continuing"),
        "a lock-synthesized custom kind's requirement must resolve with no blocking \
         finding, got: {context}"
    );
}

#[test]
fn a_custom_kinds_required_floor_clause_blocks_a_violating_member() {
    // The other half of the fix: a custom kind's floor is no longer a no-op. Its
    // clause rows now dispatch through the same admissibility/conformance the
    // built-in loop runs, so a `required` clause the member violates fires a real
    // blocking finding — proof that conformance runs, not just that resolution does.
    let harness = common::tmpdir("custom-kind-floor-src");

    common::write_lock(
        &harness,
        Declarations {
            kinds: vec![common::kind_facts("spec", "specs", "*.md")],
            clauses: vec![ClauseRow {
                kind: Some("spec".to_string()),
                field: Some("owner".to_string()),
                ..common::clause("required", "required")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    // The on-disk member never declares `owner` — a real violation of the lock's own
    // custom-kind floor clause.
    let specs = harness.join("specs");
    fs::create_dir_all(&specs).unwrap();
    fs::write(specs.join("00-intent.md"), "# Intent\n\nThe north star.\n").unwrap();

    let (ok, payload) = run_session_start(&harness);

    assert!(
        ok,
        "the session-start gate must exit zero even on a failure"
    );
    let hook = &payload["hookSpecificOutput"];
    assert_eq!(hook["hookEventName"], "SessionStart");
    let context = hook["additionalContext"]
        .as_str()
        .expect("the violated custom-kind floor clause must carry additionalContext");
    assert!(
        context.contains("required") && context.contains("owner"),
        "the verdict must name the failing custom-kind clause, got:\n{context}"
    );
}

#[test]
fn the_install_wired_session_start_command_gates_the_full_declared_model() {
    // The install-wired SessionStart command must gate the *full* declared model — the
    // adopted lock's requirements, not built-ins alone. A `required` requirement with
    // no satisfier yields a blocking verdict, proof the wired command resolves
    // `<root>/.temper` rather than half-gating a lockless workspace and exiting green.
    let harness = common::tmpdir("install-wired-src");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));

    common::write_lock(
        &harness,
        Declarations {
            requirements: vec![common::requirement(
                "engineering-standards",
                true,
                Some("skill"),
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );

    // Drive the exact command `install` wires into the SessionStart hook, from the
    // harness root Claude Code runs it in. The command includes shell syntax (for the
    // PATH-resolvability guard), so run it through a shell as Claude Code's hooks do.
    // Substitute the test binary's path for `temper` in the command.
    let cmd = temper::install::SESSION_START_COMMAND.replace("temper", BIN);
    let output = Command::new("sh")
        .arg("-c")
        .arg(&cmd)
        .current_dir(&harness)
        .env_remove("CLAUDE_PROJECT_DIR")
        .output()
        .unwrap();

    // Advisory: session-start never blocks, always exits zero.
    assert!(
        output.status.success(),
        "the session-start command is advisory and must exit zero"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let payload: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("session-start stdout must be valid JSON ({e}):\n{stdout}"));
    let context = payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("the unfilled required requirement must carry a blocking verdict");
    assert!(
        context.contains("engineering-standards"),
        "the verdict must name the unfilled requirement — the full model gated, not \
         built-ins alone; got:\n{context}"
    );
}

#[test]
fn the_reporter_caps_additional_context_at_10k() {
    // A synthetic flood far larger than the cap — easier to construct directly
    // than to provoke through a harness, and the cap is the reporter's own
    // invariant. Each finding carries a long message so the total overruns 10k.
    let long = "x".repeat(300);
    let diagnostics: Vec<Diagnostic> = (0..1000)
        .map(|i| Diagnostic::error("required", format!("artifact-{i}"), &long))
        .collect();

    let rendered = reporter::session_start(&diagnostics, &Announcement::default());
    let payload: serde_json::Value =
        serde_json::from_str(&rendered).expect("even a capped payload is valid JSON");
    let context = payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap();

    assert_eq!(
        context.chars().count(),
        ADDITIONAL_CONTEXT_CAP,
        "an over-long verdict is truncated to exactly the cap"
    );
    // The notify-and-approve instruction leads the verdict, so truncation of a
    // long finding list never drops it.
    assert!(context.contains("approval before continuing"));
}

/// A `.claude/settings.json` whose bytes are `body` — the manifest every harness's
/// `hook` members are read out of, so a file the read refuses aborts the whole gate
/// before a single clause is judged. Written as bytes so a non-UTF-8 arm can spell one.
fn write_broken_settings(harness: &Path, body: &[u8]) {
    let settings = harness.join(".claude/settings.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(&settings, body).unwrap();
}

#[test]
fn a_harness_that_cannot_be_loaded_still_emits_the_verdict_and_exits_zero() {
    // The advisory placement's one failure mode: the load fault aborted the run before
    // any reporter, so stdout was empty — and an empty stdout is exactly the shape a
    // session reads as "temper had nothing to say". The gate "never silently passes"
    // (specs/distribution.md, "The placements and their enforcement modes") covers a
    // harness that will not load, not only a contract that will not hold.
    let harness = common::tmpdir("session-start-load-fault");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    write_broken_settings(&harness, b"{ \"hooks\": ");

    let (ok, payload) = run_session_start(&harness);

    // Still advisory: a load fault is a verdict to route through the human, not a block.
    assert!(ok, "the session-start gate exits zero on a load fault too");
    let hook = &payload["hookSpecificOutput"];
    assert_eq!(hook["hookEventName"], "SessionStart");
    let context = hook["additionalContext"]
        .as_str()
        .expect("a harness that cannot be loaded must carry additionalContext");
    // Non-vacuity: this is the blocking shape, not the clean-pass one. Without this the
    // test would pass on an advisory-only payload that never mentions the fault.
    assert!(
        context.contains("approval before continuing"),
        "a load fault is a blocking verdict, not an advisory aside, got:\n{context}"
    );
    assert!(
        context.contains("settings.json"),
        "the verdict names the file that could not be read, got:\n{context}"
    );
    assert!(
        context.contains("the contract gate did not run"),
        "the verdict says the gate never judged the contract, got:\n{context}"
    );
    assert!(context.chars().count() <= ADDITIONAL_CONTEXT_CAP);
}

#[test]
fn a_settings_file_that_is_not_utf8_names_the_decode_failure_in_the_verdict() {
    // The pin on the *chain* render. `JsonManifestError::NotUtf8` displays as
    // "<path> is not valid UTF-8" and puts every byte of detail in a `#[source]`, so a
    // verdict built from bare `Display` would name the file and nothing else. Seven
    // modules carry detail the same way; this is the one arm that would go red if the
    // lowering dropped the source chain.
    let harness = common::tmpdir("session-start-load-fault-not-utf8");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    write_broken_settings(&harness, b"{ \"hooks\": \"\xff\" }");

    let (ok, payload) = run_session_start(&harness);

    assert!(ok, "the session-start gate exits zero on a load fault too");
    let context = payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("an undecodable settings file must carry additionalContext");
    assert!(
        context.contains("is not valid UTF-8"),
        "the verdict names the decode refusal, got:\n{context}"
    );
    assert!(
        context.contains("invalid utf-8 sequence"),
        "the verdict carries the `#[source]` detail bare `Display` drops, got:\n{context}"
    );
}

/// The `additionalContext` the reporter injects for `diagnostics`.
fn injected(diagnostics: &[Diagnostic]) -> String {
    let payload: serde_json::Value = serde_json::from_str(&reporter::session_start(
        diagnostics,
        &Announcement::default(),
    ))
    .expect("the session-start payload is valid JSON");
    payload["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .expect("findings carry additionalContext")
        .to_string()
}

/// Several advisories under one clause beside one under another, each member distinct.
fn advisory_flood() -> Vec<Diagnostic> {
    let mut diagnostics: Vec<Diagnostic> = (0..5)
        .map(|i| Diagnostic::warn("skill.extent", format!("member-{i}"), "over budget"))
        .collect();
    diagnostics.push(Diagnostic::warn(
        "requirement.approved-model.count",
        "approved-model",
        "unfilled",
    ));
    diagnostics
}

#[test]
fn session_start_reports_advisory_findings_as_one_line_per_clause_with_its_count() {
    let context = injected(&advisory_flood());
    let lines: Vec<&str> = context
        .lines()
        .skip_while(|line| *line != "Advisory findings:")
        .skip(1)
        .take_while(|line| line.starts_with("  - "))
        .collect();
    assert_eq!(lines.len(), 2, "one line per clause, got:\n{context}");
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("  - [skill.extent] 5 findings")),
        "the clause line names its count, got:\n{context}"
    );
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("  - [requirement.approved-model.count] 1 finding ")),
        "a single advisory is counted singular, got:\n{context}"
    );
    assert!(
        !context.contains("member-"),
        "no advisory finding is listed member by member, got:\n{context}"
    );
}

#[test]
fn session_start_points_an_advisory_clause_line_at_temper_check() {
    let context = injected(&advisory_flood());
    let clause_lines: Vec<&str> = context
        .lines()
        .filter(|line| line.starts_with("  - ["))
        .collect();
    assert!(
        !clause_lines.is_empty(),
        "advisories render, got:\n{context}"
    );
    for line in clause_lines {
        assert!(
            line.contains("`temper check`"),
            "each clause line names the command that lists its findings: {line}"
        );
    }
}

#[test]
fn session_start_still_lists_each_blocking_finding_whole() {
    let mut diagnostics: Vec<Diagnostic> = (0..3)
        .map(|i| {
            Diagnostic::error(
                "skill.allowed-chars.name",
                format!("Blocked-{i}"),
                format!("name {i} has characters outside [a-z0-9-]"),
            )
        })
        .collect();
    diagnostics.extend(advisory_flood());
    let context = injected(&diagnostics);
    for i in 0..3 {
        let line = format!(
            "  - [skill.allowed-chars.name] Blocked-{i}: name {i} has characters outside [a-z0-9-]"
        );
        assert!(
            context.contains(&line),
            "each blocking finding arrives whole ({line}), got:\n{context}"
        );
    }
    assert!(context.contains("  - [skill.extent] 5 findings"));
}
