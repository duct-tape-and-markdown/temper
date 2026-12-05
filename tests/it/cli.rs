//! End-to-end CLI acceptance over the documented surface.
//!
//! Spawns the built `temper` binary via `CARGO_BIN_EXE_temper` and drives `temper
//! check --harness <path>` — the one-shot wedge that lints a raw harness directly off
//! disk, no on-ramp step — asserting the exit semantics: zero on a clean skill,
//! non-zero once a `required`-severity contract clause is violated. A
//! `--deny-advisories` case pins the strict policy.
//!
//! These checks live here (not in a `src` unit test) precisely because the exit
//! code is observable only across a real process boundary — `process::ExitCode`
//! is surfaced by `main`, not returned by the library.

use std::fs;
use std::path::Path;
use std::process::Command;

use temper::drift::{ClauseRow, Declarations};

use crate::common;

/// The binary under test, located by Cargo at compile time.
const BIN: &str = env!("CARGO_BIN_EXE_temper");

/// A skill that violates `required` clauses: the uppercase `name` is outside
/// `[a-z0-9-]` (the `allowed-chars` clause) and does not equal its directory
/// (the `name-matches-dir` clause). Both are required ⇒ a non-zero exit.
const ERROR_SKILL: &str = "---\n\
name: Coordinate\n\
description: Use when coordinating agents across axes; not for single-axis work.\n\
---\n\
# Coordinate\n\
\n\
Drive the team through the playbook.\n";

/// A skill clean but for its over-budget body: every `required` clause holds
/// (lowercase `name` matching its directory, a present short description, no
/// forbidden keys), and the only violation is the advisory `extent` budget
/// (warn). That isolates the `--deny-advisories` promotion.
fn advisory_only_skill() -> String {
    let mut body = String::from("# Coordinate\n");
    for line in 1..=600 {
        body.push_str(&format!("Line {line} of an over-budget body.\n"));
    }
    format!(
        "---\n\
name: coordinate\n\
description: Use when coordinating agents across axes; not for single-axis work.\n\
---\n\
{body}"
    )
}

/// A rule that trips no `required` clause: `paths:`-only frontmatter (Claude
/// Code's real scoping key) and a short body — the clean shape of `rust.md`.
const CLEAN_RULE: &str = "---\n\
paths:\n\
  - \"src/**/*.rs\"\n\
---\n\
# Rust conventions\n\
\n\
Prefer a clone over a lifetime fight.\n";

/// A rule that violates the `forbidden-keys` clause: a Cursor `.mdc` key
/// (`globs`) Claude Code silently ignores — the exact mistake the rule contract
/// exists to catch. That clause is `required` ⇒ a non-zero exit.
const FORBIDDEN_KEY_RULE: &str = "---\n\
globs: \"**/*.rs\"\n\
alwaysApply: true\n\
---\n\
# Rust conventions\n\
\n\
This frontmatter loads nothing in Claude Code.\n";

/// Write a one-rule harness at `<root>/.claude/rules/<name>.md` — the rule kind's
/// locus.
fn write_rule_harness(root: &Path, name: &str, rule_md: &str) {
    common::write_sibling(root, &format!(".claude/rules/{name}.md"), rule_md);
}

/// Run `temper check --harness <harness>` and return whether it exited zero.
fn check_harness_succeeds(harness: &Path) -> bool {
    common::check_harness_in(harness, None).ok
}

#[test]
fn check_is_clean_for_a_well_formed_skill() {
    let harness = common::tmpdir("clean-src");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));

    let (findings, ok) = common::check_harness(&harness);
    let checked = common::findings_for(&findings, "coverage.checked");
    assert!(
        checked.iter().any(|f| f.contains("skill (1)")),
        "the skill must be checked before its clean exit counts, got: {findings:#?}"
    );
    assert!(
        ok,
        "a clean skill must exit zero (no error-severity diagnostics), got: {findings:#?}"
    );
}

#[test]
fn check_exits_non_zero_when_an_error_rule_fires() {
    let harness = common::tmpdir("error-src");
    // Directory `coordinate` but `name: Coordinate` — trips the name's allowed-chars
    // and name-matches-dir clauses, both required severity.
    common::write_skill(&harness, "coordinate", ERROR_SKILL);

    assert!(
        !check_harness_succeeds(&harness),
        "an error-severity diagnostic must make check exit non-zero"
    );
}

