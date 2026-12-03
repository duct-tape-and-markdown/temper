//! End-to-end acceptance over requirement coverage — the referential shadow of the
//! meaningful contract.
//!
//! Drives the built `temper` binary so the whole path is pinned: a golden lock at the
//! project root carrying the declared requirements, the authored `satisfies` opt-in reconstructed off
//! each surface artifact, and the coverage gate's exit code. Each case sets the process
//! working directory to a project root, exactly as a real invocation would.
//!
//! The cases mirror the entry's acceptance:
//! - a `required` requirement with a skill declaring a resolving `satisfies` stays
//!   silent (covered ⇒ zero);
//! - a `required` requirement with no satisfying artifact fires UNFILLED (⇒ non-zero);
//! - a skill whose `satisfies` names no declared requirement fires DANGLING (⇒ non-zero);
//! - a typo'd link yields the paired UNFILLED+DANGLING — exact-match precision, not one
//!   folding into the other (⇒ non-zero, both rules named);
//! - a duplicated `satisfies` entry emits exactly ONE dangling finding — the loop dedups
//!   per artifact (⇒ non-zero, one finding);
//! - a non-`required` requirement left unfilled does not block (⇒ zero);
//! - a `harness({ require })` requirement, now a member of the shipped `requirement`
//!   kind, still lowers under the fill default, so left unfilled it refuses (⇒ non-zero).

use std::fs;

use temper::drift::{self, Declarations, EmitOptions, KindFactRow, TemplateRow};

use crate::common;

