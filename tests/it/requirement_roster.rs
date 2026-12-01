//! End-to-end acceptance over the harness-contract roster — the set-scope
//! predicates (`count` / `unique` / `membership`), each quantified over a
//! requirement's **satisfier set**, and the member-grain ones quantified over each
//! satisfier in it.
//!
//! Drives the built `temper` binary so the whole path is pinned: a golden lock at the
//! project root carrying the declared requirements, and running the roster over the harness's live
//! skills and their authored `satisfies` opt-in. The name-`match` selector is
//! eradicated — opt-in `satisfies` is the sole fill — so a satisfier set is the
//! artifacts of a requirement's `kind` whose `satisfies` names it.
//!
//! The cases:
//! - the `count` cardinality bound quantifies over the satisfier set;
//! - the `unique` predicate quantifies over the satisfier set;
//! - the `membership` predicate draws its allowed set from a *second* satisfier set,
//!   and reads a list-valued field per element on both sides of it;
//! - a `match = {…}` key and a `[role.*]` table are inert — the manifest is never
//!   read at all, so a stray one carrying either changes nothing;
//! - the roster is itself checked (admissibility);
//! - a stray manifest declaring no roster leaves the floor outcome unchanged;
//! - a member-grain clause (`required`) bound by opt-in reaches a judge too — the
//!   quantifier is the clause's grain, not the selector's — and a kind's own
//!   member-grain clause still reports exactly once;
//! - every embedded built-in kind reaches the same satisfier corpus, not only
//!   `skill`/`rule` — a `memory` member's `satisfies` row counts toward cardinality,
//!   roster admissibility, and a `degree` bound exactly as a skill's does.

use std::fs;
use std::path::Path;

use crate::common;

use temper::compose::Verifier;
use temper::drift::{
    self, ClauseRow, Declarations, DegreeBoundRow, EdgeBoundRow, EmitOptions, RequirementRow,
    SatisfiesRow,
};

/// Compile a golden lock at `<root>/.temper/lock.toml` carrying just the declared
/// `clauses` — the SDK-emitted fixture standing in for an `expect` binding's
/// erasure (`sdk/src/declarations.ts`): the gate's per-kind contract sources its
/// clause/severity overrides from the lock's `ClauseRow` family, never a
/// re-imported manifest `[kind.*]` layer.
fn write_clauses(root: &Path, clauses: Vec<ClauseRow>) {
    common::write_lock(
        root,
        Declarations {
            clauses,
            ..Declarations::default()
        },
        Vec::new(),
    );
}

/// A skill carrying the Cursor `globs` key — the skill floor's `forbidden-keys`
/// clause forbids it at `required` severity, a
/// real, otherwise floor-clean violation to flip the verdict on.
fn skill_with_forbidden_key(name: &str) -> String {
    format!(
        "---\n\
         name: {name}\n\
         description: Use when {name} is the task at hand; not for anything else.\n\
         globs: \"**/*.rs\"\n\
         ---\n\
         # {name}\n\
         \n\
         Body.\n"
    )
}

/// Pin `requirement`'s satisfier set populated before a clean verdict over it counts. The
/// requirement is declared `required = false`, so an unfilled one is only advisory and
/// leaves `run.ok` standing: the census proves the requirement was loaded, and the
/// absent unfilled advisory proves its satisfier set was counted non-empty. `run` must
/// be under the github reporter.
fn assert_satisfiers_counted(run: &common::CheckRun, requirement: &str) {
    let findings = run.findings();
    assert!(
        common::findings_for(&findings, "coverage.checked")
            .iter()
            .any(|line| line.contains("requirement (") && !line.contains("requirement (0")),
        "the requirement must be loaded before its clean verdict counts, got:\n{}",
        run.output
    );
    let unfilled = format!("requirement `{requirement}` is unfilled");
    assert!(
        !common::findings_for(&findings, "requirement.count")
            .iter()
            .any(|line| line.contains(&unfilled)),
        "`{requirement}`'s satisfier set must be non-empty before its clean verdict counts, got:\n{}",
        run.output
    );
}

#[test]
fn a_lock_declared_clause_row_is_the_kinds_whole_contract_a_temper_toml_only_one_is_inert() {
    let root = common::tmpdir("clause-override-from-lock");
    common::write_skill(
        &root,
        "legacy-rule",
        &skill_with_forbidden_key("legacy-rule"),
    );

    // The floor's `forbidden-keys` is `required`: the `globs` key fails the run.
    let floor = common::check_in(&root, &[], None);
    assert!(
        !floor.ok,
        "the floor's required forbidden_keys must fail the run over a `globs` key, got:\n{}",
        floor.output
    );

    // The identical clause, written only in a retired-manifest `[kind.skill]`
    // layer, is inert — the manifest is never read at all any more,
    // so a stray one carrying a clause change nothing.
    common::write_retired_manifest(
        &root,
        "[kind.skill]\n\
         [[kind.skill.clause]]\n\
         severity = \"advisory\"\n\
         predicate = \"forbidden-keys\"\n\
         keys = [\"globs\", \"alwaysApply\"]\n",
    );
    let toml_only = common::check_in(&root, &[], None);
    assert!(
        !toml_only.ok,
        "a manifest-only clause must not change the verdict ⇒ still non-zero, got:\n{}",
        toml_only.output
    );

    // The lock's declared skill clause rows ARE the kind's whole contract — no
    // severity-flip layer over the embedded default. A lone advisory `forbidden-keys`
    // row (carrying its full `keys` argument, since a row lifts as a complete clause)
    // replaces the default, so the same `globs` key trips only an advisory and the run
    // passes.
    write_clauses(
        &root,
        vec![ClauseRow {
            unit: None,
            id: None,
            kind: Some("skill".to_string()),
            keys: Some(vec!["globs".to_string(), "alwaysApply".to_string()]),
            ..common::clause("forbidden-keys", "advisory")
        }],
    );
    let lock_contract = common::check_in(&root, &[], None);
    assert!(
        lock_contract.ok,
        "a lock-declared skill contract of a lone advisory clause must pass the run ⇒ zero, got:\n{}",
        lock_contract.output
    );
}

// ---- set scope: the `count` cardinality bound over the satisfier set -------

/// The `agents` requirement's `count` row bounding its satisfier-set cardinality to
/// `[min, max]` — the set-scope `count` predicate. No `required` flag rides alongside
/// (`count` is its general form). The satisfiers are the skills opting into `agents`.
fn count_band_requirement(min: usize, max: usize) -> RequirementRow {
    RequirementRow {
        clauses: vec![common::required_clause_row(
            "count",
            None,
            Some(temper::drift::CountBoundRow { min, max }),
            None,
            None,
        )],
        ..common::requirement("agents", false, Some("skill"))
    }
}

#[test]
fn a_count_band_fires_when_the_satisfier_set_is_out_of_band() {
    let root = common::tmpdir("count-over");
    // Two skills opt into `agents`; the band caps the satisfier count at one, so two
    // is out of band.
    common::write_skill(&root, "agent-one", &common::clean_skill("agent-one"));
    common::write_skill(&root, "agent-two", &common::clean_skill("agent-two"));
    common::author_satisfies(&root, "skills", "agent-one", &["agents"]);
    common::author_satisfies(&root, "skills", "agent-two", &["agents"]);
    common::write_requirements(&root, vec![count_band_requirement(0, 1)]);

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a satisfier count outside the declared band must fail the run ⇒ non-zero"
    );
    assert!(
        run.output.contains("agents")
            && run.output.contains("agent-one")
            && run.output.contains("agent-two")
            && run.output.contains("[0, 1]"),
        "the finding names the requirement, the satisfiers, and the bound, got:\n{}",
        run.output
    );

    // The one-shot `check --harness` gate over the identical already-emitted harness
    // must reach the same finding — a locked `count` clause is not two-step-only. Every
    // one-shot run in this file gates a `root` that already carries its own `.temper/`
    // surface, so it exercises the gate's surface-present branch: the lock's declared
    // requirement/satisfies rows must gate exactly as the two-step path's do.
    let harness_run = common::check_harness_in(&root, None);
    assert!(
        !harness_run.ok,
        "check --harness must also fail the run on the same out-of-band count ⇒ non-zero, got:\n{}",
        harness_run.output
    );
    assert!(
        harness_run.output.contains("agents")
            && harness_run.output.contains("agent-one")
            && harness_run.output.contains("agent-two")
            && harness_run.output.contains("[0, 1]"),
        "the one-shot gate's finding names the requirement, the satisfiers, and the bound, got:\n{}",
        harness_run.output
    );
}