#[test]
fn check_still_exits_non_zero_and_renders_a_harness_that_cannot_be_loaded() {
    // The author's terminal is a **hard** placement (specs/distribution.md, "The
    // placements and their enforcement modes"), and lowering a load fault into the
    // diagnostic set so the advisory placement can speak it must not soften it: a
    // `.claude/settings.json` the manifest read refuses still fails the run, and the
    // failure is still rendered rather than swallowed into the exit code.
    let harness = common::tmpdir("terminal-load-fault");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    let settings = harness.join(".claude/settings.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(&settings, "{ \"hooks\": ").unwrap();

    let run = common::check_harness_in(&harness, None);

    assert!(
        !run.ok,
        "a harness that cannot be loaded must still exit non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("settings.json") && run.output.contains("did not run"),
        "the terminal reporter renders the load fault, got:\n{}",
        run.output
    );
}

#[test]
fn deny_advisories_promotes_a_warn_only_run_to_a_failure() {
    let harness = common::tmpdir("advisory-src");
    // The only clause this skill violates is the advisory `extent` budget.
    common::write_skill(&harness, "coordinate", &advisory_only_skill());

    // Default policy: an advisory-only run is clean — warn does not gate.
    assert!(
        check_harness_succeeds(&harness),
        "an advisory-only violation must exit zero without --deny-advisories"
    );
    // Strict policy: --deny-advisories promotes the warn to a blocking failure.
    assert!(
        !common::check_in(
            &harness,
            &["--harness", harness.to_str().unwrap(), "--deny-advisories"],
            None
        )
        .ok,
        "an advisory-only violation must exit non-zero under --deny-advisories"
    );
}

#[test]
fn check_dispatches_the_rule_kind_to_the_rule_contract() {
    // A clean rule (`paths:`-only) trips no `required` clause ⇒ check is zero.
    let clean = common::tmpdir("rule-clean-src");
    write_rule_harness(&clean, "rust", CLEAN_RULE);
    assert!(
        check_harness_succeeds(&clean),
        "a clean rule must exit zero — the rule contract has no `required` violation"
    );

    // A forbidden Cursor key (`globs`/`alwaysApply`) trips the `forbidden-keys`
    // clause, which is `required` ⇒ check is non-zero. This proves `check`
    // dispatches the rule kind to the rule contract, not the skill one.
    let forbidden = common::tmpdir("rule-forbidden-src");
    write_rule_harness(&forbidden, "rust", FORBIDDEN_KEY_RULE);
    assert!(
        !check_harness_succeeds(&forbidden),
        "a forbidden-key rule must exit non-zero (the rule contract's required clause)"
    );
}

#[test]
fn check_harness_one_shot_lints_a_raw_harness_without_a_workspace() {
    // The zero-config wedge: a raw harness is linted directly, no `init` step, and
    // no surface workspace is written. A forbidden Cursor key trips a `required`
    // clause ⇒ non-zero, and the finding is on stdout.
    let harness = common::tmpdir("one-shot-src");
    write_rule_harness(&harness, "rust", FORBIDDEN_KEY_RULE);

    let run = common::check_harness_in(&harness, None);
    assert!(
        !run.ok,
        "check --harness must exit non-zero on a required-clause violation"
    );
    // `stdout`, not `output`: which stream the finding lands on is the assertion.
    assert!(
        run.stdout.contains("forbidden-keys"),
        "the finding must reach stdout, got:\n{}",
        run.stdout
    );
    // One-shot means no workspace ceremony: the harness is imported internally into a
    // scratch dir, so no `.temper` surface is left beside it.
    assert!(
        !harness.join(".temper").exists(),
        "check --harness must not write a surface workspace beside the harness"
    );

    // A clean harness over the same one-shot path exits zero.
    let clean = common::tmpdir("one-shot-clean");
    write_rule_harness(&clean, "rust", CLEAN_RULE);
    assert!(
        common::check_harness_in(&clean, None).ok,
        "check --harness over a clean harness must exit zero"
    );
}

#[test]
fn check_rejects_a_harness_and_workspace_together() {
    // `--harness` and the positional workspace are the two mutually-exclusive routes
    // into the gate; supplying both is a usage error, not a silent precedence pick.
    let ws = common::tmpdir("conflict-ws");
    let harness = common::tmpdir("conflict-harness");
    let run = common::check_in(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &[ws.to_str().unwrap(), "--harness", harness.to_str().unwrap()],
        None,
    );
    assert!(
        !run.ok,
        "check <workspace> --harness <path> must be a usage error"
    );
}

#[test]
fn check_resolves_the_nested_temper_for_an_explicit_harness_root() {
    // The half-gate this fix closes: an explicit harness-root argument must resolve
    // `<root>/.temper` — the adopted lock's declared requirements — the same way the
    // bare-verb default does, never read the lock from `<root>` itself (finding none)
    // while built-ins still match off disk and the run exits a silent green.
    let harness = common::tmpdir("arg-half-gate");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));

    // An adopted lock beside the harness root declaring a `required` requirement no
    // member satisfies: the full model must fail loud, a half-gate that drops the lock
    // stays (wrongly) green.
    common::write_requirements(
        &harness,
        vec![common::requirement(
            "engineering-standards",
            true,
            Some("skill"),
        )],
    );

    // The explicit harness-root argument (terminal reporter): resolves `<root>/.temper`,
    // so the unfilled required requirement fires and the run exits non-zero.
    let run = common::check_in(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &[harness.to_str().unwrap()],
        None,
    );
    let stdout = &run.stdout;
    assert!(
        !run.ok,
        "check <harness-root> must resolve the nested .temper and fail on the unfilled \
         required requirement, never silently half-gate; got:\n{stdout}"
    );
    assert!(
        stdout.contains("engineering-standards"),
        "the finding must name the unfilled requirement, got:\n{stdout}"
    );

    // The bare-verb spelling from inside the harness resolves the same lock — no arg
    // spelling produces a silent green on the half-resolved workspace.
    let bare = common::check_in(&harness, &[], None);
    assert!(
        !bare.ok,
        "a bare `check` from the harness root must fail on the same unfilled requirement"
    );
}

#[test]
fn check_announces_the_harness_root_it_resolved_and_stays_quiet_when_it_did_not_move() {
    // The workspace spelling gates against the root *enclosing* it, never the path it
    // was handed — so the run says which tree it read, and nobody reads a verdict
    // without knowing what it was a verdict about. The root spelling of the very same
    // harness resolves to itself: the common run is the quiet one.
    let harness = common::tmpdir("announce-resolved-root");
    common::write_skill(&harness, "coordinate", &common::clean_skill("coordinate"));
    common::write_lock(&harness, Declarations::default(), Vec::new());
    let workspace = harness.join(".temper");

    let rerooted = common::check_in(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &["--harness", workspace.to_str().unwrap()],
        None,
    );
    let announced = format!("harness root: {}", harness.display());
    assert!(
        rerooted.stdout.contains(&announced),
        "check --harness <root>/.temper gates against the enclosing root, so it must \
         announce `{announced}`; got:\n{}",
        rerooted.stdout
    );

    let at_root = common::check_harness_in(&harness, None);
    assert!(
        !at_root.output.contains("harness root:"),
        "the path given is the root read, so there is no re-rooting to announce; \
         got:\n{}",
        at_root.output
    );
}

/// A governed root nested one directory below `parent`, whose lock declares the one
/// rule it carries — so a judged member site keyed against anything but the named root
/// reads that rule as an undeclared document at a governed locus.
fn nested_governed_root(label: &str) -> (std::path::PathBuf, &'static str) {
    let parent = common::tmpdir(label);
    let inner = "inner";
    let root = parent.join(inner);
    common::write_sibling(&root, ".claude/rules/rust.md", PROJECTION);
    let hash = common::sha256_hex(PROJECTION.as_bytes());
    common::GuardLock::declaring("warn")
        .member("rule", "rust", ".claude/rules/rust.md", &hash, &hash)
        .write(&root);
    (parent, inner)
}