#[test]
fn a_required_requirement_with_a_resolving_satisfies_stays_silent() {
    let root = common::tmpdir("covered");
    common::write_skill(
        &root,
        "dev-standards",
        &common::clean_skill("dev-standards"),
    );
    // The skill opts into the requirement, so its intent has a resolving home.
    common::author_satisfies(&root, "skills", "dev-standards", &["dev-standards"]);
    common::write_requirements(
        &root,
        vec![common::requirement("dev-standards", true, None)],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a covered required requirement must not block ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_required_requirement_with_no_satisfying_artifact_fires_unfilled() {
    let root = common::tmpdir("unfilled");
    common::write_skill(
        &root,
        "dev-standards",
        &common::clean_skill("dev-standards"),
    );
    // No `satisfies` authored: nothing opts into the requirement. It carries no `prose`
    // either (`prose` is optional): coverage keys off `required`, never `prose`.
    common::write_requirements(
        &root,
        vec![common::requirement("dev-standards", true, None)],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "an unfilled required requirement must block ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("requirement.count"),
        "the finding names the unfilled rule, got:\n{}",
        run.output
    );
}

#[test]
fn a_satisfies_naming_no_requirement_fires_dangling() {
    let root = common::tmpdir("dangling");
    common::write_skill(
        &root,
        "dev-standards",
        &common::clean_skill("dev-standards"),
    );
    // The skill opts into the required requirement (so no UNFILLED) *and* a second,
    // undeclared one — the link that dangles.
    common::author_satisfies(
        &root,
        "skills",
        "dev-standards",
        &["dev-standards", "ghost-requirement"],
    );
    common::write_requirements(
        &root,
        vec![common::requirement("dev-standards", true, None)],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a dangling `satisfies` must block ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("requirement.resolves"),
        "the finding names the dangling rule, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("ghost-requirement"),
        "the finding names the unresolvable link, got:\n{}",
        run.output
    );
}

#[test]
fn a_typo_in_a_satisfies_link_yields_paired_unfilled_and_dangling() {
    let root = common::tmpdir("typo");
    common::write_skill(
        &root,
        "dev-standards",
        &common::clean_skill("dev-standards"),
    );
    // The link misspells the requirement name. `satisfies` is exact-string matched,
    // never folded, so the real requirement goes UNFILLED (nothing resolves to it)
    // *and* the typo'd name DANGLES (it names no declared requirement). Both are true
    // positives — the pair is what pins exact-match precision, not one masking the
    // other.
    common::author_satisfies(&root, "skills", "dev-standards", &["dev-standatds"]);
    common::write_requirements(
        &root,
        vec![common::requirement("dev-standards", true, None)],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a typo'd link must block on both counts ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("requirement.count"),
        "the real requirement is unfilled, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("requirement.resolves"),
        "the misspelled link dangles, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("dev-standatds"),
        "the dangling finding names the typo, got:\n{}",
        run.output
    );
}

#[test]
fn a_duplicated_satisfies_entry_emits_exactly_one_dangling() {
    let root = common::tmpdir("dup");
    common::write_skill(
        &root,
        "dev-standards",
        &common::clean_skill("dev-standards"),
    );
    // The skill covers the declared requirement (so no UNFILLED) and repeats the same
    // undeclared link. The coverage check dedups each artifact's `satisfies` before
    // the dangling loop, so the single unresolvable name yields exactly ONE
    // diagnostic — a duplicated link is not a doubled fault.
    common::author_satisfies(
        &root,
        "skills",
        "dev-standards",
        &["dev-standards", "ghost-requirement", "ghost-requirement"],
    );
    common::write_requirements(
        &root,
        vec![common::requirement("dev-standards", true, None)],
    );

    // The github reporter renders one `::error` line per diagnostic, a stable count.
    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "a dangling link must block ⇒ non-zero, got:\n{}",
        run.output
    );
    let dangling = run.output.matches("requirement.resolves").count();
    assert_eq!(
        dangling, 1,
        "a duplicated `satisfies` must emit exactly one dangling finding, got {dangling} in:\n{}",
        run.output
    );
    // And no spurious unfilled — the requirement is covered by the first link.
    assert_eq!(
        run.output.matches("requirement.count").count(),
        0,
        "the covered requirement must not fire unfilled, got:\n{}",
        run.output
    );
}

#[test]
fn a_non_required_unfilled_requirement_does_not_block() {
    let root = common::tmpdir("advisory");
    common::write_skill(
        &root,
        "dev-standards",
        &common::clean_skill("dev-standards"),
    );
    // Nothing opts into it, but the requirement is advisory intent (no `required`),
    // so `temper` never fabricates a gate the author did not declare.
    common::write_requirements(
        &root,
        vec![common::requirement("nice-to-have", false, None)],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a non-required unfilled requirement must not block ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_kind_blind_required_requirement_with_no_satisfier_still_fires_unfilled() {
    // No manifest registers a custom kind, so a kind-blind `required` requirement contributes no
    // fabricated coverage; it still fires UNFILLED absent a real satisfier.
    let root = common::tmpdir("custom-unfilled");
    common::write_requirements(&root, vec![common::requirement("domain-model", true, None)]);

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "an unfilled required requirement must block ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("requirement.count"),
        "the finding names the unfilled rule, got:\n{}",
        run.output
    );
}

#[test]
fn a_required_requirement_is_covered_by_a_rules_opt_in_same_as_a_skills() {
    // Coverage draws the satisfier set kind-blind — a member of *any* modeled kind
    // that opts in via `satisfies` counts toward the requirement, matching the
    // unified roster/graph satisfier set.
    // A `rule`'s opt-in covers `dev-standards` exactly as a skill's would.
    let root = common::tmpdir("kind-blind-cover");
    common::write_rule(&root, "dev-standards-rule");
    common::author_rule_satisfies(&root, "dev-standards-rule", &["dev-standards"]);
    common::write_requirements(
        &root,
        vec![common::requirement("dev-standards", true, None)],
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a rule's opt-in covers a required requirement ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_kind_name_colliding_with_a_built_in_fires_an_admissibility_diagnostic() {
    // A lock-declared kind sharing a built-in's bare name (`rule`) but an incompatible
    // shape (`unit_shape: directory`, where the built-in `rule` is `file`) is neither
    // an admissible relocation of the built-in's `governs` locus (the one legitimate
    // reason a row reuses a built-in's name) nor a distinct custom kind of its own —
    // the bare-name namespace has one home per name. Dropping the row silently would
    // lose its members from every corpus with no diagnostic.
    let root = common::tmpdir("kind-collision");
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
            kinds: vec![KindFactRow {
                unit_shape: Some("directory".to_string()),
                ..common::kind_facts("rule", "policies", "*.md")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "a kind-name collision must block ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("kind.admissibility"),
        "the finding names the admissibility rule, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains('`') && run.output.contains("rule"),
        "the finding names the colliding kind, got:\n{}",
        run.output
    );
}

#[test]
fn a_kind_row_relocating_a_built_ins_governs_fires_no_collision_diagnostic() {
    // The legitimate mechanism (`overlay_builtin_kind`, proven by
    // `lock_declaration_rows.rs`'s
    // `check_walks_the_locks_declared_governs_locus_not_the_kinds_embedded_default`):
    // a row named exactly like a built-in, declaring only a relocated `governs` and no
    // diverging `format`/`unit_shape`/`registration`, is a relocation — not a
    // collision — so it must never trip the kind-name collision diagnostic.
    let root = common::tmpdir("kind-relocation");
    let rules = root.join("custom-locus").join("rules");
    fs::create_dir_all(&rules).unwrap();
    fs::write(rules.join("dev-standards.md"), "# Dev standards\n\nBody.\n").unwrap();

    common::write_lock(
        &root,
        Declarations {
            kinds: vec![common::kind_facts("rule", "custom-locus/rules", "*.md")],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.output.contains("kind.admissibility"),
        "a governs relocation must never fire the collision rule, got:\n{}",
        run.output
    );
}

#[test]
fn a_kind_row_relocating_a_built_in_with_declared_templates_fires_no_collision_diagnostic() {
    // A built-in's own `templates` is always empty (nothing populates it outside
    // `from_kind_fact_row`), so an equality check against it reduces to "declared
    // templates must be empty" — hard-failing the legitimate pattern of a row extending a built-in host with a declared child template
    // (e.g. `rule` gaining a `directive` template by the corpus admitting `directive`
    // over the `rule` host).
    // A relocation that additionally declares `templates` must stay admissible.
    let root = common::tmpdir("kind-relocation-templates");
    let rules = root.join("custom-locus").join("rules");
    fs::create_dir_all(&rules).unwrap();
    fs::write(rules.join("dev-standards.md"), "# Dev standards\n\nBody.\n").unwrap();

    common::write_lock(
        &root,
        Declarations {
            kinds: vec![KindFactRow {
                templates: vec![TemplateRow {
                    kind: "directive".to_string(),
                    path: None,
                }],
                ..common::kind_facts("rule", "custom-locus/rules", "*.md")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.output.contains("kind.admissibility"),
        "a governs relocation declaring templates must never fire the collision rule, got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "check --harness . must stay clean for a templates-extending relocation, got:\n{}",
        run.output
    );
}

#[test]
fn two_custom_kinds_sharing_a_locus_glob_fire_the_locus_collision_diagnostic() {
    // A document's kind is its position alone, so two kinds resolving to one `governs`
    // locus would silently double-route every matching document into both member sets
    // (per-kind discovery walks each locus independently). Two custom kinds declaring the identical `docs/*.md` locus refuse
    // loud, the finding naming both kinds and the shared glob.
    let root = common::tmpdir("locus-collision");
    let docs = root.join("docs");
    fs::create_dir_all(&docs).unwrap();
    fs::write(docs.join("charter.md"), "# Charter\n\nBody.\n").unwrap();

    common::write_lock(
        &root,
        Declarations {
            kinds: vec![
                common::kind_facts("policy", "docs", "*.md"),
                common::kind_facts("standard", "docs", "*.md"),
            ],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "a governs-glob collision must block ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("kind.locus-collision"),
        "the finding names the locus-collision rule, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("`policy`") && run.output.contains("`standard`"),
        "the finding names both colliding kinds, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("docs/*.md"),
        "the finding names the shared glob, got:\n{}",
        run.output
    );
}

#[test]
fn custom_kinds_on_disjoint_locus_globs_fire_no_locus_collision_diagnostic() {
    // Two custom kinds with distinct loci (and, implicitly, the shipped built-in set,
    // whose globs are all disjoint) never trip the collision rule: distinct positions
    // route unambiguously.
    let root = common::tmpdir("governs-disjoint");
    for dir in ["policies", "standards"] {
        let sub = root.join(dir);
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("doc.md"), "# Doc\n\nBody.\n").unwrap();
    }

    common::write_lock(
        &root,
        Declarations {
            kinds: vec![
                common::kind_facts("policy", "policies", "*.md"),
                common::kind_facts("standard", "standards", "*.md"),
            ],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.output.contains("kind.locus-collision"),
        "disjoint governs loci must never fire the collision rule, got:\n{}",
        run.output
    );
}

#[test]
fn a_kind_row_relocating_a_built_ins_governs_fires_no_locus_collision_diagnostic() {
    // A relocation is resolved before the loci are compared, so moving a built-in's
    // locus to a fresh path is never read as a self-collision with its embedded default.
    let root = common::tmpdir("governs-relocation");
    let rules = root.join("custom-locus").join("rules");
    fs::create_dir_all(&rules).unwrap();
    fs::write(rules.join("dev-standards.md"), "# Dev standards\n\nBody.\n").unwrap();

    common::write_lock(
        &root,
        Declarations {
            kinds: vec![common::kind_facts("rule", "custom-locus/rules", "*.md")],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.output.contains("kind.locus-collision"),
        "a governs relocation must never fire the collision rule, got:\n{}",
        run.output
    );
}

/// A program declaring two requirements through `harness({ require })` — a
/// `requirement(…)` member and a bare literal — and composing nothing that fills either.
const REQUIRE_MAP_PROGRAM: &str = r#"
import { harness, requirement } from "@dtmd/temper";

const program = harness({
  members: [],
  require: {
    "front-door": requirement({ prose: "A skill is the front door." }),
    "side-door": { prose: "An advisory side door.", required: false },
  },
});

export default program;
"#;

#[test]
fn a_harness_require_requirement_keeps_the_fill_default_and_refuses_unfilled() {
    let (harness, into) = common::wire_sdk_harness("require-map-unfilled", REQUIRE_MAP_PROGRAM);
    drift::emit_program(&into, EmitOptions::default()).unwrap();

    let declarations = drift::read_declarations(&into).unwrap();
    let rows: Vec<(&str, bool)> = declarations
        .requirements
        .iter()
        .map(|row| (row.name.as_str(), row.required))
        .collect();
    assert_eq!(rows, vec![("front-door", true), ("side-door", false)]);

    let run = common::check_in(&harness, &[], None);
    assert!(
        !run.ok,
        "the unfilled required requirement blocks ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output
            .contains("x requirement `front-door` is unfilled")
            && run.output.contains("! requirement `side-door` is unfilled"),
        "the default-required requirement fires unfilled at error and the optional one at advisory, got:\n{}",
        run.output
    );
}

/// A requirement only embedded nodes reach: a `guide` layout host nests one `principle`
/// node whose `serves` edge targets the requirement `tenet`, and no member's `satisfies`
/// names it.
pub(crate) mod embedded_edge {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::Path;

    use temper::drift::{LayoutRow, NestedMemberRow};
    use temper::extract::Leaf;

    fn guide_kind() -> KindFactRow {
        KindFactRow {
            content: Some(LayoutRow {
                regions: vec![common::field_region("purpose")],
            }),
            templates: vec![TemplateRow {
                kind: "principle".to_string(),
                path: None,
            }],
            ..common::kind_facts("guide", "specs", "guide.md")
        }
    }

    fn nested(host: &str, kind: &str, key: &str, serves: Option<&str>) -> NestedMemberRow {
        NestedMemberRow {
            host: host.to_string(),
            kind: kind.to_string(),
            key: key.to_string(),
            leaves: serves
                .map(|target| {
                    BTreeMap::from([(
                        "serves".to_string(),
                        Leaf::Addresses(vec![target.to_string()]),
                    )])
                })
                .unwrap_or_default(),
            collections: Vec::new(),
            placed_edges: None,
            rendered_lines: None,
            rendered_chars: None,
        }
    }

    pub(crate) fn write(root: &Path) {
        fs::write(root.join("specs/guide.md"), "# Purpose\nA guide.\n").unwrap();
        common::write_lock(
            root,
            Declarations {
                kinds: vec![guide_kind()],
                assembly: vec![common::edge("principle", "serves", "requirement")],
                nested_members: vec![
                    nested(
                        "guide:guide",
                        "principle",
                        "p",
                        Some("root/requirement/tenet"),
                    ),
                    nested("root", "requirement", "tenet", None),
                ],
                requirements: vec![common::requirement("tenet", true, None)],
                ..Declarations::default()
            },
            Vec::new(),
        );
    }

    /// The vacuity pin every verdict over this fixture rides: the principle node's
    /// `serves` edge resolves to `tenet`, so a fill verdict discounts a real edge.
    pub(crate) fn assert_principle_serves_tenet(root: &Path) {
        let out = common::explain_in(root, "guide:guide/principle/p");
        assert!(
            out.contains(
                "it points at `root/requirement/tenet` (requirement) via its `serves` field"
            ),
            "the nested principle binds and its serves edge reaches tenet, got:\n{out}"
        );
    }

    #[test]
    fn the_embedded_edge_fixtures_principle_node_reaches_the_requirement_tenet_by_its_serves_edge()
    {
        let root = common::scaffold("embedded-edge-reaches");
        write(&root);
        assert_principle_serves_tenet(&root);
    }

    #[test]
    fn a_required_requirement_no_member_satisfies_stays_unfilled_when_only_embedded_nodes_edges_reach_it()
     {
        let root = common::scaffold("embedded-edge-unfilled");
        write(&root);
        assert_principle_serves_tenet(&root);

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok && run.output.contains("requirement.count"),
            "the fill counts satisfiers alone, got:\n{}",
            run.output
        );
    }
}