#[test]
fn a_count_band_is_clean_within_bounds() {
    let root = common::tmpdir("count-ok");
    // Two skills opt into `agents`, inside a `[1, 2]` band — clean.
    common::write_skill(&root, "agent-one", &common::clean_skill("agent-one"));
    common::write_skill(&root, "agent-two", &common::clean_skill("agent-two"));
    common::author_satisfies(&root, "skills", "agent-one", &["agents"]);
    common::author_satisfies(&root, "skills", "agent-two", &["agents"]);
    common::write_requirements(&root, vec![count_band_requirement(1, 2)]);

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a satisfier count inside the band passes ⇒ zero, got:\n{}",
        run.output
    );
}

// ---- each grain: the `kind` narrowing clause `requirement.kind` sources ----

#[test]
fn a_wrong_kind_opt_in_fires_a_kind_finding_never_a_silent_exclusion() {
    let root = common::tmpdir("kind-wrong");
    // `agents` narrows to `skill`, but a `rule` also opts in via `satisfies`. The
    // satisfier set is kind-blind, so the rule is drawn in — and the each-grain
    // `kind` clause `requirement.kind` sources flags it as a finding rather than
    // silently excluding it from the set.
    common::write_skill(&root, "agent-skill", &common::clean_skill("agent-skill"));
    common::write_rule(&root, "agent-rule");
    common::author_satisfies(&root, "skills", "agent-skill", &["agents"]);
    common::author_rule_satisfies(&root, "agent-rule", &["agents"]);
    common::write_requirements(
        &root,
        vec![common::requirement("agents", false, Some("skill"))],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a wrong-kind opt-in must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("agents")
            && run.output.contains("agent-rule")
            && run.output.contains("skill"),
        "the finding names the requirement, the wrong-kind satisfier, and the declared kind, got:\n{}",
        run.output
    );
}