#[test]
fn check_of_a_nested_governed_root_named_from_its_parent_reports_no_declared_member_as_undeclared()
{
    let (parent, inner) = nested_governed_root("nested-root-from-parent");
    let run = common::check_in(&parent, &[inner], None);
    // Vacuity pin: the root loaded and its one declared rule was judged, so the absent
    // finding below speaks about that rule rather than about a run that judged nothing.
    assert!(
        run.ok && run.output.contains("rule (1)"),
        "the nested root must load and judge its one declared rule; got:\n{}",
        run.output
    );
    assert!(
        !run.output.contains("locus-declared"),
        "the lock declares `.claude/rules/rust.md` root-relative, so a check named from \
         the parent must key the site against the named root; got:\n{}",
        run.output
    );
}

#[test]
fn check_of_a_nested_roots_workspace_directory_named_from_its_parent_matches_check_run_inside_the_root()
 {
    let (parent, inner) = nested_governed_root("nested-workspace-from-parent");
    let root = parent.join(inner);
    let workspace = format!("{inner}/.temper");
    let from_parent = common::check_in(&parent, &[&workspace], None);
    let inside = common::check_in(&root, &["."], None);
    // Vacuity pin: both spellings loaded the root and judged its one declared rule, so
    // the agreement below is not two runs that faulted alike.
    for (spelling, run) in [("from the parent", &from_parent), ("inside", &inside)] {
        assert!(
            run.ok && run.output.contains("rule (1)"),
            "the check {spelling} must load the root and judge its one declared rule; \
             got:\n{}",
            run.output
        );
    }
    assert!(
        !from_parent.output.contains("locus-declared") && !inside.output.contains("locus-declared"),
        "neither spelling may read the declared rule as undeclared; from the parent:\n{}\n\
         inside:\n{}",
        from_parent.output,
        inside.output
    );
}

#[test]
fn self_host_check_is_clean_over_tempers_own_surface() {
    // The bootstrap proof: `temper check` over temper's
    // OWN committed surface — its `.temper/` document-carried rules plus its lock-declared
    // assembly (spec kinds, requirements) — lints clean. `CARGO_MANIFEST_DIR` is the
    // crate root; a bare `check` reads the committed surface there, read-only, so the
    // repo is never mutated (the flume `temper check (self)` gate's exact invocation).
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let run = common::check_in(repo_root, &[], None);
    // Vacuity pin: the clean verdict is judged over the members the coverage note
    // counts, so a surface that discovered nothing would pass for nothing.
    let census: usize = run
        .output
        .split("checked ")
        .nth(1)
        .and_then(|rest| rest.split(" members").next())
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| {
            panic!(
                "the self-host run must carry the coverage census; got:\n{}",
                run.output
            )
        });
    assert!(
        census > 0,
        "the self-host check must judge a populated surface; got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "temper must lint its own committed surface clean — the self-hosting finish line"
    );
}

#[test]
fn schema_kind_skill_emits_the_skill_floor_decidable_clauses() {
    // Run in a fresh CWD with no adopted lock, so the emitted schema is the pure
    // skill floor (no clause overrides) and the assertions are deterministic.
    let cwd = common::tmpdir("schema-skill");
    let output = Command::new(BIN)
        .current_dir(&cwd)
        .arg("schema")
        .arg("--kind")
        .arg("skill")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "temper schema --kind skill must exit zero"
    );

    let stdout = String::from_utf8(output.stdout).unwrap();
    // A JSON object over frontmatter.
    assert!(
        stdout.contains("\"type\": \"object\""),
        "schema must be an object schema, got:\n{stdout}"
    );
    // The skill floor requires `name` (required → required[]).
    assert!(
        stdout.contains("\"required\""),
        "the skill floor's `required` clause must project a required[] array"
    );
    // `allowed-chars` on `name` → a generated `pattern` charclass.
    assert!(
        stdout.contains("\"pattern\""),
        "the skill floor's allowed_chars clause must project a `pattern`"
    );
    // `forbidden-keys` (globs / alwaysApply) → a `not`/`required` combinator per key.
    assert!(
        stdout.contains("globs") && stdout.contains("alwaysApply"),
        "the skill floor's forbidden_keys must appear as forbidden-key combinators"
    );

    // It parses back as JSON — a well-formed schema, not just a string that looks
    // like one.
    serde_json::from_str::<serde_json::Value>(&stdout).expect("emitted schema must be valid JSON");
}

#[test]
fn schema_kind_skill_emits_guidance_as_the_docs_channel_description() {
    // The docs (hover) channel of the emitted schema: a field clause's `guidance` prose rides its JSON
    // Schema property's `description`, strictly alongside the validation keywords.
    // The embedded `skill.anthropic` built-in now carries guidance on its clauses,
    // so
    // the pure floor — no clause overrides — already exercises both channels.
    let cwd = common::tmpdir("schema-guidance");
    let output = Command::new(BIN)
        .current_dir(&cwd)
        .arg("schema")
        .arg("--kind")
        .arg("skill")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "temper schema --kind skill must exit zero"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    // Docs channel: the floor's `name` guidance rides its `description`, beside its
    // validation keywords (`maxLength`/`pattern` et al.), never mixed into them.
    assert!(
        json["properties"]["name"]["description"].is_string(),
        "the floor's name guidance must ride the property description, got:\n{stdout}"
    );
    assert_eq!(json["properties"]["name"]["maxLength"], 64);
    assert!(json["properties"]["name"]["pattern"].is_string());

    // The prose stays in the docs channel — it never became a validation keyword.
    assert!(json["properties"]["name"].get("enum").is_none());
    assert!(json["properties"]["name"].get("const").is_none());
    // Kind guidance appears at the schema root when present.
    assert!(json.get("description").is_some());
    assert!(json["description"].is_string());
}

#[test]
fn schema_without_kind_maps_every_modeled_kind() {
    let cwd = common::tmpdir("schema-all");
    let output = Command::new(BIN)
        .current_dir(&cwd)
        .arg("schema")
        .output()
        .unwrap();
    assert!(output.status.success(), "temper schema must exit zero");

    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    // A by-kind map keyed by each kind's bare row label: each resolves to its own schema.
    // The widened domain — every YAML-frontmatter builtin, not the skill/rule fossil.
    assert_eq!(json["skill"]["type"], "object");
    assert_eq!(json["rule"]["type"], "object");
    assert_eq!(json["command"]["type"], "object");
    assert_eq!(json["agent"]["type"], "object");
}

#[test]
fn a_bare_temper_explain_exits_zero() {
    let cwd = common::tmpdir("explain-bare");
    common::write_skill(&cwd, "coordinate", &common::clean_skill("coordinate"));
    let output = Command::new(BIN)
        .current_dir(&cwd)
        .arg("explain")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "a bare `temper explain` must exit zero: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("ask `temper explain kind:skill`"),
        "a bare `temper explain` prints the overview: {stdout}"
    );
}

#[test]
fn schema_kind_command_emits_an_object_schema() {
    let cwd = common::tmpdir("schema-command");
    let output = Command::new(BIN)
        .current_dir(&cwd)
        .arg("schema")
        .arg("--kind")
        .arg("command")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "temper schema --kind command must exit zero"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert_eq!(json["type"], "object");
}

#[test]
fn schema_kind_agent_emits_an_object_schema() {
    let cwd = common::tmpdir("schema-agent");
    let output = Command::new(BIN)
        .current_dir(&cwd)
        .arg("schema")
        .arg("--kind")
        .arg("agent")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "temper schema --kind agent must exit zero"
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert_eq!(json["type"], "object");
}

#[test]
fn schema_rejects_an_unknown_kind() {
    let cwd = common::tmpdir("schema-unknown");
    let status = Command::new(BIN)
        .current_dir(&cwd)
        .arg("schema")
        .arg("--kind")
        .arg("nonesuch")
        .status()
        .unwrap();
    assert!(
        !status.success(),
        "an unknown kind must be a hard error, not a silent empty schema"
    );
}

/// The subcommands `temper --help`'s "Commands:" section lists, clap's own `help` aside —
/// read off the binary, so a sweep over every verb never spells the set by hand.
fn listed_subcommands() -> Vec<String> {
    let help = Command::new(BIN).arg("--help").output().unwrap();
    assert!(help.status.success(), "temper --help must exit zero");
    let stdout = String::from_utf8(help.stdout).unwrap();
    let listed: Vec<String> = stdout
        .lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.trim().is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| *name != "help")
        .map(str::to_string)
        .collect();
    assert!(
        !listed.is_empty(),
        "temper --help carries a populated Commands section, got:\n{stdout}"
    );
    listed
}

#[test]
fn the_cli_surface_is_exactly_the_shipped_verbs() {
    // The surface: the nouns plus `guard`, `tap`, `deliver`, and `explain` — the one
    // read verb. `--help` lists exactly these.
    let mut listed = listed_subcommands();
    listed.sort();
    let mut expected = [
        "check", "emit", "install", "bundle", "schema", "guard", "tap", "deliver", "explain",
    ];
    expected.sort_unstable();
    assert_eq!(
        listed, expected,
        "temper --help must list exactly the shipped verbs"
    );

    // Every verb outside that surface is rejected as an unknown subcommand.
    for retired in [
        "init",
        "import",
        "diff",
        "session-start",
        "why",
        "requirements",
        "impact",
        "context",
    ] {
        let status = Command::new(BIN).arg(retired).arg("x").status().unwrap();
        assert!(
            !status.success(),
            "`temper {retired}` must be a rejected (unknown) subcommand"
        );
    }
}

#[test]
fn guard_reads_a_pretooluse_payload_and_acts_on_the_posture() {
    // `temper guard` reads the `PreToolUse` payload from stdin and acts at the
    // enforcement mode declared in the harness's lock. A `block` lock blocks a `.claude/` write (exit 2); a
    // non-projection write is allowed (exit 0). `warn`/`note` both allow a
    // projection write.
    let root = common::tmpdir("guard-block");
    common::GuardLock::declaring("block")
        .member("rule", "rust", ".claude/rules/rust.md", "abc", "abc")
        .write(&root);

    let (code, stderr) =
        common::run_guard(&root, &common::guard_write_payload(".claude/rules/rust.md"));
    assert_eq!(code, Some(2), "a block harness blocks a projection write");
    assert!(
        stderr.contains("temper-managed projection"),
        "the block states the managed-by message"
    );

    let (code, _stderr) = common::run_guard(&root, &common::guard_write_payload("README.md"));
    assert_eq!(
        code,
        Some(0),
        "a non-projection write is allowed even under `block`"
    );

    for mode in ["warn", "note"] {
        let root = common::tmpdir(&format!("guard-{mode}"));
        common::GuardLock::declaring(mode)
            .member("rule", "rust", ".claude/rules/rust.md", "abc", "abc")
            .write(&root);

        let (code, output) =
            common::run_guard(&root, &common::guard_write_payload(".claude/rules/rust.md"));
        assert_eq!(
            code,
            Some(0),
            "a `{mode}` harness allows a projection write"
        );
        // The two allowing modes differ only in where the finding goes, and a
        // zero-exit hook reaches the live context through `additionalContext`
        // alone — so `warn`'s finding has to be in the envelope, not on stderr.
        if mode == "warn" {
            assert!(
                common::guard_in_band(&output, "PreToolUse").contains("temper-managed projection"),
                "warn surfaces the finding in-band, got: {output}"
            );
        } else {
            assert!(
                output.is_empty(),
                "note records out-of-band only, got: {output}"
            );
        }
    }
}