#[test]
fn a_kind_blind_requirement_is_filled_by_opt_ins_of_every_modeled_kind() {
    let root = common::tmpdir("kind-blind");
    // No `kind` at all: a skill and a rule both opt in, and neither is a finding —
    // a kind-blind requirement attaches no narrowing clause.
    common::write_skill(&root, "agent-skill", &common::clean_skill("agent-skill"));
    common::write_rule(&root, "agent-rule");
    common::author_satisfies(&root, "skills", "agent-skill", &["agents"]);
    common::author_rule_satisfies(&root, "agent-rule", &["agents"]);
    common::write_requirements(
        &root,
        vec![RequirementRow {
            kind: None,
            ..common::requirement("agents", false, Some("skill"))
        }],
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert_satisfiers_counted(&run, "agents");
    assert!(
        run.ok,
        "opt-ins of every modeled kind fill a kind-blind requirement ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_kind_narrowing_an_unmodeled_kind_is_inadmissible() {
    let root = common::tmpdir("kind-unmodeled");
    // A floor-clean skill opts in (coverage is satisfied), but the requirement
    // narrows to `widget` — a kind `temper` does not model at all (every embedded
    // built-in — `agent`/`command`/`skill`/`rule`/`memory` — reaches `by_kind`, so
    // this must be a name no built-in or
    // lock-declared custom kind carries) — so the each-grain clause it sources can
    // never hold for any satisfier: an admissibility finding, never a silent "can
    // never be filled" exclusion.
    common::write_skill(&root, "agent-skill", &common::clean_skill("agent-skill"));
    common::author_satisfies(&root, "skills", "agent-skill", &["agents"]);
    common::write_requirements(
        &root,
        vec![common::requirement("agents", false, Some("widget"))],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a kind clause naming an unmodeled kind must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("agents") && run.output.contains("widget"),
        "the finding names the requirement and the unmodeled kind, got:\n{}",
        run.output
    );
}

// ---- set scope: the `unique` predicate over the satisfier set --------------

/// A floor-clean skill named `name` carrying a `model:` frontmatter field — the field
/// the `unique` and `membership` predicates read. `model` is not a floor-forbidden
/// key, so the skill stays clean and the only finding a case produces is a roster one.
fn model_skill(name: &str, model: &str) -> String {
    format!(
        "---\n\
         name: {name}\n\
         description: Use when {name} is the task at hand; not for anything else.\n\
         model: {model}\n\
         ---\n\
         # {name}\n\
         \n\
         Body.\n"
    )
}

#[test]
fn a_unique_field_fires_when_two_satisfiers_share_a_value() {
    let root = common::tmpdir("unique-bad");
    // Two `agents` satisfiers share `model = opus`; `unique = ["model"]` requires each
    // distinct across the satisfier set.
    common::write_skill(&root, "agent-a", &model_skill("agent-a", "opus"));
    common::write_skill(&root, "agent-b", &model_skill("agent-b", "opus"));
    common::author_satisfies(&root, "skills", "agent-a", &["agents"]);
    common::author_satisfies(&root, "skills", "agent-b", &["agents"]);
    common::write_requirements(
        &root,
        vec![RequirementRow {
            clauses: vec![common::required_clause_row(
                "unique",
                Some("model"),
                None,
                None,
                None,
            )],
            ..common::requirement("agents", false, Some("skill"))
        }],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "two satisfiers sharing a `unique` field must fail the run ⇒ non-zero"
    );
    assert!(
        run.output.contains("agents")
            && run.output.contains("model")
            && run.output.contains("opus")
            && run.output.contains("agent-a")
            && run.output.contains("agent-b"),
        "the finding names the requirement, the field, the shared value, and the satisfiers, got:\n{}",
        run.output
    );
}

#[test]
fn a_unique_field_over_a_list_valued_satisfier_refuses_rather_than_passing() {
    let root = common::tmpdir("unique-list");
    // `model:` rides in as a YAML flow sequence, so the satisfier's whole-value
    // projection is a `FeatureValue::List` — which once contributed nothing to the
    // multiset `unique` counts, and the clause exited 0. The refusal is the author-facing
    // half: the run fails, naming the satisfier, the field and that `unique` over a
    // non-scalar is not defined. The scalar satisfier beside it collides with nobody.
    common::write_skill(&root, "agent-a", &model_skill("agent-a", "[opus, sonnet]"));
    common::write_skill(&root, "agent-b", &model_skill("agent-b", "haiku"));
    common::author_satisfies(&root, "skills", "agent-a", &["agents"]);
    common::author_satisfies(&root, "skills", "agent-b", &["agents"]);
    common::write_requirements(
        &root,
        vec![RequirementRow {
            clauses: vec![common::required_clause_row(
                "unique",
                Some("model"),
                None,
                None,
                None,
            )],
            ..common::requirement("agents", false, Some("skill"))
        }],
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "a list-valued field under `unique` must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    let reported = run.findings();
    let findings = common::findings_for(&reported, "requirement.agents.unique.model");
    assert_eq!(
        findings.len(),
        1,
        "one finding for the one list-carrying satisfier, got:\n{}",
        run.output
    );
    assert!(
        findings[0].contains("agent-a")
            && findings[0].contains("model")
            && findings[0].contains("list")
            && findings[0].contains("not defined"),
        "the finding names the member, the field, the kind, and the refusal, got:\n{}",
        run.output
    );
}

// ---- admissibility: the roster is itself checked --------------------------

#[test]
fn a_requirement_naming_an_unknown_kind_is_inadmissible() {
    let root = common::tmpdir("admit-unknown-kind");
    // A floor-clean skill opts into the requirement (so coverage is satisfied), but the
    // requirement is typed to `widget` — a kind `temper` does not model at all (every
    // embedded built-in reaches `by_kind`, so this must be a name no built-in or lock-declared custom kind carries) — so a
    // required requirement over it can never be filled.
    common::write_skill(&root, "lint-rust", &common::clean_skill("lint-rust"));
    common::author_satisfies(&root, "skills", "lint-rust", &["releaser"]);
    common::write_requirements(
        &root,
        vec![RequirementRow {
            required: true,
            ..common::requirement("releaser", false, Some("widget"))
        }],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a required requirement over an unmodeled kind must fail the run ⇒ non-zero"
    );
    assert!(
        run.output.contains("releaser")
            && run.output.contains("widget")
            && run.output.contains("never be filled"),
        "the finding names the requirement, the kind, and that it can never be filled, got:\n{}",
        run.output
    );
}

#[test]
fn a_requirement_with_a_dangling_script_verifier_is_inadmissible() {
    let root = common::tmpdir("admit-dangling-verifier");
    // Coverage is clean (a satisfier opts in); the sole fault is a script verifier
    // naming a path that does not exist under the root.
    common::write_skill(&root, "plan-tasks", &common::clean_skill("plan-tasks"));
    common::author_satisfies(&root, "skills", "plan-tasks", &["planner"]);
    common::write_requirements(
        &root,
        vec![RequirementRow {
            required: true,
            verifier: Some(Verifier::Script {
                path: "tests/does-not-exist.rs".to_string(),
            }),
            ..common::requirement("planner", false, Some("skill"))
        }],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a requirement with a dangling script verifier must fail the run ⇒ non-zero"
    );
    assert!(
        run.output.contains("planner")
            && run.output.contains("verifier")
            && run.output.contains("tests/does-not-exist.rs"),
        "the finding names the requirement and the dangling verifier path, got:\n{}",
        run.output
    );
}

#[test]
fn a_roster_whose_verifiers_all_resolve_passes() {
    let root = common::tmpdir("admit-clean");
    common::write_skill(&root, "plan-tasks", &common::clean_skill("plan-tasks"));
    common::author_satisfies(&root, "skills", "plan-tasks", &["planner"]);

    // A script verifier path that exists under the root — nothing else for
    // admissibility to reject. Both species round-trip through the lock row on the
    // way in, so a clean parse of either is proof the wire shape holds.
    fs::write(root.join("plan.rs"), "// a present verifier\n").unwrap();
    common::write_requirements(
        &root,
        vec![RequirementRow {
            required: true,
            verifier: Some(Verifier::Script {
                path: "plan.rs".to_string(),
            }),
            ..common::requirement("planner", false, Some("skill"))
        }],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a fully-resolving roster passes admissibility ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_telemetry_verifier_naming_a_documented_event_is_admissible() {
    let root = common::tmpdir("admit-telemetry-ok");
    // Coverage is clean; the telemetry verifier names documented harness events,
    // which resolve against the name set (no base-dir path), so the run is clean.
    // The verifier round-trips through the lock row on the way in.
    common::write_skill(&root, "plan-tasks", &common::clean_skill("plan-tasks"));
    common::author_satisfies(&root, "skills", "plan-tasks", &["planner"]);
    common::write_requirements(
        &root,
        vec![RequirementRow {
            required: true,
            verifier: Some(Verifier::Telemetry {
                events: vec!["SkillInvoked".to_string(), "ToolUse".to_string()],
            }),
            ..common::requirement("planner", false, Some("skill"))
        }],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a telemetry verifier over documented events passes admissibility ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_lock_declaring_a_review_verifier_checks_clean() {
    let root = common::tmpdir("admit-review-ok");
    // A review names its reader in prose — carried, never judged — so the gate has
    // nothing to resolve and the run is clean. It reaches the engine off the lock row.
    common::write_skill(&root, "plan-tasks", &common::clean_skill("plan-tasks"));
    common::author_satisfies(&root, "skills", "plan-tasks", &["planner"]);
    common::write_requirements(
        &root,
        vec![RequirementRow {
            required: true,
            verifier: Some(Verifier::Review {
                prose: "a reviewer at the diff confirms the plan names its tasks".to_string(),
            }),
            ..common::requirement("planner", false, Some("skill"))
        }],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a review verifier is admissible as declared ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_telemetry_verifier_naming_an_undocumented_event_is_inadmissible() {
    let root = common::tmpdir("admit-telemetry-bad");
    // Coverage is clean; the sole fault is a telemetry verifier naming an event no
    // documented harness event carries — a silent no-op the tap never records.
    common::write_skill(&root, "plan-tasks", &common::clean_skill("plan-tasks"));
    common::author_satisfies(&root, "skills", "plan-tasks", &["planner"]);
    common::write_requirements(
        &root,
        vec![RequirementRow {
            required: true,
            verifier: Some(Verifier::Telemetry {
                events: vec!["NotAnEvent".to_string()],
            }),
            ..common::requirement("planner", false, Some("skill"))
        }],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a telemetry verifier naming an undocumented event must fail the run ⇒ non-zero"
    );
    assert!(
        run.output.contains("planner")
            && run.output.contains("NotAnEvent")
            && run.output.contains("no-op"),
        "the finding names the requirement, the undocumented event, and the silent no-op, got:\n{}",
        run.output
    );
}

// ---- set scope: the `membership` roster predicate --------------------------

/// The `agents` + `approved-model` requirement rows: `agents` constrains each
/// satisfier's `model` to the `model` feature drawn from the `approved-model`
/// satisfier set (S₂) — the set-scope `membership` predicate, with a corpus-derived
/// allowed set. `target` names a *declared* requirement, so the approved skills'
/// `satisfies` link resolves, leaving membership the only gate these cases exercise.
fn membership_requirements() -> Vec<RequirementRow> {
    vec![
        RequirementRow {
            clauses: vec![common::required_clause_row(
                "membership",
                Some("model"),
                None,
                Some("approved-model"),
                None,
            )],
            ..common::requirement("agents", false, Some("skill"))
        },
        common::requirement("approved-model", false, Some("skill")),
    ]
}

#[test]
fn a_membership_requirement_fires_when_a_satisfier_is_outside_the_derived_set() {
    let root = common::tmpdir("membership-bad");
    // The approved set draws `{ opus }` from the lone `approved-model` satisfier; the
    // `agent-gpt` satisfier declares `gpt`, which is not in it.
    common::write_skill(&root, "agent-gpt", &model_skill("agent-gpt", "gpt"));
    common::write_skill(
        &root,
        "approved-opus",
        &model_skill("approved-opus", "opus"),
    );
    common::author_satisfies(&root, "skills", "agent-gpt", &["agents"]);
    common::author_satisfies(&root, "skills", "approved-opus", &["approved-model"]);
    common::write_requirements(&root, membership_requirements());

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a satisfier whose field falls outside the S₂-derived set must fail the run ⇒ non-zero"
    );
    assert!(
        run.output.contains("agents")
            && run.output.contains("agent-gpt")
            && run.output.contains("gpt"),
        "the finding names the requirement, the offending satisfier, and the non-member value, got:\n{}",
        run.output
    );
}

#[test]
fn a_membership_requirement_is_clean_when_every_satisfier_is_a_member() {
    let root = common::tmpdir("membership-ok");
    // The `agent-opus` satisfier's `model` is drawn from the approved set `{ opus }`,
    // so membership is satisfied and the whole run is clean.
    common::write_skill(&root, "agent-opus", &model_skill("agent-opus", "opus"));
    common::write_skill(
        &root,
        "approved-opus",
        &model_skill("approved-opus", "opus"),
    );
    common::author_satisfies(&root, "skills", "agent-opus", &["agents"]);
    common::author_satisfies(&root, "skills", "approved-opus", &["approved-model"]);
    common::write_requirements(&root, membership_requirements());

    let run = common::check_in(&root, &[], Some("github"));
    assert_satisfiers_counted(&run, "agents");
    assert!(
        run.ok,
        "every satisfier drawn from the derived set passes ⇒ zero, got:\n{}",
        run.output
    );
}

/// A floor-clean skill named `name` carrying a `models:` frontmatter field spelled
/// exactly as `models` gives it — a YAML flow sequence (`[opus, haiku]`) or a bare
/// scalar (`sonnet`), the two shapes one `membership` clause reads over. An unknown key
/// on the skill surface folds into the same feature map, so a sequence rides in as a
/// `FeatureValue::List` and the skill stays floor-clean either way.
fn models_skill(name: &str, models: &str) -> String {
    format!(
        "---\n\
         name: {name}\n\
         description: Use when {name} is the task at hand; not for anything else.\n\
         models: {models}\n\
         ---\n\
         # {name}\n\
         \n\
         Body.\n"
    )
}

/// The `membership` rows over the plural `models` field — the same two requirements
/// [`membership_requirements`] declares, addressing the list-valued feature.
fn plural_membership_requirements() -> Vec<RequirementRow> {
    vec![
        RequirementRow {
            clauses: vec![common::required_clause_row(
                "membership",
                Some("models"),
                None,
                Some("approved-model"),
                None,
            )],
            ..common::requirement("agents", false, Some("skill"))
        },
        common::requirement("approved-model", false, Some("skill")),
    ]
}

/// Write the two-satisfier approved set every plural case draws from: one satisfier
/// declaring a list, one declaring a scalar, both flattened into the allowed set —
/// `{ opus, haiku, sonnet }`.
fn write_plural_approved_set(root: &Path) {
    common::write_skill(
        root,
        "approved-pair",
        &models_skill("approved-pair", "[opus, haiku]"),
    );
    common::write_skill(
        root,
        "approved-sonnet",
        &models_skill("approved-sonnet", "sonnet"),
    );
    common::author_satisfies(root, "skills", "approved-pair", &["approved-model"]);
    common::author_satisfies(root, "skills", "approved-sonnet", &["approved-model"]);
}

#[test]
fn a_membership_requirement_fires_once_per_out_of_set_element_of_a_list_valued_field() {
    let root = common::tmpdir("membership-list-bad");
    // The allowed set flattens both satisfiers' readings — a list and a scalar — into
    // `{ opus, haiku, sonnet }`. The `agent-mixed` satisfier's own list carries two
    // elements outside it — each its own finding, where a list-valued field once
    // contributed to neither side of the clause and the run passed silently.
    common::write_skill(
        &root,
        "agent-mixed",
        &models_skill("agent-mixed", "[opus, gpt, llama]"),
    );
    write_plural_approved_set(&root);
    common::author_satisfies(&root, "skills", "agent-mixed", &["agents"]);
    common::write_requirements(&root, plural_membership_requirements());

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "an out-of-set element of a list-valued field must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    let reported = run.findings();
    let findings = common::findings_for(&reported, "requirement.agents.membership.models");
    assert_eq!(
        findings.len(),
        2,
        "one finding per out-of-set element, got:\n{}",
        run.output
    );
    assert!(
        findings
            .iter()
            .all(|line| line.contains("agent-mixed") && line.contains("models")),
        "each finding names the member carrying the element, got:\n{}",
        run.output
    );
    assert!(
        findings.iter().any(|line| line.contains("gpt"))
            && findings.iter().any(|line| line.contains("llama")),
        "each out-of-set element is named by its own finding, got:\n{}",
        run.output
    );
}

#[test]
fn a_membership_requirement_is_clean_when_a_list_is_wholly_drawn_from_the_set() {
    let root = common::tmpdir("membership-list-ok");
    // Every element of the member's list is in the derived set — including `sonnet`,
    // which only the scalar-declaring satisfier contributes — so the run is clean.
    common::write_skill(
        &root,
        "agent-drawn",
        &models_skill("agent-drawn", "[haiku, sonnet]"),
    );
    write_plural_approved_set(&root);
    common::author_satisfies(&root, "skills", "agent-drawn", &["agents"]);
    common::write_requirements(&root, plural_membership_requirements());

    let run = common::check_in(&root, &[], Some("github"));
    assert_satisfiers_counted(&run, "agents");
    assert!(
        run.ok,
        "a list wholly drawn from the derived set passes ⇒ zero, got:\n{}",
        run.output
    );
}

// ---- the name-`match` selector is eradicated, and so is the manifest itself ----

#[test]
fn a_retired_match_key_in_a_stray_temper_toml_is_inert() {
    let root = common::tmpdir("match-unknown-key");
    common::write_skill(&root, "plan-tasks", &common::clean_skill("plan-tasks"));

    // The name-`match` selector was gone even before this — fill is opt-in `satisfies`
    // alone. Now the whole file is: the manifest is never read at all, so this
    // once-rejected syntax changes nothing rather than failing to load.
    common::write_retired_manifest(
        &root,
        "[requirement.planner]\n\
         kind = \"skill\"\n\
         match = { name = \"plan*\" }\n\
         required = true\n",
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a stray manifest, whatever it carries, is never read ⇒ the clean skill still passes, got:\n{}",
        run.output
    );
}

#[test]
fn a_temper_toml_declaring_no_roster_leaves_the_floor_outcome_unchanged() {
    let root = common::tmpdir("no-roster");
    common::write_skill(&root, "lint-rust", &common::clean_skill("lint-rust"));

    // Absent the retired manifest: the floor runs, the clean skill passes.
    let absent = common::check_in(&root, &[], None);
    assert!(absent.ok, "the clean skill passes the floor ⇒ zero");

    // A retired manifest present on disk at all — never read, so it declares nothing —
    // leaves the outcome byte-for-byte the floor's.
    common::write_retired_manifest(
        &root,
        "[kind.skill]\n\
         package = \"skill.anthropic\"\n",
    );
    let no_roster = common::check_in(&root, &[], None);
    assert!(
        no_roster.ok,
        "an unread manifest changes nothing ⇒ still zero"
    );
    assert_eq!(
        absent.output, no_roster.output,
        "a stray manifest must produce identical output to none"
    );
}

#[test]
fn a_retired_role_table_in_a_stray_temper_toml_is_inert() {
    let root = common::tmpdir("retired-role");
    common::write_skill(&root, "plan-tasks", &common::clean_skill("plan-tasks"));

    // The `[role.*]` surface was hard-cut into `[requirement.*]` by the consolidation,
    // and used to be rejected loudly at load. Now the manifest is never read at all,
    // so this once-rejected root changes nothing rather than failing to load.
    common::write_retired_manifest(
        &root,
        "[role.planner]\n\
         artifact = \"skill\"\n\
         required = true\n",
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a stray manifest, whatever it carries, is never read ⇒ the clean skill still passes, got:\n{}",
        run.output
    );
}

// ---- the lock's own `satisfies` rows fill a requirement directly -----------

#[test]
fn a_lock_declared_satisfies_row_fills_a_requirement_with_no_surface_overlay_authored() {
    let root = common::tmpdir("lock-satisfies-direct");
    // `agent-skill` is written only at its real Claude Code locus — no
    // `author_satisfies` call, so no `.temper/skills/agent-skill/SKILL.md` surface
    // overlay is ever authored. The lock's own `declarations.satisfies` row is the
    // sole source naming it as a filler — the real SDK-emit shape every converted
    // harness carries, never a projected surface document.
    common::write_skill(&root, "agent-skill", &common::clean_skill("agent-skill"));
    common::write_lock(
        &root,
        Declarations {
            requirements: vec![RequirementRow {
                required: true,
                ..common::requirement("agents", false, Some("skill"))
            }],
            satisfies: vec![SatisfiesRow {
                member: "agent-skill".to_string(),
                requirement: "agents".to_string(),
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a requirement filled only via a lock-declared satisfies row must pass ⇒ zero, got:\n{}",
        run.output
    );

    // The one-shot `check --harness` gate over the identical already-emitted harness
    // must resolve the same lock-declared row.
    let harness_run = common::check_harness_in(&root, None);
    assert!(
        harness_run.ok,
        "check --harness must also resolve the lock-declared satisfies row ⇒ zero, got:\n{}",
        harness_run.output
    );
}

#[test]
fn a_lock_declared_satisfies_row_fills_a_custom_kind_member_in_explain_with_no_fabricated_rationale()
 {
    // The custom-kind mirror of the sibling test just above: `policy` is a custom kind (not a built-in), its one member
    // written only at its real governed locus. The lock's
    // own `declarations.satisfies` row is the sole source naming it as a filler.
    let root = common::tmpdir("lock-satisfies-custom-explain");
    let policies = root.join("policies");
    fs::create_dir_all(&policies).unwrap();
    fs::write(
        policies.join("data-retention.md"),
        "# Data retention\n\nKeep it.\n",
    )
    .unwrap();

    common::write_lock(
        &root,
        Declarations {
            kinds: vec![common::kind_facts("policy", "policies", "*.md")],
            requirements: vec![RequirementRow {
                required: true,
                ..common::requirement("governance", false, Some("policy"))
            }],
            satisfies: vec![SatisfiesRow {
                member: "data-retention".to_string(),
                requirement: "governance".to_string(),
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    // Gate's verdict: filled, per fe2b22c's union into `unit.satisfies`.
    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a custom-kind requirement filled only via a lock-declared satisfies row must pass ⇒ zero, got:\n{}",
        run.output
    );

    // `explain`'s narration must agree with that verdict: the member narrates as
    // filling `governance`, not as opting into no requirements at all — the exact
    // narration/verdict split this entry closes.
    let out = common::explain_in(&root, "data-retention");
    assert!(
        out.contains("Requirements it satisfies") && out.contains("governance"),
        "explain must narrate the lock-declared fill as a satisfied requirement, got:\n{out}"
    );
    assert!(
        !out.contains("It fills no requirements"),
        "explain must never disagree with gate's fill verdict, got:\n{out}"
    );
    // No surface-authored rationale exists, so none is fabricated — the fill is
    // narrated as present with no rationale text, never silently absent.
    assert!(
        out.contains("no rationale authored"),
        "the lock-declared fill carries no rationale, and none is invented, got:\n{out}"
    );
}

// ---- A shared member name binds only its own kind --------

#[test]
fn a_member_name_shared_across_kinds_binds_each_qualified_satisfies_row_to_its_own_kind() {
    let root = common::tmpdir("shared-name-qualified");
    // A `skill` and a `rule` both named `csharp` — the live cross-kind name collision.
    // Each opts into a requirement narrowed to its own kind via a qualified satisfies
    // row, so the join must attribute each fill to exactly one member. Before the label
    // was qualified, a bare row cross-attributed to both, firing a false wrong-kind
    // refusal each way; the qualified rows keep the two fills disjoint.
    common::write_skill(&root, "csharp", &common::clean_skill("csharp"));
    common::write_rule(&root, "csharp");
    common::author_satisfies(&root, "skills", "csharp", &["skill-doc"]);
    common::author_rule_satisfies(&root, "csharp", &["rule-doc"]);
    common::write_requirements(
        &root,
        vec![
            RequirementRow {
                required: true,
                ..common::requirement("skill-doc", false, Some("skill"))
            },
            RequirementRow {
                required: true,
                ..common::requirement("rule-doc", false, Some("rule"))
            },
        ],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "each qualified satisfies row must bind only its own kind's member — no \
         cross-attributed wrong-kind refusal and no false zero-degree ⇒ zero, got:\n{}",
        run.output
    );
}

// ---- Every built-in kind, not just skill/rule ----

/// Write a repo-root `CLAUDE.md` — the `memory` built-in kind's sole governed locus
/// (`root = "."`, `glob = "**/CLAUDE.md"`) — so its member id folds to the bare stem
/// `CLAUDE`, the no-placement case of the file-shaped unit id.
fn write_claude_md(root: &Path, body: &str) {
    fs::write(root.join("CLAUDE.md"), body).unwrap();
}

#[test]
fn a_memory_members_satisfies_row_fills_a_memory_narrowed_requirement() {
    let root = common::tmpdir("memory-satisfies-fills");
    write_claude_md(&root, "# Memory\n\nProject guidance.\n");
    common::write_lock(
        &root,
        Declarations {
            requirements: vec![RequirementRow {
                required: true,
                ..common::requirement("memory-doc", false, Some("memory"))
            }],
            satisfies: vec![SatisfiesRow {
                member: "CLAUDE".to_string(),
                requirement: "memory-doc".to_string(),
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    // A `by_kind` carrying only `skill`/`rule` would read a `memory`-narrowed
    // requirement's each-grain `kind` clause as unfillable and leave `memory-doc`
    // unfilled despite the lock's own satisfies row naming it. Both the two-step and
    // one-shot gate must agree it is filled.
    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a memory member's declared satisfies row must fill a memory-narrowed requirement ⇒ zero, got:\n{}",
        run.output
    );

    let harness_run = common::check_harness_in(&root, None);
    assert!(
        harness_run.ok,
        "check --harness must also resolve the memory member's satisfies row ⇒ zero, got:\n{}",
        harness_run.output
    );

    // `explain` must agree with the gate's fill verdict — one shared corpus, not two
    // independent derivations that could silently disagree.
    let out = common::explain_in(&root, "memory-doc");
    assert!(
        out.contains("required, filled by 1 member(s)"),
        "explain must report the memory member as the requirement's satisfier, matching the gate's verdict, got:\n{out}"
    );
    assert!(
        out.contains("`CLAUDE`"),
        "the narration names the memory member by its folded id, got:\n{out}"
    );
}

#[test]
fn a_memory_narrowed_degree_bound_fires_over_a_memory_satisfier() {
    let root = common::tmpdir("memory-degree-fires");
    // `CLAUDE.md` opts into `gate` but nothing points at it — zero incoming edges,
    // outside the declared `[1, ∞)` band. Before the fix, `graph::degree` iterates
    // `roster::candidates(by_kind)`, which never carried a `memory` entry: the
    // memory satisfier was never visited at all, so the bound silently never fired —
    // a false negative on a real violation, not just a mis-narrated one.
    write_claude_md(&root, "# Memory\n\nProject guidance.\n");
    common::write_lock(
        &root,
        Declarations {
            requirements: vec![RequirementRow {
                clauses: vec![common::required_clause_row(
                    "degree",
                    None,
                    None,
                    None,
                    Some(DegreeBoundRow {
                        incoming: Some(EdgeBoundRow {
                            min: Some(1),
                            max: None,
                        }),
                        outgoing: None,
                    }),
                )],
                ..common::requirement("gate", false, Some("memory"))
            }],
            satisfies: vec![SatisfiesRow {
                member: "CLAUDE".to_string(),
                requirement: "gate".to_string(),
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "an under-connected memory satisfier must fail the run on its degree bound ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("gate")
            && run.output.contains("CLAUDE")
            && run.output.contains("degree"),
        "the finding names the requirement, the memory satisfier, and the degree bound, got:\n{}",
        run.output
    );
}

#[test]
fn a_skill_kind_requirement_filled_by_installed_plugin_is_a_kind_mismatch() {
    let root = common::tmpdir("skill-kind-installed-plugin-mismatch");
    // Create a skill to exist (so the kind is modeled)
    common::write_skill(
        &root,
        "example",
        "---\nname: example\ndescription: Test skill.\n---\n# Example\n\nBody.\n",
    );
    // Write settings with an installed plugin that opts into a skill-narrowed requirement
    common::write_settings(
        &root,
        "{\n  \"enabledPlugins\": {\n    \"example-plugin\": \"1.0.0\"\n  }\n}",
    );
    common::write_lock(
        &root,
        Declarations {
            requirements: vec![RequirementRow {
                required: true,
                ..common::requirement("planner", false, Some("skill"))
            }],
            satisfies: vec![SatisfiesRow {
                member: "example-plugin".to_string(),
                requirement: "planner".to_string(),
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    // The gate must fail because the installed-plugin does not match the skill kind
    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a skill-narrowed requirement filled only by an installed-plugin must fail the gate ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("planner") && run.output.contains("kind"),
        "the finding must name the requirement and mention the kind mismatch, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("example-plugin") && run.output.contains("skill"),
        "the finding must name the plugin and the required kind, got:\n{}",
        run.output
    );
}

// ---- member scope: a requirement's own member-grain clauses over the satisfiers ----

/// The `gate` requirement's `required` row over `zz_missing_field` — a member-grain
/// predicate bound by opt-in rather than by kind. `zz_missing_field` is a name no
/// modeled kind carries, so every satisfier lacks it and the clause fires on each.
fn missing_field_requirement(clauses: Vec<ClauseRow>) -> RequirementRow {
    RequirementRow {
        clauses,
        ..common::requirement("gate", false, Some("rule"))
    }
}

#[test]
fn a_requirements_required_clause_fires_over_a_satisfier_missing_the_field() {
    let root = common::tmpdir("requirement-member-grain-required");
    common::write_rule(&root, "style");
    common::author_rule_satisfies(&root, "style", &["gate"]);

    // The vacuity pin, first: an exactly-one `count` bound over the same selection
    // passes, so the satisfier set demonstrably holds the one rule — the verdict below
    // is judged over a non-empty set, never over an empty one that could only be green.
    common::write_requirements(
        &root,
        vec![missing_field_requirement(vec![
            common::required_clause_row(
                "count",
                None,
                Some(temper::drift::CountBoundRow { min: 1, max: 1 }),
                None,
                None,
            ),
        ])],
    );
    let pinned = common::check_in(&root, &[], None);
    assert!(
        pinned.ok,
        "the satisfier set must hold exactly the one opted-in rule ⇒ zero, got:\n{}",
        pinned.output
    );

    // The member grain of the same selection: `required` names a field no satisfier
    // carries, so it fires — once per satisfier, at the requirement's own address.
    // A requirement's member-grain clause must reach a judge: `engine::validate` runs
    // over kind contracts alone, so a judge reading only the set predicates leaves this
    // run silent and green.
    common::write_requirements(
        &root,
        vec![missing_field_requirement(vec![
            common::required_clause_row("required", Some("zz_missing_field"), None, None, None),
        ])],
    );
    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "a `required` clause bound by opt-in must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    let reported = run.findings();
    let findings = common::findings_for(&reported, "requirement.gate.required.zz_missing_field");
    assert_eq!(
        findings.len(),
        1,
        "exactly one finding, at the requirement's own label, got:\n{}",
        run.output
    );
    assert!(
        findings[0].contains("style") && findings[0].contains("zz_missing_field"),
        "the finding names the satisfier and the absent field, got:\n{}",
        run.output
    );

    // The one-shot harness gate over the identical emitted harness reaches the same
    // finding — a member-grain requirement clause is not two-step-only.
    let harness_run = common::check_harness_in(&root, None);
    assert!(
        !harness_run.ok,
        "check --harness must fail on the same clause ⇒ non-zero, got:\n{}",
        harness_run.output
    );
}

#[test]
fn a_requirement_with_no_satisfiers_judges_its_member_grain_clauses_over_nothing() {
    let root = common::tmpdir("requirement-member-grain-empty");
    common::write_rule(&root, "style");
    // No `satisfies` row at all: the opt-in selection is empty. A member-grain clause
    // quantifies over the selected members, so an empty selection has nothing to
    // indict — the each grain is silent, exactly as the whole-grain `count` default
    // would not be. `required = false` keeps coverage out of the verdict.
    common::write_requirements(
        &root,
        vec![missing_field_requirement(vec![
            common::required_clause_row("required", Some("zz_missing_field"), None, None, None),
        ])],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "an empty opt-in selection fires no member-grain finding ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_kinds_own_member_grain_clause_reports_exactly_once() {
    let root = common::tmpdir("kind-member-grain-once");
    // The skill floor's `forbidden-keys` is a member-grain clause of the `skill`
    // contract, and that contract is also bound to the kind's own selection
    // (`gate::kind_selections`). `engine::validate` already reads it there, so the
    // member-grain pass over selections skips the by-kind half — a second read would
    // print this finding twice.
    common::write_skill(
        &root,
        "legacy-rule",
        &skill_with_forbidden_key("legacy-rule"),
    );
    common::author_satisfies(&root, "skills", "legacy-rule", &["gate"]);
    common::write_requirements(
        &root,
        vec![missing_field_requirement(vec![
            common::required_clause_row(
                "count",
                None,
                Some(temper::drift::CountBoundRow {
                    min: 1,
                    max: usize::MAX,
                }),
                None,
                None,
            ),
        ])],
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "the floor's required forbidden_keys must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    assert_eq!(
        common::findings_for(&run.findings(), "skill.forbidden-keys").len(),
        1,
        "a kind's member-grain clause reports once, never twice, got:\n{}",
        run.output
    );
}

// ---- the SDK's `required` default: the corpus's, never re-decided ----

/// A real SDK program declaring one requirement whose posture is `POSTURE` (an
/// object-literal fragment, empty for "unset") and one floor-clean skill that opts
/// into nothing — so the requirement is unfilled and only its posture decides the run.
fn unfilled_requirement_program(posture: &str) -> String {
    format!(
        r#"
import {{ harness, text }} from "@dtmd/temper";
import {{ skill }} from "@dtmd/temper/claude-code";

const program = harness({{
  members: [
    skill({{
      name: "coordinate",
      description: "Use when coordinating agents across axes.",
      prose: text`
        # Coordinate

        Drive the team.
      `,
    }}),
  ],
  require: {{
    agents: {{ prose: "the harness fields an agent roster"{posture} }},
  }},
}});

export default program;
"#
    )
}

/// Emit `program` through the real SDK and run `check` over the harness it wrote.
fn emit_and_check(label: &str, program: &str) -> common::CheckRun {
    let (harness, into) = common::wire_sdk_harness(label, program);
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default()).unwrap();
    common::check_in(&harness, &[], None)
}

#[test]
fn a_requirement_declared_without_required_fails_check_when_unfilled() {
    let run = emit_and_check("default-required", &unfilled_requirement_program(""));
    assert!(
        !run.ok,
        "an unset `required` lowers the corpus default (at least one satisfier, error) ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("requirement.count") && run.output.contains("agents"),
        "the finding names the unfilled rule and the requirement, got:\n{}",
        run.output
    );
}

#[test]
fn an_optional_requirement_left_unfilled_draws_an_advisory() {
    let run = emit_and_check(
        "explicit-advisory",
        &unfilled_requirement_program(", required: false"),
    );
    assert!(
        run.output.contains(FILL_LABEL)
            && run.output.contains("! requirement `agents` is unfilled"),
        "`required: false` lowers the fill clause to advisory, never silences it, got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "an advisory requirement never blocks, got:\n{}",
        run.output
    );
}

// ---- the fill and dangling checks ride the requirement kind's clauses ----

/// The shipped fill clause's address: the `requirement` kind's `count` bound.
const FILL_LABEL: &str = "requirement.count";

/// The shipped dangling clause's address: the `requirement` kind's `resolves`.
const DANGLING_LABEL: &str = "requirement.resolves";

/// A harness with one floor-clean skill and a lock declaring `requirements`; the skill
/// opts in to each name in `satisfies`. Enforcement mode `warn`, so a dial may soften.
fn coverage_harness(
    label: &str,
    requirements: Vec<RequirementRow>,
    satisfies: &[&str],
) -> std::path::PathBuf {
    let root = common::tmpdir(label);
    common::write_skill(&root, "coordinate", &common::clean_skill("coordinate"));
    common::write_lock(
        &root,
        Declarations {
            assembly: vec![temper::drift::AssemblyFactRow {
                fact: "mode".to_string(),
                value: Some("warn".to_string()),
                from: None,
                field: None,
                to: None,
                provided: None,
                member: None,
            }],
            requirements,
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "coordinate", satisfies);
    root
}

#[test]
fn an_unfilled_requirement_finding_carries_a_clause_label() {
    let root = coverage_harness(
        "fill-labelled",
        vec![common::requirement("agents", true, None)],
        &[],
    );
    let (findings, _) = common::check_harness(&root);
    let fill = common::findings_for(&findings, FILL_LABEL);
    assert_eq!(
        fill.len(),
        1,
        "one fill finding, under the clause's label: {findings:#?}"
    );
    assert!(fill[0].contains("agents"), "{findings:#?}");
}

#[test]
fn a_dangling_requirement_finding_carries_a_clause_label() {
    let root = coverage_harness(
        "dangling-labelled",
        vec![common::requirement("agents", true, None)],
        &["agents", "agnets"],
    );
    let (findings, ok) = common::check_harness(&root);
    let dangling = common::findings_for(&findings, DANGLING_LABEL);
    assert_eq!(
        dangling.len(),
        1,
        "one dangling finding, under the clause's label: {findings:#?}"
    );
    assert!(dangling[0].contains("agnets"), "{findings:#?}");
    assert_eq!(
        common::reported_severity(&findings, DANGLING_LABEL).as_deref(),
        Some("error"),
        "{findings:#?}"
    );
    assert!(
        !ok,
        "a dangling `satisfies` blocks at the shipped severity: {findings:#?}"
    );
}

#[test]
fn a_dial_over_the_requirement_fill_clause_lowers_its_severity_and_it_still_reports() {
    let root = coverage_harness(
        "fill-dialed",
        vec![common::requirement("agents", true, None)],
        &[],
    );
    common::write_sibling(
        &root,
        ".temper/dial.toml",
        &format!(
            "name = \"workstation\"\n\n[[clause]]\nid = \"{FILL_LABEL}\"\nseverity = \"advisory\"\n"
        ),
    );
    let (findings, ok) = common::check_harness(&root);
    assert_eq!(
        common::reported_severity(&findings, FILL_LABEL).as_deref(),
        Some("warning"),
        "the dialed fill clause still reports, at the machine's severity: {findings:#?}"
    );
    assert!(
        ok,
        "an advisory fill finding no longer blocks: {findings:#?}"
    );
}

#[test]
fn a_required_requirement_left_unfilled_fires_at_error_severity() {
    let root = coverage_harness(
        "fill-required",
        vec![common::requirement("agents", true, None)],
        &[],
    );
    let (findings, ok) = common::check_harness(&root);
    assert!(
        findings.iter().any(|line| line.starts_with("::error")
            && line.contains("agents")
            && line.contains("unfilled")),
        "a required requirement left unfilled fires at error: {findings:#?}"
    );
    assert!(!ok, "{findings:#?}");
}

#[test]
fn a_requirement_row_without_a_required_column_blocks_the_gate_when_unfilled() {
    let root = common::tmpdir("absent-required-column");
    // A floor-clean skill that opts into nothing, so `agents` is unfilled and only
    // its posture decides the run.
    common::write_skill(&root, "coordinate", &common::clean_skill("coordinate"));
    common::write_requirements(&root, vec![common::requirement("agents", false, None)]);
    // Strip the `required` column the writer always emits: a lock whose writer
    // omitted it must read the corpus default, never `false`.
    let lock_path = root.join(".temper").join("lock.toml");
    let lock = std::fs::read_to_string(&lock_path).unwrap();
    let stripped: String = lock
        .lines()
        .filter(|line| line.trim() != "required = false")
        .map(|line| format!("{line}\n"))
        .collect();
    assert_ne!(
        lock, stripped,
        "the fixture must carry a `required` column to strip"
    );
    std::fs::write(&lock_path, stripped).unwrap();

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "an absent `required` column reads as required ⇒ an unfilled requirement fails, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("requirement.count") && run.output.contains("agents"),
        "the finding names the unfilled rule and the requirement, got:\n{}",
        run.output
    );
}

/// A program minting a consumer's own requirement subkind, `decision`, carrying its own
/// `tell`, and composing one member of it in `members`. `FILLED` adds a rule whose
/// `satisfies` names that member.
fn decision_program(filled: bool) -> String {
    let rule = if filled {
        r#"rule({ name: "toolchain", prose: text`Pin the toolchain.`, satisfies: ["pinned-toolchain"] }),"#
    } else {
        r#"rule({ name: "toolchain", prose: text`Pin the toolchain.` }),"#
    };
    format!(
        r#"
import {{ extend, harness, requirement, review, text }} from "@dtmd/temper";
import type {{ RequirementFields }} from "@dtmd/temper";
import {{ rule }} from "@dtmd/temper/claude-code";

interface Decision extends RequirementFields {{
  readonly tell?: string;
}}
const decision = extend<RequirementFields, Decision>(requirement, {{ name: "decision" }});

const program = harness({{
  members: [
    decision({{
      name: "pinned-toolchain",
      prose: text`The toolchain is pinned.`,
      tell: "a bumped compiler",
      verifier: review("the reviewer at the diff"),
    }}),
    {rule}
  ],
}});

export default program;
"#
    )
}

#[test]
fn a_requirement_subkinds_members_fill_satisfies_targets() {
    let (harness, into) =
        common::wire_sdk_harness("requirement-subkind-filled", &decision_program(true));
    drift::emit_program(&into, EmitOptions::default()).unwrap();

    let declarations = drift::read_declarations(&into).unwrap();
    let names: Vec<(&str, bool)> = declarations
        .requirements
        .iter()
        .map(|row| (row.name.as_str(), row.required))
        .collect();
    assert_eq!(
        names,
        vec![("pinned-toolchain", true)],
        "the subkind's member is a requirement under the shipped fill default"
    );

    let run = common::check_in(&harness, &[], None);
    assert!(
        run.ok && !run.output.contains("requirement.count"),
        "the rule's satisfies fills the subkind member's requirement, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("decision (1 embedded)"),
        "the checked line counts the requirement as the root's nested member of its own \
         subkind, got:\n{}",
        run.output
    );

    let (unfilled, into) =
        common::wire_sdk_harness("requirement-subkind-unfilled", &decision_program(false));
    drift::emit_program(&into, EmitOptions::default()).unwrap();
    let run = common::check_in(&unfilled, &[], None);
    assert!(
        !run.ok && run.output.contains("requirement.count"),
        "with no satisfier the subkind member's requirement refuses, got:\n{}",
        run.output
    );
}

#[test]
fn a_requirement_clause_carrying_a_root_family_predicate_is_refused_as_inadmissible() {
    let root = common::tmpdir("requirement-root-family-clause");
    common::write_rule(&root, "style");
    common::author_rule_satisfies(&root, "style", &["gate"]);
    // `fresh` and `reachable` are judged off the root member's selection alone; bound
    // at a requirement's opt-in selection they would report nothing whatever the tree
    // holds.
    common::write_requirements(
        &root,
        vec![missing_field_requirement(vec![
            common::required_clause_row("fresh", None, None, None, None),
            common::required_clause_row("reachable", None, None, None, None),
        ])],
    );
    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "a root-family requirement clause must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    let reported = run.findings();
    let findings = common::findings_for(&reported, "requirement.admissibility");
    for predicate in ["fresh", "reachable"] {
        assert!(
            findings
                .iter()
                .any(|f| f.contains("gate") && f.contains(predicate) && f.contains("vacuous")),
            "an admissibility error names the requirement and `{predicate}`, got:\n{}",
            run.output
        );
    }
}

/// A program declaring two `decision` requirements, one carrying its `tell` and one not,
/// both filled, under an `expect` over the shipped `requirement` kind that requires a
/// `tell` — the kind's whole contract, so its fill default rides beside it.
const EXPECT_OVER_REQUIREMENT_PROGRAM: &str = r#"
import { clause, count, extend, harness, requirement, required, resolves, text } from "@dtmd/temper";
import type { RequirementFields } from "@dtmd/temper";
import { rule } from "@dtmd/temper/claude-code";

interface Decision extends RequirementFields {
  readonly tell?: string;
}
const decision = extend<RequirementFields, Decision>(requirement, { name: "decision" });

const program = harness({
  members: [
    decision({ name: "pinned-toolchain", prose: text`The toolchain is pinned.`, tell: "a bumped compiler" }),
    decision({ name: "one-engine", prose: text`One engine.` }),
    rule({ name: "toolchain", prose: text`Pin the toolchain.`, satisfies: ["pinned-toolchain", "one-engine"] }),
  ],
  expect: [{ kind: requirement, clauses: [
    clause(required("tell"), { severity: "required", guidance: "a decision names its tell" }),
    clause(count({ min: 1 }), { severity: "required" }),
    clause(resolves(), { severity: "required" }),
  ] }],
});

export default program;
"#;

#[test]
fn an_expect_over_the_requirement_kind_judges_each_requirement_member() {
    let (harness, into) =
        common::wire_sdk_harness("expect-over-requirement", EXPECT_OVER_REQUIREMENT_PROGRAM);
    drift::emit_program(&into, EmitOptions::default()).unwrap();

    let run = common::check_in(&harness, &[], Some("github"));
    assert!(
        !run.ok,
        "a requirement member missing the expected field must fail the run, got:\n{}",
        run.output
    );
    let reported = run.findings();
    let findings = common::findings_for(&reported, "requirement.required.tell");
    assert!(
        findings.iter().any(|f| f.contains("one-engine")),
        "the requirement member missing `tell` is named, got:\n{}",
        run.output
    );
    assert!(
        !findings.iter().any(|f| f.contains("pinned-toolchain")),
        "the requirement member carrying `tell` is clean, got:\n{}",
        run.output
    );
}

#[test]
fn a_member_satisfying_a_requirement_still_fills_it() {
    // The requirements are the root's nested members now, and the `satisfies` claim still
    // names each by its bare name: the rule fills both, so no fill clause reports.
    let (harness, into) =
        common::wire_sdk_harness("requirement-member-filled", EXPECT_OVER_REQUIREMENT_PROGRAM);
    drift::emit_program(&into, EmitOptions::default()).unwrap();

    // The satisfier set the fill clauses count: the rule's claim on each requirement
    // reaches the lock, so silence below is a fill, never an empty set.
    let mut claimed: Vec<_> = drift::read_declarations(&into)
        .unwrap()
        .satisfies
        .into_iter()
        .map(|row| row.requirement)
        .collect();
    claimed.sort();
    assert_eq!(claimed, ["one-engine", "pinned-toolchain"]);

    let run = common::check_in(&harness, &[], Some("github"));
    let reported = run.findings();
    assert!(
        common::findings_for(&reported, "coverage.checked")
            .iter()
            .any(|line| line.contains("decision (2")),
        "both `decision` requirements are loaded and judged before their fill counts, got:\n{}",
        run.output
    );
    assert!(
        common::findings_for(&reported, "requirement.count").is_empty()
            && common::findings_for(&reported, "requirement.resolves").is_empty(),
        "the rule satisfying both requirements fills them, got:\n{}",
        run.output
    );
}

/// A program declaring two `decision` requirements — one filled by one rule, one by two —
/// under an `expect` over the `decision` subkind bounding each member's incoming
/// `satisfies` and root-containment arcs together at exactly two.
const ONE_NODE_PROGRAM: &str = r#"
import { clause, degree, extend, harness, requirement, text } from "@dtmd/temper";
import type { RequirementFields } from "@dtmd/temper";
import { rule } from "@dtmd/temper/claude-code";

interface Decision extends RequirementFields {
  readonly tell?: string;
}
const decision = extend<RequirementFields, Decision>(requirement, { name: "decision" });

const program = harness({
  members: [
    decision({ name: "pinned-toolchain", prose: text`The toolchain is pinned.` }),
    decision({ name: "one-engine", prose: text`One engine.` }),
    rule({ name: "toolchain", prose: text`Pin the toolchain.`, satisfies: ["pinned-toolchain", "one-engine"] }),
    rule({ name: "engine", prose: text`Run one engine.`, satisfies: ["one-engine"] }),
  ],
  expect: [{ kind: decision, clauses: [
    clause(degree({ incoming: { min: 2, max: 2 }, fields: ["satisfies", "contains:decision"] }), { severity: "required" }),
  ] }],
});

export default program;
"#;

#[test]
fn a_satisfies_arc_and_root_containment_land_on_one_requirement_node() {
    let (harness, into) = common::wire_sdk_harness("requirement-one-node", ONE_NODE_PROGRAM);
    drift::emit_program(&into, EmitOptions::default()).unwrap();

    let run = common::check_in(&harness, &[], Some("github"));
    let reported = run.findings();
    let findings: Vec<&String> = reported
        .iter()
        .filter(|line| line.contains("title=decision.degree."))
        .collect();
    // `pinned-toolchain`: one satisfier plus the root's containment is two, in bound.
    assert!(
        !findings.iter().any(|f| f.contains("pinned-toolchain")),
        "one satisfies arc and the root's containment meet at the requirement's node, got:\n{}",
        run.output
    );
    // `one-engine`: two satisfiers plus containment is three, over the bound.
    assert!(
        findings
            .iter()
            .any(|f| f.contains("one-engine") && f.contains('3')),
        "each satisfies arc counts at the requirement's member node, got:\n{}",
        run.output
    );
}

#[test]
fn explain_of_a_requirement_subkind_member_address_lists_its_satisfiers() {
    let (harness, into) =
        common::wire_sdk_harness("requirement-one-node-explain", ONE_NODE_PROGRAM);
    drift::emit_program(&into, EmitOptions::default()).unwrap();

    let narration = common::explain_in(&harness, "root/decision/one-engine");
    assert!(
        narration.contains("`toolchain` (rule) satisfies it")
            && narration.contains("`engine` (rule) satisfies it"),
        "the requirement's member narrates each satisfier among its edges in, got:\n{narration}"
    );
}

/// A required `decision` no member fills.
const UNFILLED_DECISION_PROGRAM: &str = r#"
import { clause, count, extend, harness, requirement, text } from "@dtmd/temper";
import type { RequirementFields } from "@dtmd/temper";
import { rule } from "@dtmd/temper/claude-code";

const decision = extend<RequirementFields, RequirementFields>(requirement, { name: "decision" });

const program = harness({
  members: [
    decision({ name: "pinned-toolchain", prose: text`The toolchain is pinned.` }),
    rule({ name: "toolchain", prose: text`Pin the toolchain.` }),
  ],
  expect: [{ kind: requirement, clauses: [clause(count({ min: 1 }), { severity: "required" })] }],
});

export default program;
"#;

#[test]
fn an_unfilled_requirement_still_draws_the_fill_finding() {
    let (harness, into) =
        common::wire_sdk_harness("requirement-one-node-unfilled", UNFILLED_DECISION_PROGRAM);
    drift::emit_program(&into, EmitOptions::default()).unwrap();

    let run = common::check_in(&harness, &[], Some("github"));
    let reported = run.findings();
    assert!(
        !run.ok
            && common::findings_for(&reported, "requirement.count")
                .iter()
                .any(|f| f.contains("pinned-toolchain")),
        "a requirement no member satisfies is still reported unfilled, got:\n{}",
        run.output
    );
}