/// The governed-locus binding is the root member's own `locus-declared` clause, asked
/// before any locus is bound — so the guard's verdict and `check`'s silence cannot
/// disagree about a write of an undeclared document inside a governed locus. Both arms
/// reuse the represented-lock fixture shape the posture case above writes.
#[test]
fn guard_asks_the_root_contract_before_it_binds_a_governed_locus() {
    let stray = common::guard_write_payload(".claude/rules/stray.md");
    let declared = common::guard_write_payload(".claude/rules/safety.md");

    // Bound — the lock declares no clause row at all, so `compose::root_contract`'s
    // rows-or-default rule reinstates the embedded `root.locus-declared` and the stray
    // document is denied under `block`.
    let bound = common::tmpdir("guard-locus-clause-bound");
    common::GuardLock::declaring("block")
        .member("rule", "safety", ".claude/rules/safety.md", "abc", "abc")
        .write(&bound);
    let (code, stderr) = common::run_guard(&bound, &stray);
    assert_eq!(
        code,
        Some(2),
        "the default root contract binds `locus-declared`, so block denies the stray \
         write, got: {stderr}"
    );

    // Unbound — the lock declares a kind-less `root.fresh` row and no `locus-declared`
    // one, so real rows answer the root contract and the clause simply does not bind.
    // The stray write is allowed with nothing said.
    let unbound = common::tmpdir("guard-locus-clause-unbound");
    common::GuardLock::declaring("block")
        .clause_row(ClauseRow {
            id: Some("root.fresh".to_string()),
            ..common::clause("fresh", "advisory")
        })
        .member("rule", "safety", ".claude/rules/safety.md", "abc", "abc")
        .write(&unbound);
    let (code, stderr) = common::run_guard(&unbound, &stray);
    assert_eq!(
        code,
        Some(0),
        "no `locus-declared` clause, no locus binding — the write `check` stays silent \
         about is allowed, got: {stderr}"
    );
    assert!(
        stderr.is_empty(),
        "and nothing reaches the session either, got: {stderr}"
    );

    // The narrowing reaches the undeclared-document binding and nothing else: the same
    // unbound harness still blocks a write of its own declared projection.
    let (code, stderr) = common::run_guard(&unbound, &declared);
    assert_eq!(
        code,
        Some(2),
        "the projection binding is independent of the root clause, got: {stderr}"
    );
    assert!(
        stderr.contains("temper-managed projection"),
        "and it is the projection message, got: {stderr}"
    );
}

/// The guard's **shell** edge: a `PostToolUse` payload follows a call whose writes it
/// names no path for, so the subject is the tree the call left and the judge is the
/// projection half of the root `fresh` clause — `check`'s own. A write already made cannot
/// be denied, so every mode exits zero here and `block` frames the finding as an error.
#[test]
fn guard_judges_the_tree_a_shell_call_left_at_the_post_edge() {
    for mode in ["warn", "block", "note"] {
        // A projection the lock fingerprinted and a shell call left behind — the lock's
        // `emit_hash` cannot match any bytes, so the row is drifted by construction rather
        // than by an emit this test would have to drive.
        let drifted = post_edge_harness(
            &format!("guard-post-{mode}-drifted"),
            mode,
            UNMATCHABLE,
            None,
        );
        let (code, output) =
            common::run_guard(&drifted, &common::post_tool_use_bash_payload(&drifted));
        assert_eq!(
            code,
            Some(0),
            "the write has already landed, so no mode exits non-zero at this edge, got: \
             {output}"
        );
        match mode {
            "warn" => {
                let context = common::guard_in_band(&output, "PostToolUse");
                assert!(
                    context.contains("temper-managed projection drift"),
                    "warn surfaces the drift in-band, got: {context}"
                );
                assert!(
                    context.contains(".claude/rules/rust.md"),
                    "and names the projection that moved, got: {context}"
                );
            }
            "block" => {
                let reason = common::post_edge_refusal(&output);
                assert!(
                    reason.contains("temper emit"),
                    "the refusal names the restore, got: {reason}"
                );
                assert!(
                    reason.contains(".claude/rules/rust.md"),
                    "and the projection that moved, got: {reason}"
                );
            }
            _ => assert!(
                output.is_empty(),
                "note records out-of-band only, got: {output}"
            ),
        }

        // A tree whose projection still matches the fingerprint: a pass prints nothing, at
        // every mode — the post edge is silent about the calls that changed nothing.
        let clean = post_edge_harness(
            &format!("guard-post-{mode}-clean"),
            mode,
            &common::sha256_hex(PROJECTION.as_bytes()),
            None,
        );
        let (code, output) = common::run_guard(&clean, &common::post_tool_use_bash_payload(&clean));
        assert_eq!(code, Some(0), "a clean tree allows the call, got: {output}");
        assert!(
            output.is_empty(),
            "and says nothing at `{mode}`, got: {output}"
        );
    }
}

/// The shell edge's **second** binding: a document the call left at a governed locus that
/// the lock declares no member for. The pending-write edge tests one payload `file_path`
/// against the loci; a shell payload names no path, so the post edge enumerates each
/// locus instead — and the finding it speaks is the locus judge's own, under its own
/// preamble, never the projection-drift claim its sibling half makes.
#[test]
fn the_post_edge_binds_a_document_a_shell_call_left_at_a_governed_locus() {
    for mode in ["warn", "block", "note"] {
        // A clean tree — its one declared projection still matches the fingerprint — so
        // the drift half is silent and the locus half is the only thing that can speak.
        // The stray is a document no lock row names, at the `rule` kind's governed locus.
        let root = post_edge_harness(
            &format!("guard-post-{mode}-stray"),
            mode,
            &common::sha256_hex(PROJECTION.as_bytes()),
            None,
        );
        fs::write(
            root.join(".claude").join("rules").join("stray.md"),
            "---\nname: stray\n---\n\n# Stray\n",
        )
        .unwrap();

        let (code, output) = common::run_guard(&root, &common::post_tool_use_bash_payload(&root));
        assert_eq!(
            code,
            Some(0),
            "the write has already landed, so no mode exits non-zero at this edge, got: \
             {output}"
        );
        match mode {
            "warn" => {
                let context = common::guard_in_band(&output, "PostToolUse");
                assert!(
                    context.contains("temper-governed locus"),
                    "warn surfaces the stray in-band under the locus preamble, got: \
                     {context}"
                );
                assert!(
                    context.contains(".claude/rules/stray.md"),
                    "and names the stray document it found, got: {context}"
                );
                assert!(
                    !context.contains("temper-managed projection drift"),
                    "a stray is not a fingerprinted projection that moved, so the drift \
                     claim must not be made over it, got: {context}"
                );
                assert!(
                    !context.contains(".claude/rules/rust.md"),
                    "and the declared projection beside it is named by no half, got: \
                     {context}"
                );
            }
            "block" => {
                let reason = common::post_edge_refusal(&output);
                assert!(
                    reason.contains("temper-governed locus"),
                    "the refusal speaks the locus preamble, got: {reason}"
                );
                assert!(
                    reason.contains(".claude/rules/stray.md"),
                    "and names the stray document it found, got: {reason}"
                );
            }
            _ => assert!(
                output.is_empty(),
                "note records out-of-band only, got: {output}"
            ),
        }
    }

    // Both halves at once: a drifted projection *and* a stray beside it. Each speaks under
    // its own preamble in one report — the shared surface joins the halves, never merges
    // their claims.
    let both = post_edge_harness("guard-post-both-halves", "warn", UNMATCHABLE, None);
    fs::write(
        both.join(".claude").join("rules").join("stray.md"),
        "---\nname: stray\n---\n\n# Stray\n",
    )
    .unwrap();
    let (code, output) = common::run_guard(&both, &common::post_tool_use_bash_payload(&both));
    assert_eq!(code, Some(0), "got: {output}");
    let context = common::guard_in_band(&output, "PostToolUse");
    assert!(
        context.contains("temper-managed projection drift")
            && context.contains(".claude/rules/rust.md"),
        "the drift half still speaks, got: {context}"
    );
    assert!(
        context.contains("temper-governed locus") && context.contains(".claude/rules/stray.md"),
        "and the locus half beside it, got: {context}"
    );
    // Neither preamble claims the call wrote what it names. This edge enumerates the
    // lock's projection set and the loci its kinds govern — it never reads a path off
    // the payload — so a drifted projection or a stray it finds may be any earlier
    // call's, or no call's at all. Asserted over the report both preambles share, so
    // one half cannot regain the authorship the other dropped.
    for claim in ["this call left", "this write", "this call wrote"] {
        assert!(
            !context.contains(claim),
            "the post edge states the tree's condition, never the call's authorship, but \
             it claims `{claim}`, got: {context}"
        );
    }
}

/// The locus half is opt-in at the post edge exactly as it is at the pending-write edge: a
/// lock whose real kind-less rows bind no `locus-declared` clause makes `check` silent
/// about a stray, so the guard must be silent too — at `block`, the mode that would
/// otherwise frame the finding as an error.
#[test]
fn the_post_edge_stays_silent_where_no_locus_declared_clause_binds() {
    // One real clause row answers the root contract, so the shipped default no longer
    // does and `locus-declared` simply does not bind.
    let root = post_edge_harness(
        "guard-post-locus-unbound",
        "block",
        &common::sha256_hex(PROJECTION.as_bytes()),
        Some(ClauseRow {
            id: Some("root.fresh".to_string()),
            ..common::clause("fresh", "advisory")
        }),
    );
    fs::write(
        root.join(".claude").join("rules").join("stray.md"),
        "---\nname: stray\n---\n\n# Stray\n",
    )
    .unwrap();

    let (code, output) = common::run_guard(&root, &common::post_tool_use_bash_payload(&root));
    assert_eq!(code, Some(0), "got: {output}");
    assert!(
        output.is_empty(),
        "no clause, no locus binding — the stray `check` stays silent about is not \
         refused here either, got: {output}"
    );
}

/// The post edge asks the root contract the same way the governed-locus binding does: a
/// lock whose real kind-less rows bind no `fresh` clause makes `check` silent about a
/// drifted projection, so the guard must be silent too — at `block`, the mode that would
/// otherwise frame the finding as an error.
#[test]
fn the_post_edge_stays_silent_where_no_fresh_clause_binds() {
    // One real clause row answers the root contract, so the shipped default no longer
    // does and `fresh` simply does not bind.
    let root = post_edge_harness(
        "guard-post-fresh-unbound",
        "block",
        UNMATCHABLE,
        Some(ClauseRow {
            id: Some("root.reachable".to_string()),
            ..common::clause("reachable", "advisory")
        }),
    );

    let (code, output) = common::run_guard(&root, &common::post_tool_use_bash_payload(&root));
    assert_eq!(code, Some(0), "got: {output}");
    assert!(
        output.is_empty(),
        "no clause, no finding — the drift `check` stays silent about is not refused \
         here either, got: {output}"
    );
}

/// One shell call over `root` in the main agent, or in the subagent `agent` names.
fn shell_call(root: &Path, agent: Option<&str>) -> (Option<i32>, String) {
    let mut payload: serde_json::Value =
        serde_json::from_str(&common::post_tool_use_bash_payload(root)).unwrap();
    if let Some(agent) = agent {
        payload["agent_id"] = agent.into();
    }
    common::run_guard(root, &payload.to_string())
}

/// Leave a document no lock row names at the `rule` kind's governed locus.
fn write_stray(root: &Path) {
    fs::write(
        root.join(".claude").join("rules").join("stray.md"),
        "---\nname: stray\n---\n\n# Stray\n",
    )
    .unwrap();
}

#[test]
fn a_warn_finding_standing_after_a_shell_call_is_not_surfaced_again_by_the_next_shell_call_that_leaves_it_standing()
 {
    let root = post_edge_harness("guard-told-warn", "warn", UNMATCHABLE, None);
    let (code, output) = shell_call(&root, None);
    assert_eq!(code, Some(0), "got: {output}");
    let context = common::guard_in_band(&output, "PostToolUse");
    assert!(
        context.contains(".claude/rules/rust.md"),
        "the first call surfaces the drift, got: {context}"
    );

    let (code, output) = shell_call(&root, None);
    assert_eq!(code, Some(0), "got: {output}");
    assert!(
        output.is_empty(),
        "a call that leaves the told finding standing says nothing, got: {output}"
    );
}

#[test]
fn a_block_finding_standing_after_a_shell_call_is_not_refused_again_by_the_next_shell_call_that_leaves_it_standing()
 {
    let root = post_edge_harness("guard-told-block", "block", UNMATCHABLE, None);
    let (code, output) = shell_call(&root, None);
    assert_eq!(code, Some(0), "got: {output}");
    let reason = common::post_edge_refusal(&output);
    assert!(
        reason.contains(".claude/rules/rust.md"),
        "the first call frames the drift as an error, got: {reason}"
    );

    let (code, output) = shell_call(&root, None);
    assert_eq!(code, Some(0), "got: {output}");
    assert!(
        output.is_empty(),
        "a call that leaves the told finding standing refuses nothing again, got: {output}"
    );
}

#[test]
fn a_shell_call_surfaces_only_the_finding_it_newly_raises_beside_one_already_told() {
    let root = post_edge_harness("guard-told-new-beside", "warn", UNMATCHABLE, None);
    let (_, output) = shell_call(&root, None);
    assert!(
        common::guard_in_band(&output, "PostToolUse").contains(".claude/rules/rust.md"),
        "the drift is told first, got: {output}"
    );

    write_stray(&root);
    let (code, output) = shell_call(&root, None);
    assert_eq!(code, Some(0), "got: {output}");
    let context = common::guard_in_band(&output, "PostToolUse");
    assert!(
        context.contains(".claude/rules/stray.md"),
        "the new stray surfaces, got: {context}"
    );
    assert!(
        !context.contains(".claude/rules/rust.md") && !context.contains("projection drift"),
        "the told drift beside it does not, got: {context}"
    );
}

#[test]
fn a_finding_that_clears_and_returns_is_surfaced_again_after_a_shell_call() {
    let root = post_edge_harness(
        "guard-told-clears",
        "warn",
        &common::sha256_hex(PROJECTION.as_bytes()),
        None,
    );
    write_stray(&root);
    let (_, output) = shell_call(&root, None);
    assert!(
        common::guard_in_band(&output, "PostToolUse").contains(".claude/rules/stray.md"),
        "the stray is told first, got: {output}"
    );
    let (_, output) = shell_call(&root, None);
    assert!(
        output.is_empty(),
        "and not again while it stands, got: {output}"
    );

    fs::remove_file(root.join(".claude/rules/stray.md")).unwrap();
    let (code, output) = shell_call(&root, None);
    assert_eq!(code, Some(0), "got: {output}");
    assert!(output.is_empty(), "the cleared tree passes, got: {output}");

    write_stray(&root);
    let (code, output) = shell_call(&root, None);
    assert_eq!(code, Some(0), "got: {output}");
    assert!(
        common::guard_in_band(&output, "PostToolUse").contains(".claude/rules/stray.md"),
        "the returned stray speaks again, got: {output}"
    );
}

#[test]
fn a_standing_finding_is_surfaced_again_after_a_shell_call_once_the_context_compacts() {
    let root = post_edge_harness("guard-told-compact", "warn", UNMATCHABLE, None);
    let (_, output) = shell_call(&root, None);
    assert!(!output.is_empty(), "the drift is told first");
    let (_, output) = shell_call(&root, None);
    assert!(output.is_empty(), "and not again, got: {output}");

    assert_eq!(
        common::run_deliver(&root, &common::post_compact_payload(&root)),
        Some(0)
    );
    let (code, output) = shell_call(&root, None);
    assert_eq!(code, Some(0), "got: {output}");
    assert!(
        common::guard_in_band(&output, "PostToolUse").contains(".claude/rules/rust.md"),
        "the compacted context is told the standing drift again, got: {output}"
    );
}

#[test]
fn a_standing_finding_told_to_the_main_agent_is_surfaced_to_a_subagent() {
    let root = post_edge_harness("guard-told-subagent", "warn", UNMATCHABLE, None);
    let (_, output) = shell_call(&root, None);
    assert!(!output.is_empty(), "the main agent is told the drift");

    let (code, output) = shell_call(&root, Some("sub-1"));
    assert_eq!(code, Some(0), "got: {output}");
    assert!(
        common::guard_in_band(&output, "PostToolUse").contains(".claude/rules/rust.md"),
        "the subagent's own context is told it, got: {output}"
    );
    let (_, output) = shell_call(&root, Some("sub-1"));
    assert!(output.is_empty(), "and only once, got: {output}");
}

#[test]
fn a_pre_write_block_refuses_every_failing_write_each_time_with_its_reason() {
    let root = post_edge_harness(
        "guard-pre-refuses-each",
        "block",
        &common::sha256_hex(PROJECTION.as_bytes()),
        None,
    );
    write_stray(&root);
    // The session's agent is told the stray after a shell call first.
    let (_, output) = shell_call(&root, None);
    assert!(!output.is_empty(), "the shell edge tells the stray");

    let mut pending: serde_json::Value =
        serde_json::from_str(&common::guard_write_payload(".claude/rules/stray.md")).unwrap();
    pending["session_id"] = root.to_string_lossy().into_owned().into();
    pending["hook_event_name"] = "PreToolUse".into();
    for attempt in 1..=2 {
        let (code, stderr) = common::run_guard(&root, &pending.to_string());
        assert_eq!(code, Some(2), "attempt {attempt} is refused, got: {stderr}");
        assert!(
            stderr.contains("temper-governed locus"),
            "attempt {attempt} names its reason, got: {stderr}"
        );
    }
}

/// The bytes the post-edge fixture's one projection carries on disk.
const PROJECTION: &str = "---\nname: rust\n---\n\n# Rust\n\nMatch the surrounding code.\n";

/// A hash no file's bytes can produce, so a lock row carrying it is drifted by
/// construction.
const UNMATCHABLE: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// A harness at `mode` whose lock declares one committed projection at `emit_hash` — the
/// whole fixture the shell edge needs: the enforcement mode it acts at, and one
/// fingerprinted row to re-hash against the file on disk.
///
/// `clause` is the root contract's one real row where a case needs the rows-or-default
/// rule to answer from the lock rather than the shipped default; `None` leaves the
/// default binding, which is what the drift and locus halves are judged under.
fn post_edge_harness(
    label: &str,
    mode: &str,
    emit_hash: &str,
    clause: Option<ClauseRow>,
) -> std::path::PathBuf {
    let root = common::tmpdir(label);
    common::write_sibling(&root, ".claude/rules/rust.md", PROJECTION);

    let mut lock = common::GuardLock::declaring(mode).member(
        "rule",
        "rust",
        ".claude/rules/rust.md",
        emit_hash,
        emit_hash,
    );
    if let Some(row) = clause {
        lock = lock.clause_row(row);
    }
    lock.write(&root);
    root
}

#[test]
fn guard_rejects_a_corrupt_lock_loud_and_defaults_only_on_a_missing_one() {
    // The guard reads its enforcement mode off the harness's lock. A corrupt lock —
    // unparseable TOML, or a present `mode` fact outside the closed `{note, warn,
    // block}` vocabulary — must reject loud, never silently degrade a declared `block`
    // to the default `warn`. A genuinely absent lock still
    // guards at the documented default `warn` (allow, exit 0).
    let payload = common::guard_write_payload(".claude/rules/rust.md");

    // (1) Unparseable TOML → loud, never a silent default-warn allow.
    let bad_toml = common::tmpdir("guard-corrupt-toml");
    let temper_dir = bad_toml.join(".temper");
    fs::create_dir_all(&temper_dir).unwrap();
    fs::write(temper_dir.join("lock.toml"), "this is not = = valid toml").unwrap();
    let (code, _stderr) = common::run_guard(&bad_toml, &payload);
    assert!(
        code != Some(0),
        "a corrupt (unparseable) lock must reject loud, got exit {:?}",
        code
    );

    // (2) A present but out-of-vocabulary `mode` value → loud, never degraded to warn.
    let bad_mode = common::tmpdir("guard-corrupt-mode");
    common::GuardLock::declaring("clobber").write(&bad_mode);
    let (code, stderr) = common::run_guard(&bad_mode, &payload);
    assert!(
        code != Some(0),
        "an out-of-vocabulary enforcement mode must reject loud, got exit {:?}",
        code
    );
    assert!(
        stderr.contains("clobber"),
        "the rejection names the offending value, got stderr:\n{}",
        stderr
    );

    // (3) A genuinely absent lock still guards at the default `warn` — a projection
    // write is allowed (exit 0), never blocked by the missing-lock read.
    let no_lock = common::tmpdir("guard-no-lock");
    let (code, _stderr) = common::run_guard(&no_lock, &payload);
    assert!(
        code == Some(0),
        "a missing lock keeps the default-warn allow, got exit {:?}",
        code
    );
}

#[test]
fn help_text_speaks_the_current_enforcement_vocabulary_and_layout() {
    // No user-facing help/about string may speak a `shared`/`surface` enforcement
    // mode (the vocabulary is {note, warn, block}) or cite a `specs/architecture/*`
    // path. `guard --help` must name all three modes.
    let mut all_help = String::new();
    for command in listed_subcommands() {
        let out = Command::new(BIN)
            .arg(&command)
            .arg("--help")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "`temper {command} --help` must exit zero"
        );
        all_help.push_str(&String::from_utf8(out.stdout).unwrap());
    }
    let top = Command::new(BIN).arg("--help").output().unwrap();
    assert!(top.status.success(), "temper --help must exit zero");
    all_help.push_str(&String::from_utf8(top.stdout).unwrap());

    assert!(
        !all_help.contains("specs/architecture"),
        "help text must not cite a retired specs/architecture/* path:\n{all_help}"
    );

    let guard_help = Command::new(BIN)
        .arg("guard")
        .arg("--help")
        .output()
        .unwrap();
    let guard_stdout = String::from_utf8(guard_help.stdout).unwrap();
    assert!(
        !guard_stdout.contains("shared") && !guard_stdout.contains("`surface`"),
        "`temper guard --help` must not speak the retired `shared`/`surface` mode pair, got:\n{guard_stdout}"
    );
    for mode in ["note", "warn", "block"] {
        assert!(
            guard_stdout.contains(mode),
            "`temper guard --help` must name the `{mode}` enforcement mode, got:\n{guard_stdout}"
        );
    }

    let schema_help = Command::new(BIN)
        .arg("schema")
        .arg("--help")
        .output()
        .unwrap();
    let schema_stdout = String::from_utf8(schema_help.stdout).unwrap();
    assert!(
        !schema_stdout.contains("`skill`, `rule`"),
        "`temper schema --help` must not hardcode the retired closed `skill`/`rule` kind pair, got:\n{schema_stdout}"
    );
}

/// The commit `build.rs` stamped for the build under test, read through the same env var
/// the binary was built with — so a crates.io tarball build, which carries no git
/// metadata, asserts the omission rather than failing on a commit never stamped.
const BUILD_COMMIT: Option<&str> = option_env!("TEMPER_BUILD_COMMIT");

#[test]
fn the_short_version_is_the_release_tag_and_only_the_long_form_carries_the_commit() {
    // The engine's version string is the release tag's, identical in every build of that
    // tag and in every artifact it stamps; build provenance rides the long `--version`
    // form alone. A suffix on the string itself would make a tarball build and a git build
    // of one tag disagree, so the commit reaches neither the short form nor
    // `temper::VERSION`.
    let short = version_output("-V");
    assert_eq!(
        short,
        format!("temper {}", temper::VERSION),
        "the short version form must be exactly the crate version, carrying no suffix"
    );

    let long = version_output("--version");
    assert!(
        long.contains(temper::VERSION),
        "the long version form must still carry the crate version, got: {long}"
    );

    match BUILD_COMMIT {
        Some(commit) => {
            assert!(
                long.contains(commit),
                "a build with git metadata stamps its commit into the long form, got: {long}"
            );
            assert!(
                !short.contains(commit),
                "the stamped commit must never reach the short form, got: {short}"
            );
        }
        // Nothing stamped (a released tarball): the long form carries no commit at all and
        // degrades to the short one, byte for byte.
        None => assert_eq!(
            long, short,
            "with no commit stamped the long form must degrade to the short one"
        ),
    }
}

/// `temper <flag>`'s trimmed stdout. Both version flags print and exit zero.
fn version_output(flag: &str) -> String {
    let out = Command::new(BIN).arg(flag).output().unwrap();
    assert!(out.status.success(), "`temper {flag}` must exit zero");
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}
