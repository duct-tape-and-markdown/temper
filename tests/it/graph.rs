//! End-to-end acceptance over the harness reference graph — route resolution
//! against a lock-declared edge field.
//!
//! Drives the built `temper` binary so the whole path is pinned: a harness of a rule
//! (carrying a `routes_to` frontmatter field) and a skill written straight at their real
//! Claude Code locus, a golden lock declaring the `routes_to` edge,
//! building the graph over the live corpus, and the exit code.
//!
//! The cases mirror the entry's acceptance:
//! - a rule whose `routes_to` names a real skill resolves and the run is clean;
//! - a rule whose `routes_to` names an absent skill trips a route-resolution
//!   finding and fails the run;
//! - no declared edge at all, no graph runs (the floor-only outcome is unchanged).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::common;

use temper::drift::{
    AssemblyFactRow, ClauseRow, Declarations, DegreeBoundRow, EdgeBoundRow, RequirementRow,
    SatisfiesRow,
};
use temper::drift::{KindFactRow, LayoutRow, NestedMemberRow, TemplateRow};

/// The `gate` requirement's declaration row, optionally bound to `kind` and carrying
/// a required `degree` clause. `kind: None` is the kind-blind case; `fields: None` is
/// the unfiltered bound, ranging over every edge at the satisfier.
fn degree_requirement(
    kind: Option<&str>,
    degree: DegreeBoundRow,
    fields: Option<&[&str]>,
) -> RequirementRow {
    RequirementRow {
        clauses: vec![ClauseRow {
            fields: fields.map(|set| set.iter().map(|field| (*field).to_string()).collect()),
            ..common::required_clause_row("degree", None, None, None, Some(degree))
        }],
        ..common::requirement("gate", false, kind)
    }
}

/// A floor-clean skill carrying a `routes_to` reference field. A skill preserves
/// unknown frontmatter keys under `extra`, so `routes_to` rides along as a declared
/// edge — the skill→rule return arc a cycle needs — without tripping the floor.
fn routing_skill(name: &str, routes_to: &str) -> String {
    format!(
        "---\n\
         name: {name}\n\
         description: Use when {name} is the task at hand; not for anything else.\n\
         routes_to: {routes_to}\n\
         ---\n\
         # {name}\n\
         \n\
         Body.\n"
    )
}

/// The two `routes_to` edges — `rule` and `skill` each pointing at the other — so the
/// reference graph can carry a `rule → skill → rule` circle. The acyclic cases build on
/// both.
fn mutual_routes_edges() -> Vec<AssemblyFactRow> {
    vec![
        common::edge("rule", "routes_to", "skill"),
        common::edge("skill", "routes_to", "rule"),
    ]
}

/// The one `routes_to` edge on the `rule` kind (its owning kind the edge source),
/// targeting skills — the harness reference graph the cases build. A reference is a
/// kind capability.
fn routes_to_edge() -> Vec<AssemblyFactRow> {
    vec![common::edge("rule", "routes_to", "skill")]
}

#[test]
fn a_resolving_route_is_clean() {
    let root = common::tmpdir("resolves");
    // The rule routes to `standards`, which the skill provides — the route resolves,
    // so the whole run is clean.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a declared route that resolves to a real skill passes ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_dangling_route_fails_the_run_with_a_route_resolution_finding() {
    let root = common::tmpdir("dangling");
    // The rule routes to `absent`, but the only skill is `standards` — the route
    // resolves to no artifact, a dangling route that fails the run.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("absent")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a declared route that resolves to no artifact must fail the run ⇒ non-zero"
    );
    assert!(
        run.output.contains("style")
            && run.output.contains("absent")
            && run.output.contains("routes_to"),
        "the finding names the routing artifact, the dangling target, and the reference field, got:\n{}",
        run.output
    );
}

#[test]
fn an_unadopted_harness_runs_no_graph() {
    let root = common::tmpdir("no-edge");
    // The same corpus with a dangling `routes_to`, but no declared edge at all: no
    // graph runs and the (floor-clean) corpus passes. The reference is a declared
    // *contract*, never inferred — with none declared, temper says nothing about the
    // route.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("absent")),
        "standards",
        &common::clean_skill("standards"),
    );

    let absent = common::check_in(&root, &[], None);
    assert!(
        absent.ok,
        "with no declared edge the graph does not run ⇒ zero, got:\n{}",
        absent.output
    );

    // A stray retired manifest carrying a `[kind]` layer — never read, so it declares
    // no lock edge either — runs no graph: the outcome is byte-for-byte the floor's.
    common::write_retired_manifest(&root, "[kind.skill]\npackage = \"skill.anthropic\"\n");
    let no_edge = common::check_in(&root, &[], None);
    assert!(no_edge.ok, "an empty graph changes nothing ⇒ still zero");
    assert_eq!(
        absent.output, no_edge.output,
        "a stray manifest must produce identical output to none"
    );
}

/// A lock row that **relocates the built-in `rule`** to a `decisions/*.md` locus, every
/// other fact deferring to the built-in — so `row_relocates_builtin` (`src/compose.rs`)
/// admits it as a relocation rather than a name collision. It declares no edge of its
/// own: a kind row carries none, which is exactly why a relocation adding an edge field
/// needs no engine change.
fn relocated_rule() -> KindFactRow {
    common::kind_facts("rule", "decisions", "*.md")
}

/// Write a relocated-`rule` corpus: the routing rule at the *relocated* `decisions/`
/// locus (never `.claude/rules/`, so discovering it is proof the relocation took) beside
/// a real `standards` skill for its route to land on.
fn write_relocated_rule_harness(root: &Path, routes_to: &str) {
    common::write_skill(root, "standards", &common::clean_skill("standards"));
    let decisions = root.join("decisions");
    fs::create_dir_all(&decisions).unwrap();
    fs::write(
        decisions.join("style.md"),
        common::scoped_routing_rule(None, Some(routes_to)),
    )
    .unwrap();
}

/// The lock a relocated `rule` with an added `routes_to` edge compiles to: the kind row
/// carrying the relocation, the assembly row carrying the edge. The two families are the
/// whole of it — `relocate()` (`sdk/src/kind.ts`) emits nothing else.
fn relocated_rule_lock() -> Declarations {
    Declarations {
        kinds: vec![relocated_rule()],
        assembly: routes_to_edge(),
        ..Declarations::default()
    }
}

#[test]
fn a_relocated_builtins_added_edge_field_resolves_a_real_route() {
    let root = common::tmpdir("relocated-edge-resolves");
    // The SDK's sanctioned relocation form (`relocate(rule, { edgeFields: [...] })`)
    // compiles to exactly this pair of rows. The edge never rides the kind row — it is an
    // assembly `edge` keyed by its `from` kind — so the engine resolves it against the
    // relocated kind's members with no change of its own.
    write_relocated_rule_harness(&root, "standards");
    common::write_lock(&root, relocated_rule_lock(), Vec::new());

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a relocated built-in's added edge must resolve against a real skill ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_relocated_builtins_added_edge_field_still_catches_a_dangling_route() {
    let root = common::tmpdir("relocated-edge-dangles");
    // The conservation half of the case above: were the relocated kind's members never
    // discovered, there would be no edge to resolve and the clean run would pass
    // vacuously. Here the route names an absent skill — the run must fail, which it can
    // only do if the document at the relocated locus was read as a `rule` and its
    // `routes_to` field folded onto the graph.
    write_relocated_rule_harness(&root, "absent");
    common::write_lock(&root, relocated_rule_lock(), Vec::new());

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a dangling route off a relocated built-in must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("style")
            && run.output.contains("absent")
            && run.output.contains("routes_to"),
        "the finding names the relocated member, the dangling target, and the edge field, got:\n{}",
        run.output
    );
}

#[test]
fn an_acyclic_reference_graph_passes() {
    let root = common::tmpdir("acyclic");
    // `rule style → skill standards`, but the skill routes nowhere — even with both
    // edge kinds declared, the graph is a DAG, so `acyclic` is clean.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: mutual_routes_edges(),
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "an acyclic reference graph passes ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_cyclic_field_reference_graph_passes() {
    let root = common::tmpdir("cyclic");
    // `rule style → skill standards → rule style`: the rule routes to the skill and
    // the skill routes back to the rule. Both routes resolve, and a `routes_to` field is
    // not an import — acyclicity is founded on the import relation alone, so a mutual *field* reference is ordinary and the run is clean.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &routing_skill("standards", "style"),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: mutual_routes_edges(),
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a field-edge cycle is outside the import relation ⇒ zero, got:\n{}",
        run.output
    );
    assert!(
        !run.output.contains("graph.acyclic"),
        "no acyclicity finding may fire over declared reference fields, got:\n{}",
        run.output
    );
}

#[test]
fn a_cyclic_import_relation_fails_the_run() {
    let root = common::tmpdir("import-ring");
    // The relation acyclicity is founded on: two `memory` members whose `@import`
    // directives point at each other. Each import resolves to the other's file, so
    // neither is an unbacked pointer — the sole finding is the ring, which fails the
    // run. (Imports recurse to a bounded depth, so the ring's tail never loads.)
    common::write_skill(&root, "standards", &common::clean_skill("standards"));
    fs::write(
        root.join("CLAUDE.md"),
        "# Memory\n\nProject guidance.\n\n@docs/CLAUDE.md\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(
        root.join("docs/CLAUDE.md"),
        "# Docs\n\nScoped guidance.\n\n@../CLAUDE.md\n",
    )
    .unwrap();

    let run = common::check_in(&root, &["."], None);
    assert!(
        !run.ok,
        "a cycle in the import relation must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    let acyclic_findings = run.output.matches("graph.acyclic").count();
    assert_eq!(
        acyclic_findings, 1,
        "exactly one acyclicity finding names the ring, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("cycle")
            && run.output.contains("CLAUDE")
            && run.output.contains("docs:CLAUDE"),
        "the finding names the cycle and the members forming it, got:\n{}",
        run.output
    );
}

/// An inclusive `[min, max]` edge-count bound, either endpoint optional — the shape
/// each degree case declares.
fn edge_bound(min: Option<usize>, max: Option<usize>) -> EdgeBoundRow {
    EdgeBoundRow { min, max }
}

#[test]
fn a_self_registering_degree_bound_fires_when_the_node_is_pointed_at() {
    let root = common::tmpdir("degree-self-reg-fires");
    // The rule `style` routes to the skill `standards`, so `standards` has incoming
    // degree 1. A requirement declaring the skill self-registering (`incoming = { max = 0 }`,
    // "must not be pointed at") is violated — the run fails on the degree finding.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    // The skill `standards` opts into `gate`, placing it in the degree bound's
    // satisfier set.
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            requirements: vec![degree_requirement(
                Some("skill"),
                DegreeBoundRow {
                    incoming: Some(edge_bound(None, Some(0))),
                    outgoing: None,
                },
                None,
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "standards", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a self-registering skill that is pointed at must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("degree")
            && run.output.contains("incoming")
            && run.output.contains("standards"),
        "the finding names the degree bound, the direction, and the over-connected artifact, got:\n{}",
        run.output
    );
}

#[test]
fn a_self_registering_degree_bound_passes_when_the_node_is_not_pointed_at() {
    let root = common::tmpdir("degree-self-reg-passes");
    // Same edge and harness, but the bound ranges over the *rule* `style`: nothing
    // points at the rule (the only edge is rule → skill), so its incoming degree is
    // zero — inside `incoming = { max = 0 }`, and the run is clean.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    // The rule `style` opts into `gate`, so the bound ranges over it.
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            requirements: vec![degree_requirement(
                Some("rule"),
                DegreeBoundRow {
                    incoming: Some(edge_bound(None, Some(0))),
                    outgoing: None,
                },
                None,
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "rules", "style", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a self-registering rule that nothing points at passes ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_routed_degree_bound_passes_when_the_node_is_reachable() {
    let root = common::tmpdir("degree-routed-passes");
    // The rule routes to `standards`, so the skill has incoming degree 1 — inside the
    // open-above routed bound `incoming = { min = 1 }` ("must be reachable"). Clean.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    // The skill `standards` opts into `gate`, so the routed bound ranges over it.
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            requirements: vec![degree_requirement(
                Some("skill"),
                DegreeBoundRow {
                    incoming: Some(edge_bound(Some(1), None)),
                    outgoing: None,
                },
                None,
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "standards", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a routed skill that a rule reaches passes ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_routed_degree_bound_fires_when_the_node_is_unreachable() {
    let root = common::tmpdir("degree-routed-fires");
    // The bound ranges over the *rule* `style` and requires it reachable (`incoming =
    // { min = 1 }`), but nothing points at the rule (the only edge is rule → skill),
    // so its incoming degree is zero — outside the bound. The run fails on degree.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    // The rule `style` opts into `gate`, so the routed bound ranges over it.
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            requirements: vec![degree_requirement(
                Some("rule"),
                DegreeBoundRow {
                    incoming: Some(edge_bound(Some(1), None)),
                    outgoing: None,
                },
                None,
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "rules", "style", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a routed rule nothing reaches must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("degree")
            && run.output.contains("incoming")
            && run.output.contains("style"),
        "the finding names the degree bound, the direction, and the unreachable artifact, got:\n{}",
        run.output
    );
}

#[test]
fn a_kind_blind_degree_bound_ranges_over_the_opt_in_satisfier_instead_of_being_skipped() {
    let root = common::tmpdir("degree-kind-blind");
    // `gate` declares no `kind` at all. Its satisfier is the *rule* `style`, which
    // nothing points at — a kind-blind requirement's `degree` bound must still range
    // over the opt-in satisfier (whichever modeled kind it is), not be skipped for
    // lack of a declared `kind`.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            requirements: vec![degree_requirement(
                None,
                DegreeBoundRow {
                    incoming: Some(edge_bound(Some(1), None)),
                    outgoing: None,
                },
                None,
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "rules", "style", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a kind-blind requirement's degree bound must still fire ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("degree")
            && run.output.contains("incoming")
            && run.output.contains("style"),
        "the finding names the degree bound, the direction, and the unreachable satisfier, got:\n{}",
        run.output
    );
}

/// A floor-clean rule reaching one skill over *two* reference fields — the two-field
/// incidence a filtered bound ranges over. `routes_to` and `cites` are both unknown
/// rule keys the floor preserves, so the only finding a case can produce is the degree
/// one.
fn two_field_rule(routes_to: &str, cites: &str) -> String {
    format!(
        "---\n\
         routes_to: {routes_to}\n\
         cites: {cites}\n\
         ---\n\
         # Style\n\
         \n\
         Prefer the standards skill.\n"
    )
}

/// The two `routes_to`/`cites` edges off `rule`, both targeting skills — the declared
/// model a field-set filter selects within.
fn routes_to_and_cites_edges() -> Vec<AssemblyFactRow> {
    vec![
        common::edge("rule", "routes_to", "skill"),
        common::edge("rule", "cites", "skill"),
    ]
}

#[test]
fn a_filtered_degree_bound_ignores_another_fields_arcs() {
    let root = common::tmpdir("degree-filter-one-field");
    // The rule reaches `standards` over `routes_to` and over nothing else. The routed
    // bound (`incoming = { min = 1 }`) is filtered to `cites`, so it ranges over the
    // `cites` edges alone: the skill's filtered in-degree is zero and the bound fires,
    // where the same bound unfiltered would pass on the `routes_to` arc.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_and_cites_edges(),
            requirements: vec![degree_requirement(
                Some("skill"),
                DegreeBoundRow {
                    incoming: Some(edge_bound(Some(1), None)),
                    outgoing: None,
                },
                Some(&["cites"]),
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "standards", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a bound filtered to `cites` must not be satisfied by a `routes_to` arc ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("degree")
            && run.output.contains("incoming")
            && run.output.contains("standards"),
        "the finding names the degree bound, the direction, and the artifact no `cites` edge reaches, got:\n{}",
        run.output
    );
}

#[test]
fn a_filter_naming_two_fields_counts_both_edges_to_one_target() {
    let root = common::tmpdir("degree-filter-two-fields");
    // The rule reaches `standards` twice — once over `routes_to`, once over `cites`.
    // A filter naming both ranges over the *union* of the two fields' edges, so the skill's
    // in-degree is two, outside `incoming = { max = 1 }`. Collapsing the pair into one
    // field-blind arc would pass this and lose the finding.
    common::write_rule_skill_harness(
        &root,
        "style",
        &two_field_rule("standards", "standards"),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_and_cites_edges(),
            requirements: vec![degree_requirement(
                Some("skill"),
                DegreeBoundRow {
                    incoming: Some(edge_bound(None, Some(1))),
                    outgoing: None,
                },
                Some(&["routes_to", "cites"]),
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "standards", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "two fields reaching one target count two under a filter naming both ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("degree")
            && run.output.contains("incoming")
            && run.output.contains("standards"),
        "the finding names the degree bound, the direction, and the over-reached artifact, got:\n{}",
        run.output
    );
}

/// A floor-clean skill reaching another over *two* reference fields — the two-field
/// incidence a via set selects within. Either target may be empty, spelling a skill
/// that links over one field alone.
fn two_field_skill(name: &str, routes_to: &str, cites: &str) -> String {
    format!(
        "---\n\
         name: {name}\n\
         description: Use when {name} is the task at hand; not for anything else.\n\
         routes_to: {routes_to}\n\
         cites: {cites}\n\
         ---\n\
         # {name}\n\
         \n\
         Body.\n"
    )
}

/// The dead-chain corpus: the skill `a` routes to `b`, `b` to `c`
/// (optionally back to `b`, closing a ring inside the closure), and `d` routes nowhere.
/// The requirement `entrypoint`'s one satisfier is `a`, so the forward closure over
/// `routes_to` is `{a, b, c}` and `d` alone sits outside it.
fn write_dead_chain_harness(root: &Path, c_routes_back: bool) {
    common::write_skill(root, "a", &routing_skill("a", "b"));
    common::write_skill(root, "b", &routing_skill("b", "c"));
    if c_routes_back {
        common::write_skill(root, "c", &routing_skill("c", "b"));
    } else {
        common::write_skill(root, "c", &common::clean_skill("c"));
    }
    common::write_skill(root, "d", &common::clean_skill("d"));
}

/// The `entrypoint` requirement's declaration row — the role `reached-from` roots its
/// closure at. Kind-blind and not `required`: its whole job is to name the satisfier
/// set, never to demand one.
fn entrypoint_requirement() -> RequirementRow {
    common::requirement("entrypoint", false, None)
}

/// A `reached-from` clause row over the `skill` kind, rooted at `entrypoint` and
/// filtered to `via`. The roots ride the `target` column `membership`'s source set
/// does; the via set rides the shared `fields` column `degree`'s filter does.
fn reached_from_clause(via: Option<&[&str]>) -> ClauseRow {
    ClauseRow {
        kind: Some("skill".to_string()),
        target: Some("entrypoint".to_string()),
        fields: via.map(|set| set.iter().map(|field| (*field).to_string()).collect()),
        ..common::clause("reached-from", "required")
    }
}

/// The one `routes_to` edge off `skill`, targeting skills — the chain the closure walks.
fn skill_routes_to_edge() -> Vec<AssemblyFactRow> {
    vec![common::edge("skill", "routes_to", "skill")]
}

/// The members `rule` indicted, in report order — read off the github reporter's
/// one-line-per-finding rendering (`::error title=<rule>::<artifact>: <message>`).
/// One line per finding is the point: a one-letter member name is a substring of half
/// the human renderer's prose, so only the artifact column decides who fired.
fn indicted(run: &common::CheckRun, rule: &str) -> Vec<String> {
    let findings = run.findings();
    common::findings_for(&findings, rule)
        .into_iter()
        .filter_map(|line| line.split("::").nth(2))
        .filter_map(|body| body.split(':').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn a_reached_from_clause_fires_on_the_member_outside_the_closure() {
    let root = common::tmpdir("reached-from-dead-chain");
    // `a` (the sole satisfier of `entrypoint`) routes to `b`, `b` to `c`, and `d` links
    // to nothing. The closure over `routes_to` is `{a, b, c}`: the root holds trivially,
    // `b` and `c` hold transitively, and `d` alone is a finding.
    write_dead_chain_harness(&root, false);
    common::write_lock(
        &root,
        Declarations {
            assembly: skill_routes_to_edge(),
            requirements: vec![entrypoint_requirement()],
            clauses: vec![reached_from_clause(Some(&["routes_to"]))],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "a", &["entrypoint"]);

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        !run.ok,
        "an unreached member must fail the run ⇒ non-zero, got:\n{}",
        run.output
    );
    assert_eq!(
        indicted(&run, "skill.reached-from"),
        vec!["d"],
        "the closure holds the root and everything behind it; `d` alone fires, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("entrypoint") && run.output.contains("routes_to"),
        "the finding names the roots requirement and the via set, got:\n{}",
        run.output
    );
}

#[test]
fn a_one_hop_degree_floor_fires_on_the_root_the_closure_holds() {
    let root = common::tmpdir("reached-from-degree-contrast");
    // The same dead chain, judged by a one-hop `degree` floor instead: `incoming >= 1`
    // reads the arcs *at* each member, so the root `a` — which nothing points at — fires
    // beside `d`. That false positive on a declared entrypoint is exactly what the
    // closure predicate exists to retire.
    write_dead_chain_harness(&root, false);
    common::write_lock(
        &root,
        Declarations {
            assembly: skill_routes_to_edge(),
            requirements: vec![entrypoint_requirement()],
            clauses: vec![ClauseRow {
                kind: Some("skill".to_string()),
                degree: Some(DegreeBoundRow {
                    incoming: Some(edge_bound(Some(1), None)),
                    outgoing: None,
                }),
                fields: Some(vec!["routes_to".to_string()]),
                ..common::clause("degree", "required")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "a", &["entrypoint"]);

    let run = common::check_in(&root, &[], Some("github"));
    assert_eq!(
        indicted(&run, "skill.degree"),
        vec!["a", "d"],
        "a one-hop floor indicts the unpointed-at root as well as the orphan, got:\n{}",
        run.output
    );
}

#[test]
fn a_cycle_inside_the_closure_terminates_and_moves_no_verdict() {
    let root = common::tmpdir("reached-from-cycle");
    // The same corpus with `c` routing back to `b`: a ring sits inside the closure. The
    // walk visits each node once, so it terminates, and the verdict is unchanged — `d`
    // alone fires.
    write_dead_chain_harness(&root, true);
    common::write_lock(
        &root,
        Declarations {
            assembly: skill_routes_to_edge(),
            requirements: vec![entrypoint_requirement()],
            clauses: vec![reached_from_clause(Some(&["routes_to"]))],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "a", &["entrypoint"]);

    let run = common::check_in(&root, &[], Some("github"));
    assert_eq!(
        indicted(&run, "skill.reached-from"),
        vec!["d"],
        "a ring inside the closure changes no verdict, got:\n{}",
        run.output
    );
}

#[test]
fn a_via_set_naming_one_field_ignores_another_fields_arcs() {
    let root = common::tmpdir("reached-from-via-one-field");
    // `a` reaches `b` over `cites` and over nothing else. A via set naming `routes_to`
    // alone follows no arc out of the root, so the closure is `{a}` and both `b` and `d`
    // fire — where the same clause via `cites` would hold `b`.
    common::write_skill(&root, "a", &two_field_skill("a", "", "b"));
    common::write_skill(&root, "b", &common::clean_skill("b"));
    common::write_skill(&root, "d", &common::clean_skill("d"));
    let declarations = Declarations {
        assembly: vec![
            common::edge("skill", "routes_to", "skill"),
            common::edge("skill", "cites", "skill"),
        ],
        requirements: vec![entrypoint_requirement()],
        clauses: vec![reached_from_clause(Some(&["routes_to"]))],
        ..Declarations::default()
    };
    common::write_lock(&root, declarations.clone(), Vec::new());
    common::author_satisfies(&root, "skills", "a", &["entrypoint"]);

    let run = common::check_in(&root, &[], Some("github"));
    assert_eq!(
        indicted(&run, "skill.reached-from"),
        vec!["b", "d"],
        "a via set ranges over the fields it names and no others, got:\n{}",
        run.output
    );

    // The same corpus under a via set naming `cites`: the arc is now followed, so `b`
    // joins the closure and `d` alone is left outside it.
    let named = common::tmpdir("reached-from-via-named-field");
    common::write_skill(&named, "a", &two_field_skill("a", "", "b"));
    common::write_skill(&named, "b", &common::clean_skill("b"));
    common::write_skill(&named, "d", &common::clean_skill("d"));
    common::write_lock(
        &named,
        Declarations {
            clauses: vec![reached_from_clause(Some(&["cites"]))],
            ..declarations
        },
        Vec::new(),
    );
    common::author_satisfies(&named, "skills", "a", &["entrypoint"]);

    let run = common::check_in(&named, &[], Some("github"));
    assert_eq!(
        indicted(&run, "skill.reached-from"),
        vec!["d"],
        "the named field's arc carries the closure, got:\n{}",
        run.output
    );
}

#[test]
fn a_mention_carries_the_closure_only_where_the_via_set_names_it() {
    let root = common::tmpdir("reached-from-mention-unnamed");
    // `a` mentions `b` and declares no reference field at all. A mention joins the same
    // adjacency a declared edge does, but it carries its own `mention` field — so a via
    // set naming `routes_to` alone never follows it and `b` stays outside the closure.
    common::write_skill(&root, "a", &common::clean_skill("a"));
    common::write_skill(&root, "b", &common::clean_skill("b"));
    let declarations = Declarations {
        assembly: skill_routes_to_edge(),
        requirements: vec![entrypoint_requirement()],
        mentions: vec![common::mention("skill:a", "skill:b")],
        clauses: vec![reached_from_clause(Some(&["routes_to"]))],
        ..Declarations::default()
    };
    common::write_lock(&root, declarations.clone(), Vec::new());
    common::author_satisfies(&root, "skills", "a", &["entrypoint"]);

    let run = common::check_in(&root, &[], Some("github"));
    assert_eq!(
        indicted(&run, "skill.reached-from"),
        vec!["b"],
        "an unnamed mention carries no closure, got:\n{}",
        run.output
    );

    // The same corpus under a via set naming `mention`: the rendering claim is now an
    // arc the closure follows, and `b` holds.
    let named = common::tmpdir("reached-from-mention-named");
    common::write_skill(&named, "a", &common::clean_skill("a"));
    common::write_skill(&named, "b", &common::clean_skill("b"));
    common::write_lock(
        &named,
        Declarations {
            clauses: vec![reached_from_clause(Some(&["mention"]))],
            ..declarations
        },
        Vec::new(),
    );
    common::author_satisfies(&named, "skills", "a", &["entrypoint"]);

    let run = common::check_in(&named, &[], Some("github"));
    assert!(
        indicted(&run, "skill.reached-from").is_empty(),
        "a via set naming `mention` follows the mention arc, got:\n{}",
        run.output
    );
}

#[test]
fn a_selection_with_no_reached_from_clause_produces_no_finding() {
    let root = common::tmpdir("reached-from-no-clause");
    // The identical dead chain, with no `reached-from` clause declared anywhere: the
    // predicate is opt-in, so the orphan `d` is nobody's finding and the run is clean.
    write_dead_chain_harness(&root, false);
    common::write_lock(
        &root,
        Declarations {
            assembly: skill_routes_to_edge(),
            requirements: vec![entrypoint_requirement()],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "a", &["entrypoint"]);

    let run = common::check_in(&root, &[], Some("github"));
    assert!(
        indicted(&run, "skill.reached-from").is_empty(),
        "no declared clause, no closure and no finding, got:\n{}",
        run.output
    );
}

/// The `gate` requirement bound to `rule`, carrying an **advisory** `mention-reachable`
/// clause over `paths` → `paths`: the source rule's own scope field, and the field read
/// off the *mentioned* member for its gate. Advisory is the shipped severity — literal
/// containment can be wrong, so the check must not block.
fn mention_reachable_requirement() -> RequirementRow {
    RequirementRow {
        clauses: vec![ClauseRow {
            unit: None,
            id: None,
            field: Some("paths".to_string()),
            gate: Some("paths".to_string()),
            ..common::clause("mention-reachable", "advisory")
        }],
        ..common::requirement("gate", false, Some("rule"))
    }
}

/// Drive a `mention-reachable` case: a rule `style` scoped by `rule_paths` mentioning a
/// skill `standards` gated by `skill_paths`, with the clause bound to `style` via the
/// `gate` requirement's opt-in selection. `mention` carries the rule→skill mention row
/// when the case wants the graph to reach the target at all.
fn mention_reachable_run(
    slug: &str,
    rule_paths: Option<&str>,
    skill_paths: Option<&str>,
    mention_edge: bool,
) -> common::CheckRun {
    let root = common::tmpdir(slug);
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_rule(rule_paths),
        "standards",
        &common::gated_skill("standards", skill_paths),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: if mention_edge {
                vec![common::mention("rule:style", "skill:standards")]
            } else {
                Vec::new()
            },
            requirements: vec![mention_reachable_requirement()],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "rules", "style", &["gate"]);

    common::check_in(&root, &[], None)
}

/// The first diagnosis: a **scoped** source whose scope globs are not literally
/// contained in the mentioned target's gate. The rule loads under `src/**`, the skill is
/// invocable only once a `docs/**` file is read — so the mention fires exactly where the
/// skill cannot be invoked, and the harness answers "no such skill".
#[test]
fn a_scoped_source_outside_the_mentioned_targets_gate_is_an_advisory_finding() {
    let run = mention_reachable_run("mr-uncontained", Some("src/**"), Some("docs/**"), true);
    assert!(
        run.output.contains("mention-reachable")
            && run.output.contains("src/**")
            && run.output.contains("standards"),
        "the finding names the predicate, the uncovered scope glob, and the target, got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "the clause is advisory — glob containment can be wrong, so it must not block \
         the run ⇒ zero, got:\n{}",
        run.output
    );
}

/// The second diagnosis: an **unscoped** source mentioning a gated target. The rule is
/// always loaded, the skill only after a `docs/**` read — so every session outside the
/// gate carries an obligation it cannot act on. Killed the session's "the mention is
/// just early" position: the probe showed the sad path is a hard error.
#[test]
fn an_unscoped_source_mentioning_a_gated_target_is_an_advisory_finding() {
    let run = mention_reachable_run("mr-unscoped", None, Some("docs/**"), true);
    assert!(
        run.output.contains("mention-reachable")
            && run.output.contains("unscoped")
            && run.output.contains("standards"),
        "the finding names the predicate, the unscoped source, and the gated target, got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "the clause is advisory ⇒ zero, got:\n{}",
        run.output
    );
}

/// Literal containment holds: the source's every glob appears verbatim in the target's
/// gate, so the mention fires only where the skill is invocable — silent.
#[test]
fn a_source_scoped_inside_the_targets_gate_is_no_finding() {
    let run = mention_reachable_run("mr-contained", Some("docs/**"), Some("docs/**"), true);
    assert!(
        !run.output.contains("mention-reachable"),
        "a scope literally contained in the gate is no finding, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// An **ungated** target imposes nothing: with no `paths` on the skill, it is invocable
/// from the start, so the source's scope is unconstrained. The trigger is the target's
/// gate field carrying a value — never the source's scope, and never the kind.
#[test]
fn an_ungated_target_is_no_finding_whatever_the_source_scope() {
    let run = mention_reachable_run("mr-ungated", Some("src/**"), None, true);
    assert!(
        !run.output.contains("mention-reachable"),
        "an ungated target constrains no mention of it, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// The clause judges only the mentions a member **authored**: the same
/// would-be-uncontained scope and gate, with no mention edge between them, is silent. A
/// mention is obligation-free by default — this clause never invents one.
#[test]
fn a_target_the_mention_does_not_reach_is_no_finding() {
    let run = mention_reachable_run("mr-no-mention", Some("src/**"), Some("docs/**"), false);
    assert!(
        !run.output.contains("mention-reachable"),
        "no authored mention, no reachability claim to judge, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// The rendering claim carried on a **field edge** is judged, not only one riding the
/// separate mention family. A rule scoped to `src/**` whose `routes_to` field points at a
/// skill gated to `docs/**`, with no mention row at all: the field edge resolves into the
/// one shared enumeration, so `mention-reachable` ranges over it exactly as `degree`
/// does, and the reference fires where the skill cannot be invoked. Before the
/// unification this fail-opened — the edge was absent from the mention-only set the check
/// read, so it reported nothing while `degree` counted the same edge.
#[test]
fn a_mention_riding_a_field_edge_is_judged() {
    let root = common::tmpdir("mr-field-edge");
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(Some("src/**"), Some("standards")),
        "standards",
        &common::gated_skill("standards", Some("docs/**")),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            requirements: vec![mention_reachable_requirement()],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "rules", "style", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        run.output.contains("mention-reachable")
            && run.output.contains("src/**")
            && run.output.contains("standards"),
        "a field-edge reference to a gated target must be judged — naming the predicate, \
         the uncovered scope glob, and the target, got:\n{}",
        run.output
    );
    assert!(
        run.ok,
        "the clause is advisory — it must not block the run ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_deferred_mention_resolves_against_a_discovered_member_at_check() {
    let root = common::tmpdir("mention-resolves");
    // The rule `style` cites the skill `standards` through a mention riding the lock —
    // the shape a discovery-locus mention takes: emit deferred it, and check resolves it
    // against the discovered corpus. `standards` opts into a routed `incoming = { min = 1 }`
    // bound, so the mention counting toward its degree proves the edge resolved to the
    // real, discovered member — the run is clean.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "skill:standards")],
            requirements: vec![degree_requirement(
                Some("skill"),
                DegreeBoundRow {
                    incoming: Some(edge_bound(Some(1), None)),
                    outgoing: None,
                },
                None,
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "standards", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a mention resolving against a discovered member reaches it ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_mention_naming_no_discovered_member_leaves_the_target_unreached() {
    let root = common::tmpdir("mention-dangles");
    // The same routed `incoming = { min = 1 }` bound on the discovered `standards`, but the
    // rule's mention names `skill:ghost` — no such skill is discovered. The mention reaches
    // the real `standards` never, whose incoming degree stays zero, so the degree bound is
    // missed: the gate refuses, the same verdict a dangling declared edge earns (a dangling
    // mention also trips its own `root.resolves` finding — this case pins the degree miss).
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "skill:ghost")],
            requirements: vec![degree_requirement(
                Some("skill"),
                DegreeBoundRow {
                    incoming: Some(edge_bound(Some(1), None)),
                    outgoing: None,
                },
                None,
            )],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "skills", "standards", &["gate"]);

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a mention naming no discovered member reaches the real target never ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("degree")
            && run.output.contains("incoming")
            && run.output.contains("standards"),
        "the finding names the unreached discovered member and the bound it misses, got:\n{}",
        run.output
    );
}

#[test]
fn a_deferred_mention_to_an_absent_member_fires_a_route_finding() {
    let root = common::tmpdir("mention-route-dangles");
    // The rule `style` mentions `skill:ghost`, absent from the discovered corpus, and no
    // degree clause opts the mention into counting — so the deferred mention's own dangling
    // verdict is check's to own: a `root.resolves` finding naming the citing member and the
    // dangling target, the same verb a dangling declared edge trips.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "skill:ghost")],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a mention whose target is absent from the corpus dangles ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("root.resolves")
            && run.output.contains("rule:style")
            && run.output.contains("ghost"),
        "the route finding names its citing member and the dangling mention target, got:\n{}",
        run.output
    );
}

/// A strict-subset scope glob (e.g., `database/x/**/*.sql`) whose paths all match a
/// broader gate glob (e.g., `**/*.sql`) no longer fires uncontained. This tests the
/// subset-aware containment via glob pattern analysis, not just literal string containment.
#[test]
fn a_strict_subset_scope_glob_under_a_broader_gate_glob_is_no_finding() {
    let run = mention_reachable_run(
        "mr-subset-scope",
        Some("database/x/**/*.sql"),
        Some("**/*.sql"),
        true,
    );
    assert!(
        !run.output.contains("mention-reachable"),
        "a scope glob that is a subset of the gate glob should not fire, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// A scope glob with brace alternation like `**/*.{sql,md}` expands into multiple
/// witnesses and is contained when a gate glob covers all alternatives.
#[test]
fn a_brace_alternation_scope_glob_is_contained_in_a_matching_gate() {
    let run = mention_reachable_run(
        "mr-brace-alternation",
        Some("**/*.{sql,md}"),
        Some("**/*"),
        true,
    );
    assert!(
        !run.output.contains("mention-reachable"),
        "a scope glob with brace alternation should be contained in a broader gate, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// A scope glob with negated character class like `[!a]*.sql` concretizes to a
/// representative character that doesn't match the negated set, e.g., `b*.sql`.
#[test]
fn a_negated_char_class_scope_glob_is_contained_when_matching_gate() {
    let run = mention_reachable_run("mr-negated-class", Some("[!a]*.sql"), Some("*.sql"), true);
    assert!(
        !run.output.contains("mention-reachable"),
        "a scope glob with negated character class should be contained in a matching gate, got:\n{}",
        run.output
    );
    assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
}

/// One gate glob `globset` cannot compile (`[abc`) beside a compilable one makes every
/// scope contained, even a scope (`src/**`) the compilable glob alone would leave out.
#[test]
fn a_mention_scope_beside_an_uncompilable_gate_glob_raises_no_containment_finding() {
    let root = common::tmpdir("mr-uncompilable-gate-glob");
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_rule(Some("src/**")),
        "standards",
        "---\n\
         name: standards\n\
         description: Use when standards is the task at hand; not for anything else.\n\
         paths: [\"docs/**\", \"[abc\"]\n\
         ---\n\
         # standards\n\
         \n\
         Body.\n",
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "skill:standards")],
            requirements: vec![mention_reachable_requirement()],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "rules", "style", &["gate"]);
    let run = common::check_in(&root, &[], None);

    assert!(
        run.output.contains("glob-valid") && run.output.contains("[abc"),
        "the gate was read, and its uncompilable glob is reported where it belongs, got:\n{}",
        run.output
    );
    assert!(
        !run.output.contains("mention-reachable"),
        "an uncompilable gate glob is treated as matching, so no scope is uncontained, \
         got:\n{}",
        run.output
    );
}

/// A scope glob `globset` cannot compile (`[abc`) is contained in any gate, so a
/// mention from it to a skill gated elsewhere (`docs/**`) raises no containment finding.
#[test]
fn an_uncompilable_mention_scope_glob_raises_no_containment_finding() {
    let root = common::tmpdir("mr-uncompilable-scope-glob");
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_rule(Some("[abc")),
        "standards",
        &common::gated_skill("standards", Some("docs/**")),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "skill:standards")],
            requirements: vec![mention_reachable_requirement()],
            ..Declarations::default()
        },
        Vec::new(),
    );
    common::author_satisfies(&root, "rules", "style", &["gate"]);
    let run = common::check_in(&root, &[], None);

    assert!(
        run.output.contains("glob-valid") && run.output.contains("[abc"),
        "the scope was read, and its uncompilable glob is reported where it belongs, got:\n{}",
        run.output
    );
    assert!(
        !run.output.contains("mention-reachable"),
        "an uncompilable scope glob is contained in any gate, got:\n{}",
        run.output
    );
}

#[test]
fn a_mention_to_a_declared_requirement_stays_clean() {
    let root = common::tmpdir("mention-requirement-resolves");
    // A mention may name a bare requirement, resolved against the roster rather than the
    // by-kind corpus. `gate` is declared (advisory, so its own coverage never gates), so the
    // mention resolves and the run stays clean.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "gate")],
            requirements: vec![common::requirement("gate", false, None)],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        run.ok,
        "a mention naming a declared requirement resolves ⇒ zero, got:\n{}",
        run.output
    );
}

#[test]
fn a_mention_to_an_undeclared_requirement_fires_a_route_finding() {
    let root = common::tmpdir("mention-requirement-dangles");
    // The same bare-requirement mention, but no `gate` requirement is declared — the roster
    // resolves it nowhere, so check owns the dangling verdict exactly as it does an absent
    // member target.
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("standards")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            mentions: vec![common::mention("rule:style", "gate")],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_in(&root, &[], None);
    assert!(
        !run.ok,
        "a mention naming no declared requirement dangles ⇒ non-zero, got:\n{}",
        run.output
    );
    assert!(
        run.output.contains("root.resolves")
            && run.output.contains("rule:style")
            && run.output.contains("gate"),
        "the route finding names its citing member and the dangling requirement target, got:\n{}",
        run.output
    );
}

/// End-to-end proof that an edge field targeting an **embedded** kind resolves against
/// that kind's nested members. An embedded kind carries no kind-fact row — it reaches the
/// lock only through its host's `templates` column — so without the by-kind fold it reads
/// as unmodeled and every route over it dangles. Here a `service` layout host declares a
/// `serves` relationship edge into `domain` and nests one `domain` member off the lock's
/// `nested_member` family.
mod embedded_edge_targets {
    use super::*;
    use std::collections::BTreeMap;

    /// The `service` layout host: a lone document under `specs/` carrying a `purpose`
    /// field section and a `serves` relationship edge slot, hosting the embedded kinds
    /// named in `templates`.
    fn service_kind(templates: &[&str]) -> KindFactRow {
        KindFactRow {
            content: Some(LayoutRow {
                regions: vec![
                    common::field_region("purpose"),
                    common::field_region("serves"),
                ],
            }),
            templates: templates
                .iter()
                .map(|t| TemplateRow {
                    kind: (*t).to_string(),
                    path: None,
                })
                .collect(),
            ..common::kind_facts("service", "specs", "service.md")
        }
    }

    /// One embedded `domain` member nested under the `service` host — the lock row emit
    /// would derive, hand-authored so the case owns its whole corpus.
    fn domain_row(key: &str) -> NestedMemberRow {
        NestedMemberRow {
            host: "service:service".to_string(),
            kind: "domain".to_string(),
            key: key.to_string(),
            leaves: BTreeMap::new(),
            collections: Vec::new(),
            placed_edges: None,
            rendered_lines: None,
            rendered_chars: None,
        }
    }

    /// Write the `service` document whose `serves` slot names `target`.
    fn write_service(root: &Path, target: &str) {
        fs::write(
            root.join("specs/service.md"),
            format!("# Purpose\nA service.\n\n# Serves\n- {target}\n"),
        )
        .unwrap();
    }

    #[test]
    fn an_edge_targeting_an_embedded_kind_resolves_by_member_identity() {
        let root = common::scaffold("embedded-edge-resolves");
        // `service` serves the embedded domain `billing`, declared via the host's
        // `templates` and nested off the lock — the edge resolves by identity, clean.
        write_service(&root, "billing");
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&["domain"])],
                assembly: vec![common::edge("service", "serves", "domain")],
                nested_members: vec![domain_row("billing")],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            run.ok,
            "an edge to an embedded kind resolving to a declared nested member is clean, got:\n{}",
            run.output
        );
    }

    #[test]
    fn a_dangling_embedded_edge_entry_is_a_route_finding() {
        let root = common::scaffold("embedded-edge-dangling");
        // The domain `billing` is nested, but the host serves `absent` — a route over a
        // modeled embedded kind that resolves to no member, the graph's route finding.
        write_service(&root, "absent");
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&["domain"])],
                assembly: vec![common::edge("service", "serves", "domain")],
                nested_members: vec![domain_row("billing")],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "a dangling embedded-edge entry must fail the run ⇒ non-zero, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("service")
                && run.output.contains("absent")
                && run.output.contains("serves"),
            "the finding names the host, the dangling target, and the reference field, got:\n{}",
            run.output
        );
    }

    #[test]
    fn an_orphaned_nested_member_row_fails_at_admissibility() {
        let root = common::scaffold("embedded-nested-member-orphan");
        // A `domain` nested member is committed to the lock, but no host declares
        // `domain` as a nested template — no `templates` entry, no member collection. The
        // by-kind corpus would unmodel the orphan while the host-address read still
        // carries it; admissibility rejects the malformed lock instead, naming the kind.
        write_service(&root, "billing");
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&[])],
                nested_members: vec![domain_row("billing")],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "an orphaned nested-member row must fail the run ⇒ non-zero, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("domain")
                && run.output.contains("billing")
                && run.output.contains("nested"),
            "the finding names the orphaned kind, the member, and its nested-template class, got:\n{}",
            run.output
        );
    }

    #[test]
    fn a_file_child_template_never_admits_an_embedded_row_of_its_kind() {
        let root = common::scaffold("embedded-nested-member-file-child");
        // The host templates `domain` as a *file* child — its members own units at the
        // declared pattern, never a fence in the host's body. So a `domain` nested-member
        // row is as orphaned as if no template named the kind at all: a file-child
        // template declares no embedded layer to hang it on.
        write_service(&root, "billing");
        let host = KindFactRow {
            templates: vec![TemplateRow {
                kind: "domain".to_string(),
                path: Some("domains/*.md".to_string()),
            }],
            ..service_kind(&[])
        };
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![host],
                nested_members: vec![domain_row("billing")],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "a nested-member row of a file-templated kind must fail the run ⇒ non-zero, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("domain") && run.output.contains("nested"),
            "the finding names the kind and its nested-template class, got:\n{}",
            run.output
        );
    }

    #[test]
    fn an_edge_to_a_kind_no_host_declares_stays_an_admissibility_finding() {
        let root = common::scaffold("embedded-edge-unmodeled");
        // No host declares `domain` — no `templates` entry, no nested member — so it is
        // genuinely unmodeled: the edge is an admissibility fault, not a route dangle.
        write_service(&root, "billing");
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&[])],
                assembly: vec![common::edge("service", "serves", "domain")],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "an edge to an undeclared kind must fail the run ⇒ non-zero, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("domain") && run.output.contains("does not model"),
            "the finding names the unmodeled kind as an admissibility fault, got:\n{}",
            run.output
        );
    }

    #[test]
    fn a_nested_member_resolves_via_host_qualified_address() {
        let root = common::scaffold("embedded-edge-host-qualified");
        // Write two services that both host `domain` members
        fs::write(
            root.join("specs/service.md"),
            "# Purpose\nFirst service.\n\n# Serves\n- service:other/domain/common\n",
        )
        .unwrap();
        fs::write(
            root.join("specs/other.md"),
            "# Purpose\nOther service.\n\n# Serves\n- service:service/domain/common\n",
        )
        .unwrap();

        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&["domain"])],
                assembly: vec![common::edge("service", "serves", "domain")],
                nested_members: vec![
                    NestedMemberRow {
                        host: "service:service".to_string(),
                        kind: "domain".to_string(),
                        key: "common".to_string(),
                        leaves: BTreeMap::new(),
                        collections: Vec::new(),
                        placed_edges: None,
                        rendered_lines: None,
                        rendered_chars: None,
                    },
                    NestedMemberRow {
                        host: "service:other".to_string(),
                        kind: "domain".to_string(),
                        key: "common".to_string(),
                        leaves: BTreeMap::new(),
                        collections: Vec::new(),
                        placed_edges: None,
                        rendered_lines: None,
                        rendered_chars: None,
                    },
                ],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            run.ok,
            "edges targeting different nested members with the same key via host-qualified addresses must resolve correctly, got:\n{}",
            run.output
        );
    }

    #[test]
    fn a_bare_nested_member_address_two_hosts_carry_refuses() {
        let root = common::scaffold("embedded-edge-bare-ambiguous");
        // Write two services, both with a `common` domain member. The bare `common` on an
        // edge names both and therefore neither: resolution is total, so the run refuses
        // naming every carrier host and pointing at the host-qualified spelling — where it
        // once took the first match ("ambiguous but deterministic").
        fs::write(
            root.join("specs/service.md"),
            "# Purpose\nFirst service.\n\n# Serves\n- common\n",
        )
        .unwrap();
        fs::write(root.join("specs/other.md"), "# Purpose\nOther service.\n\n").unwrap();

        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&["domain"])],
                assembly: vec![common::edge("service", "serves", "domain")],
                nested_members: vec![
                    NestedMemberRow {
                        host: "service:service".to_string(),
                        kind: "domain".to_string(),
                        key: "common".to_string(),
                        leaves: BTreeMap::new(),
                        collections: Vec::new(),
                        placed_edges: None,
                        rendered_lines: None,
                        rendered_chars: None,
                    },
                    NestedMemberRow {
                        host: "service:other".to_string(),
                        kind: "domain".to_string(),
                        key: "common".to_string(),
                        leaves: BTreeMap::new(),
                        collections: Vec::new(),
                        placed_edges: None,
                        rendered_lines: None,
                        rendered_chars: None,
                    },
                ],
                ..Declarations::default()
            },
            Vec::new(),
        );

        // The github reporter, so the refusal is scraped as one whole finding line.
        let run = common::check_in(&root, &[], Some("github"));
        assert!(
            !run.ok,
            "a bare key two hosts carry names no member, got:\n{}",
            run.output
        );
        let findings = run.findings();
        let route = common::findings_for(&findings, "root.resolves");
        assert_eq!(
            route.len(),
            1,
            "one refusal for the one ambiguous edge, got:\n{}",
            run.output
        );
        for carrier in ["`service:service`", "`service:other`"] {
            assert!(
                route[0].contains(carrier),
                "the refusal names every carrier host ({carrier}), got: {}",
                route[0]
            );
        }
        assert!(
            route[0].contains("<host-address>/<kind>/<key>"),
            "the refusal points at the spelling that resolves, got: {}",
            route[0]
        );
    }

    #[test]
    fn a_host_qualified_spelling_of_the_same_key_still_resolves() {
        // The twin of the refusal above over the identical corpus: the long form names
        // exactly one of the two same-keyed members, so the same edge resolves clean.
        let root = common::scaffold("embedded-edge-bare-ambiguous-qualified");
        fs::write(
            root.join("specs/service.md"),
            "# Purpose\nFirst service.\n\n# Serves\n- service:other/domain/common\n",
        )
        .unwrap();
        fs::write(root.join("specs/other.md"), "# Purpose\nOther service.\n\n").unwrap();

        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&["domain"])],
                assembly: vec![common::edge("service", "serves", "domain")],
                nested_members: vec![
                    NestedMemberRow {
                        host: "service:service".to_string(),
                        kind: "domain".to_string(),
                        key: "common".to_string(),
                        leaves: BTreeMap::new(),
                        collections: Vec::new(),
                        placed_edges: None,
                        rendered_lines: None,
                        rendered_chars: None,
                    },
                    NestedMemberRow {
                        host: "service:other".to_string(),
                        kind: "domain".to_string(),
                        key: "common".to_string(),
                        leaves: BTreeMap::new(),
                        collections: Vec::new(),
                        placed_edges: None,
                        rendered_lines: None,
                        rendered_chars: None,
                    },
                ],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            run.ok,
            "the host-qualified spelling names one member, got:\n{}",
            run.output
        );
    }

    /// The nested member's whole address — the one spelling every mention finding over it
    /// must name it by, and the id its `Features` already carry.
    const BILLING: &str = "service:service/domain/billing";

    /// The same `billing` domain, gated by a `paths` leaf — a nested member with a gate a
    /// `mention-reachable` clause can read off it, exactly as a file member's frontmatter.
    fn gated_domain_row(paths: &str) -> NestedMemberRow {
        NestedMemberRow {
            leaves: BTreeMap::from([("paths".to_string(), paths.into())]),
            ..domain_row("billing")
        }
    }

    /// Drive a `mention-reachable` case whose **target** is the nested `billing` domain
    /// gated to `docs/**`: a rule `style` scoped by `rule_paths` mentioning it by its whole
    /// address, with the clause bound to `style` off the `gate` requirement.
    fn nested_target_run(slug: &str, rule_paths: Option<&str>) -> common::CheckRun {
        let root = common::scaffold(slug);
        write_service(&root, "billing");
        common::write_sibling(
            &root,
            ".claude/rules/style.md",
            &common::scoped_rule(rule_paths),
        );
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&["domain"])],
                nested_members: vec![gated_domain_row("docs/**")],
                mentions: vec![common::mention("rule:style", BILLING)],
                requirements: vec![mention_reachable_requirement()],
                ..Declarations::default()
            },
            Vec::new(),
        );
        common::author_satisfies(&root, "rules", "style", &["gate"]);

        common::check_in(&root, &[], None)
    }

    /// A `mention-reachable` finding whose target is a nested member names that member's
    /// whole address and nothing else. A nested member's node is `(<nested-kind>,
    /// <whole-address>)`, so a finding that colon-joins the two halves back together spells
    /// `domain:service:service/domain/billing` — an address no author ever wrote and no
    /// reader parses. Both message arms are pinned: the unscoped source and the
    /// uncontained-scope one each named the target by hand.
    #[test]
    fn a_mention_reachable_finding_names_a_nested_target_by_its_whole_address() {
        for (slug, rule_paths) in [
            ("mr-nested-unscoped", None),
            ("mr-nested-uncontained", Some("src/**")),
        ] {
            let run = nested_target_run(slug, rule_paths);
            assert!(
                run.output.contains("mention-reachable") && run.output.contains(BILLING),
                "the finding names the predicate and the nested target's whole address, got:\n{}",
                run.output
            );
            assert!(
                !run.output.contains(&format!("domain:{BILLING}")),
                "and never its kind colon-joined onto that address, got:\n{}",
                run.output
            );
        }
    }

    /// The route family's source-side twin: a mention *from* a nested member names that
    /// member's whole address once. `edge.from` comes off the same node grammar as
    /// `edge.to`, so the hand-rolled `kind:id` spelling doubled a body-carried mention's
    /// source — locus and message both.
    #[test]
    fn a_dangling_mention_from_a_nested_source_names_it_by_its_whole_address() {
        let root = common::scaffold("mention-route-nested-source");
        // The `billing` domain mentions `skill:ghost`, absent from the corpus: the deferred
        // mention's dangling verdict is check's, and it names its citing member.
        write_service(&root, "billing");
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&["domain"])],
                nested_members: vec![domain_row("billing")],
                mentions: vec![common::mention(BILLING, "skill:ghost")],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], Some("github"));
        assert!(
            !run.ok,
            "a mention whose target is absent from the corpus dangles ⇒ non-zero, got:\n{}",
            run.output
        );
        let findings = run.findings();
        let route = common::findings_for(&findings, "root.resolves");
        assert_eq!(
            route.len(),
            1,
            "one dangling verdict for the one mention, got:\n{}",
            run.output
        );
        assert!(
            route[0].contains(BILLING) && route[0].contains("ghost"),
            "the finding names its nested citing member and the dangling target, got: {}",
            route[0]
        );
        assert!(
            !route[0].contains(&format!("domain:{BILLING}")),
            "and never doubles the source's kind onto its address, got: {}",
            route[0]
        );
    }

    /// The same family at **leaf grain**: a mention whose target is a leaf address under a
    /// composed nested member reports the missing *leaf*, never a missing member. The host
    /// `billing` is right there in the corpus — it is only the `ghost` leaf inside it that
    /// is absent — so `resolves to no member` would send the reader after a member that
    /// exists, and would contradict `explain`, which narrates the very same target as a
    /// leaf.
    #[test]
    fn a_dangling_mention_to_a_leaf_address_names_the_leaf_grain() {
        let root = common::scaffold("mention-route-dangling-leaf");
        // `billing` is composed and carries a `paths` leaf, but no `ghost` one: the leaf
        // address dangles while its host nested member resolves.
        write_service(&root, "billing");
        let ghost = format!("{BILLING}/ghost");
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![service_kind(&["domain"])],
                nested_members: vec![gated_domain_row("docs/**")],
                mentions: vec![common::mention(BILLING, &ghost)],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], Some("github"));
        assert!(
            !run.ok,
            "a mention to a leaf no nested member carries dangles ⇒ non-zero, got:\n{}",
            run.output
        );
        let findings = run.findings();
        let route = common::findings_for(&findings, "root.resolves");
        assert_eq!(
            route.len(),
            1,
            "one dangling verdict for the one mention, got:\n{}",
            run.output
        );
        assert!(
            route[0].contains(&ghost),
            "the finding names the target at leaf grain, got: {}",
            route[0]
        );
        assert!(
            route[0].contains("resolves to no leaf"),
            "and says which grain the corpus was searched at, got: {}",
            route[0]
        );
        assert!(
            !route[0].contains("resolves to no member"),
            "never claiming the composed host member is the thing that is missing, got: {}",
            route[0]
        );
    }
}

/// End-to-end proof of the **source** side of the same grain: an embedded member's own
/// edge field resolves, and counts for degree exactly as a frontmatter field's does.
///
/// The two halves this pins were separately broken. An embedded kind's declared edge
/// fields reached no assembly `edge` fact, so the edge did not exist; and an embedded
/// member's edge leaf is the target's full `kind:name` address, not the bare identity a
/// frontmatter field carries, so the edge resolved to nothing even once declared. Both
/// failed silently — every `degree({incoming})` over the target simply read 0.
mod embedded_edge_sources {
    use super::*;
    use std::collections::BTreeMap;

    /// The `article` layout host: a lone document under `specs/`, hosting the embedded
    /// `citation` members its `templates` column admits.
    fn article_kind() -> KindFactRow {
        KindFactRow {
            templates: vec![TemplateRow {
                kind: "citation".to_string(),
                path: None,
            }],
            ..common::kind_facts("article", "specs", "article.md")
        }
    }

    /// One embedded `citation` nested under the `article` host, its `source` edge leaf
    /// spelled exactly as emit derives it — the target's full `kind:name` address.
    fn citation_row(source: &str) -> NestedMemberRow {
        NestedMemberRow {
            host: "article:article".to_string(),
            kind: "citation".to_string(),
            key: "the-standard".to_string(),
            leaves: BTreeMap::from([("source".to_string(), source.into())]),
            collections: Vec::new(),
            placed_edges: None,
            rendered_lines: None,
            rendered_chars: None,
        }
    }

    /// The harness both cases open on: the `article` host document, and the skill
    /// `data-access` the citation points at, opted into the `gate` requirement so a
    /// degree bound ranges over it.
    fn write_cited_harness(root: &Path) {
        fs::write(root.join("specs/article.md"), "# Article\n\nBody.\n").unwrap();
        common::write_skill(root, "data-access", &common::clean_skill("data-access"));
    }

    /// The lock both cases commit: the `citation.source → skill` edge, one citation
    /// naming `source`, and a `gate` requirement demanding every satisfier be pointed at
    /// (`incoming = { min = 1 }`).
    fn cited_lock(root: &Path, source: &str) {
        common::write_lock(
            root,
            Declarations {
                kinds: vec![article_kind()],
                assembly: vec![common::edge("citation", "source", "skill")],
                nested_members: vec![citation_row(source)],
                requirements: vec![degree_requirement(
                    Some("skill"),
                    DegreeBoundRow {
                        incoming: Some(edge_bound(Some(1), None)),
                        outgoing: None,
                    },
                    None,
                )],
                ..Declarations::default()
            },
            Vec::new(),
        );
        common::author_satisfies(root, "skills", "data-access", &["gate"]);
    }

    #[test]
    fn an_address_spelled_embedded_edge_leaf_resolves_and_counts_for_degree() {
        let root = common::scaffold("embedded-edge-source-resolves");
        write_cited_harness(&root);
        // The citation cites `skill:data-access` — the address spelling emit writes. The
        // edge resolves by identity within `skill`, so `data-access` has incoming degree
        // 1 and clears its `min = 1` bound: the reach clause a consumer's citations are
        // judged by, with no leaf-mention shim.
        cited_lock(&root, "skill:data-access");

        let run = common::check_in(&root, &[], None);
        assert!(
            run.ok,
            "an embedded member's address-spelled edge leaf resolves and counts toward \
             its target's incoming degree, got:\n{}",
            run.output
        );
    }

    #[test]
    fn an_embedded_edge_leaf_naming_an_absent_member_fires_a_route_finding() {
        let root = common::scaffold("embedded-edge-source-deferred");
        write_cited_harness(&root);
        // The check-side twin of `a_deferred_mention_to_an_absent_member_fires_a_route_finding`,
        // and the non-vacuity proof that emit's deferral hands a real verdict over rather
        // than dropping one: `skill:ghost` names the edge's own target kind, so emit derived
        // no facts and wrote the address through (`sdk/src/emit.ts`'s `edgeTargetFacts`).
        // No skill named `ghost` is discovered here, so the lifted edge dangles and
        // `root.resolves` fires — no degree clause needed to opt the reference into counting.
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![article_kind()],
                assembly: vec![common::edge("citation", "source", "skill")],
                nested_members: vec![citation_row("skill:ghost")],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "an embedded member's edge leaf naming an absent member dangles ⇒ non-zero, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("root.resolves")
                && run.output.contains("article:article/citation/the-standard")
                && run.output.contains("ghost"),
            "the route finding names the citing embedded member at nested-address grain and \
             the dangling target, got:\n{}",
            run.output
        );
    }

    #[test]
    fn an_embedded_edge_leaf_addressing_another_kind_stays_dangling() {
        let root = common::scaffold("embedded-edge-source-cross-kind");
        write_cited_harness(&root);
        // `rule:data-access` names the edge's *target kind* wrong. Normalizing the
        // spelling is not cross-attribution: the address is not `edge.to`'s, so it
        // resolves to nothing and dangles under the name its author actually wrote —
        // never onto the same-named skill next door.
        cited_lock(&root, "rule:data-access");

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "an edge leaf addressing a kind that is not the edge's target must fail the \
             run ⇒ non-zero, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("rule:data-access"),
            "the route finding names the authored spelling, not a normalized identity, got:\n{}",
            run.output
        );
    }
}

/// The **source-side twin** of `embedded_edge_sources`, over `mention-reachable`: an
/// edge a host's *body-carried* member declares is judged under the **host's** scope, not
/// the embedded member's own (which carries none). The embedded source keys to
/// `(consult, cite)`, so the host's `(manual, manual)` source never matched it — a
/// body-carried consult escaping the host's scope stayed silent while `explain` showed
/// the edge. The host attribution mirrors the target-side `target_identity` seam.
mod embedded_edge_source_scope {
    use super::*;
    use std::collections::BTreeMap;

    /// The `manual` host kind: a lone document under `specs/`, scoped by its own `paths`
    /// frontmatter and hosting the embedded `consult` members its `templates` column
    /// admits.
    fn manual_kind() -> KindFactRow {
        KindFactRow {
            templates: vec![TemplateRow {
                kind: "consult".to_string(),
                path: None,
            }],
            ..common::kind_facts("manual", "specs", "manual.md")
        }
    }

    /// One embedded `consult` nested under the `manual` host, its `target` edge leaf
    /// spelled as emit derives it — the skill's full `kind:name` address.
    fn consult_row() -> NestedMemberRow {
        NestedMemberRow {
            host: "manual:manual".to_string(),
            kind: "consult".to_string(),
            key: "cite-service".to_string(),
            leaves: BTreeMap::from([("target".to_string(), "skill:data-access".into())]),
            collections: Vec::new(),
            placed_edges: None,
            rendered_lines: None,
            rendered_chars: None,
        }
    }

    /// The `mention-reachable` requirement bound to the `manual` host kind: its own
    /// `paths` scope read against the mentioned member's `paths` gate, advisory so it
    /// never blocks the run.
    fn manual_reach_requirement() -> RequirementRow {
        RequirementRow {
            clauses: vec![ClauseRow {
                unit: None,
                id: None,
                field: Some("paths".to_string()),
                gate: Some("paths".to_string()),
                ..common::clause("mention-reachable", "advisory")
            }],
            ..common::requirement("gate", false, Some("manual"))
        }
    }

    /// The harness both cases open on: the `manual` host document scoped by `host_paths`,
    /// and the skill `data-access` the consult points at, gated to `docs/**`.
    fn write_cited_harness(root: &Path, host_paths: &str) {
        fs::write(
            root.join("specs/manual.md"),
            format!("---\npaths: [\"{host_paths}\"]\n---\n# Manual\n\nBody.\n"),
        )
        .unwrap();
        common::write_skill(
            root,
            "data-access",
            &common::gated_skill("data-access", Some("docs/**")),
        );
    }

    /// The lock both cases commit: the `consult.target → skill` edge, one consult naming
    /// `skill:data-access`, the `mention-reachable` requirement, and the host's opt-in.
    fn cited_lock(root: &Path) {
        common::write_lock(
            root,
            Declarations {
                kinds: vec![manual_kind()],
                assembly: vec![common::edge("consult", "target", "skill")],
                nested_members: vec![consult_row()],
                requirements: vec![manual_reach_requirement()],
                satisfies: vec![SatisfiesRow {
                    member: "manual:manual".to_string(),
                    requirement: "gate".to_string(),
                }],
                ..Declarations::default()
            },
            Vec::new(),
        );
    }

    #[test]
    fn a_body_carried_consult_outside_the_hosts_scope_is_a_finding() {
        let root = common::scaffold("embedded-source-scope-uncontained");
        // The host is scoped to `src/**`; its body-carried consult of `data-access`
        // (gated to `docs/**`) fires exactly where that skill cannot be invoked. Judged
        // under the host's scope, the escape is a finding — not the silence the host's
        // own source never matching the embedded edge once left.
        write_cited_harness(&root, "src/**");
        cited_lock(&root);

        let run = common::check_in(&root, &[], None);
        assert!(
            run.output.contains("mention-reachable")
                && run.output.contains("src/**")
                && run.output.contains("data-access"),
            "a body-carried consult outside the host's scope names the predicate, the \
             uncovered host glob, and the target, got:\n{}",
            run.output
        );
        assert!(
            run.ok,
            "the clause is advisory — it must not block the run ⇒ zero, got:\n{}",
            run.output
        );
    }

    #[test]
    fn a_body_carried_consult_inside_the_hosts_scope_is_silent() {
        let root = common::scaffold("embedded-source-scope-contained");
        // The host is scoped to `docs/**`, literally containing the `data-access` gate,
        // so the consult fires only where the skill is invocable: silent.
        write_cited_harness(&root, "docs/**");
        cited_lock(&root);

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.output.contains("mention-reachable"),
            "a host scope literally contained in the target's gate is no finding, got:\n{}",
            run.output
        );
        assert!(run.ok, "and the run is clean ⇒ zero, got:\n{}", run.output);
    }
}

/// Library-level fixture proof of the `reachable` predicate: the pure machinery over
/// constructed `Features`, judged under the **root member's** own `reachable` clause —
/// the one channel both the severity a finding gates at and the guidance it teaches
/// through arrive on. The gate-level suite (`tests/it/root_contract.rs`) composes that
/// clause off the lock, so the direct-call suite and the gate agree on who declares it.
mod reachability {
    use std::collections::BTreeMap;

    use serde_json::Value as JsonValue;
    use temper::check::Severity;
    use temper::contract::{Predicate, Severity as Declared};
    use temper::engine::{Selection, Selector};
    use temper::extract::Features;
    use temper::graph::{ResolvedEdge, reachable};
    use temper::kind::Registration;

    /// The root selection binding one `reachable` clause at `severity`, optionally
    /// carrying `guidance` — the opt-in the judge locates, and the sole source of both
    /// channels its findings report. `members` stays empty: the predicate ranges over
    /// `by_kind`, never the selection's own member list.
    fn bound(severity: Declared, guidance: Option<&str>) -> Vec<Selection<'static>> {
        vec![crate::common::one_clause_selection(
            Selector::Root,
            severity,
            Predicate::Reachable,
            guidance,
            Vec::new(),
        )]
    }

    /// A member carrying an id and, optionally, one frontmatter field — the only inputs
    /// the reachability predicate reads (the id for the finding, the named registration
    /// field for the edge). Everything else is inert.
    fn member(id: &str, field: Option<(&str, JsonValue)>) -> Features {
        let mut fields = BTreeMap::new();
        if let Some((name, value)) = field {
            fields.insert(name.to_string(), value);
        }
        Features {
            fields,
            body_lines: 1,
            source_dir: Some(id.to_string()),
            ..crate::common::features(id)
        }
    }

    /// A `description-trigger` registration over the named field.
    fn description_trigger(field: &str) -> Registration {
        Registration::DescriptionTrigger {
            field: field.to_string(),
        }
    }

    /// A `paths-match` registration over the named field.
    fn paths_match(field: &str) -> Registration {
        Registration::PathsMatch {
            field: field.to_string(),
        }
    }

    /// An observed directive edge `from` one member `to` another — the member→member
    /// occurrence [`classify_directives`](temper::graph) yields and reachability closes
    /// over. Each endpoint is a `(kind, id)` node.
    fn import_edge(from: (&str, &str), to: (&str, &str)) -> ResolvedEdge {
        ResolvedEdge {
            from: (from.0.to_string(), from.1.to_string()),
            field: "at-import".to_string(),
            to: (to.0.to_string(), to.1.to_string()),
        }
    }

    #[test]
    fn a_live_registration_edge_is_reachable() {
        // A skill with a non-empty `description` (a live description-trigger) and a rule
        // whose `paths` glob matches a repo file (a live paths-match) each have a live
        // inbound edge from the world — nothing fires.
        let skills = [member(
            "standards",
            Some((
                "description",
                JsonValue::String("Use when styling the code.".to_string()),
            )),
        )];
        let rules = [member(
            "style",
            Some(("paths", JsonValue::String("src/**/*.rs".to_string()))),
        )];
        let by_kind: BTreeMap<&str, &[Features]> =
            BTreeMap::from([("skill", &skills[..]), ("rule", &rules[..])]);
        let registrations = BTreeMap::from([
            ("skill", vec![description_trigger("description")]),
            ("rule", vec![paths_match("paths")]),
        ]);
        let files = vec!["src/graph.rs".to_string()];
        assert!(
            reachable(
                &bound(Declared::Required, None),
                &registrations,
                &by_kind,
                &files,
                &Default::default(),
                &[],
                &[],
            )
            .is_empty()
        );
    }

    #[test]
    fn a_blank_description_trigger_field_is_unreachable() {
        // The skill declares a description-trigger on `description`, but the field is
        // whitespace-only — the harness has nothing to load, a dead inbound edge.
        let skills = [member(
            "standards",
            Some(("description", JsonValue::String(" ".to_string()))),
        )];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
        let registrations = BTreeMap::from([("skill", vec![description_trigger("description")])]);

        let diags = reachable(
            &bound(Declared::Required, None),
            &registrations,
            &by_kind,
            &[],
            &Default::default(),
            &[],
            &[],
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].severity, Severity::Error);
        assert_eq!(diags[0].rule, "root.reachable");
        assert_eq!(diags[0].artifact, "standards");
        assert!(diags[0].message.contains("description"));
        assert!(diags[0].message.contains("world"));

        // The severity is the root clause's: the same dead edge at `advisory` is a warn,
        // so a required-vs-advisory reachability declaration is honored.
        let advisory = reachable(
            &bound(Declared::Advisory, None),
            &registrations,
            &by_kind,
            &[],
            &Default::default(),
            &[],
            &[],
        );
        assert_eq!(advisory.len(), 1);
        assert_eq!(advisory[0].severity, Severity::Warn);
    }

    #[test]
    fn a_zero_match_paths_glob_is_unreachable() {
        // The rule declares a paths-match on `paths`, but its glob matches no file in
        // the supplied repo file-set — the harness activates it never.
        let rules = [member(
            "style",
            Some(("paths", JsonValue::String("docs/**/*.md".to_string()))),
        )];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("rule", &rules[..])]);
        let registrations = BTreeMap::from([("rule", vec![paths_match("paths")])]);
        let files = vec!["src/graph.rs".to_string(), "README.md".to_string()];

        let diags = reachable(
            &bound(Declared::Required, None),
            &registrations,
            &by_kind,
            &files,
            &Default::default(),
            &[],
            &[],
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "root.reachable");
        assert_eq!(diags[0].artifact, "style");
        assert!(diags[0].message.contains("paths"));
        assert!(diags[0].message.contains("world"));
    }

    #[test]
    fn an_absent_or_blank_paths_field_is_reachable() {
        // An unscoped rule declares a paths-match registration but carries no `paths` field
        // (or a whitespace-only one) — the harness falls back to unconditional loading,
        // so the inbound edge is live, not dead.
        let absent = member("global", None);
        let blank = member(
            "blank",
            Some(("paths", JsonValue::String("   ".to_string()))),
        );
        let rules = [absent, blank];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("rule", &rules[..])]);
        let registrations = BTreeMap::from([("rule", vec![paths_match("paths")])]);
        // A non-empty repo file-set the absent/blank field is *not* tested against.
        let files = vec!["src/graph.rs".to_string()];

        assert!(
            reachable(
                &bound(Declared::Required, None),
                &registrations,
                &by_kind,
                &files,
                &Default::default(),
                &[],
                &[],
            )
            .is_empty()
        );
    }

    #[test]
    fn a_kind_that_declares_no_registration_is_not_subject() {
        // The corpus holds a skill with a blank `description`, but no kind declares an
        // registration (the map is empty) — the predicate ranges over declared edges only,
        // so nothing fires. `temper` never invents an edge the kind did not declare.
        let skills = [member(
            "standards",
            Some(("description", JsonValue::String("".to_string()))),
        )];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
        let registrations: BTreeMap<&str, Vec<Registration>> = BTreeMap::new();

        assert!(
            reachable(
                &bound(Declared::Required, None),
                &registrations,
                &by_kind,
                &[],
                &Default::default(),
                &[],
                &[],
            )
            .is_empty()
        );
    }

    #[test]
    fn a_dead_own_member_imported_by_a_reachable_member_is_live() {
        // The rule `scoped` has a zero-match `paths` glob — its own world-edge is dead.
        // But the memory member `root` declares no registration (unconditionally live) and
        // imports it, so the closure carries `root`'s liveness across the directive edge:
        // `scoped` is reachable, and no finding fires. This is the false positive the
        // slice fixes.
        let memories = [member("root", None)];
        let rules = [member(
            "scoped",
            Some(("paths", JsonValue::String("nowhere/**/*.md".to_string()))),
        )];
        let by_kind: BTreeMap<&str, &[Features]> =
            BTreeMap::from([("memory", &memories[..]), ("rule", &rules[..])]);
        // Only `rule` declares a registration; `memory` is absent ⇒ always live.
        let registrations = BTreeMap::from([("rule", vec![paths_match("paths")])]);
        let edges = [import_edge(("memory", "root"), ("rule", "scoped"))];
        let files = vec!["src/graph.rs".to_string()];

        assert!(
            reachable(
                &bound(Declared::Required, None),
                &registrations,
                &by_kind,
                &files,
                &Default::default(),
                &[],
                &edges,
            )
            .is_empty()
        );
    }

    #[test]
    fn a_member_imported_only_by_a_dead_member_stays_dead() {
        // Both skills have a blank `description` — dead own-edges. `importer` imports
        // `target`, but a dead importer carries no liveness, so `target` is *not* rescued:
        // both fire. Liveness inherits only from a *reachable* importer.
        let skills = [
            member(
                "importer",
                Some(("description", JsonValue::String(" ".to_string()))),
            ),
            member(
                "target",
                Some(("description", JsonValue::String(" ".to_string()))),
            ),
        ];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
        let registrations = BTreeMap::from([("skill", vec![description_trigger("description")])]);
        let edges = [import_edge(("skill", "importer"), ("skill", "target"))];

        let diags = reachable(
            &bound(Declared::Required, None),
            &registrations,
            &by_kind,
            &[],
            &Default::default(),
            &[],
            &edges,
        );
        assert_eq!(diags.len(), 2);
        assert!(diags.iter().any(|d| d.artifact == "target"));
        assert!(diags.iter().any(|d| d.artifact == "importer"));
    }

    #[test]
    fn the_import_closure_is_hop_capped() {
        // A chain `root → r1 → … → r5`: `root` (a memory member) is unconditionally live,
        // and every `rN` rule has a zero-match `paths` glob (dead own-edge). Liveness
        // propagates one hop per round, capped at the format's four-hop import recursion:
        // `r1..r4` are rescued, but `r5` — five hops from the live seed — stays dead and is
        // the sole finding.
        let memories = [member("root", None)];
        let rules: Vec<Features> = (1..=5)
            .map(|n| {
                member(
                    &format!("r{n}"),
                    Some(("paths", JsonValue::String("nowhere/**/*.md".to_string()))),
                )
            })
            .collect();
        let by_kind: BTreeMap<&str, &[Features]> =
            BTreeMap::from([("memory", &memories[..]), ("rule", &rules[..])]);
        let registrations = BTreeMap::from([("rule", vec![paths_match("paths")])]);
        let mut edges = vec![import_edge(("memory", "root"), ("rule", "r1"))];
        for n in 1..=4 {
            edges.push(import_edge(
                ("rule", &format!("r{n}")),
                ("rule", &format!("r{}", n + 1)),
            ));
        }
        let files = vec!["src/graph.rs".to_string()];

        let diags = reachable(
            &bound(Declared::Required, None),
            &registrations,
            &by_kind,
            &files,
            &Default::default(),
            &[],
            &edges,
        );
        assert_eq!(diags.len(), 1, "only the past-cap member stays dead");
        assert_eq!(diags[0].artifact, "r5");
    }

    #[test]
    fn a_member_live_on_any_channel_of_its_set_is_reachable() {
        // The skill's declared registration is a two-channel set: a dead
        // description-trigger (blank field) and `user-invoked`, which carries no field
        // and so never dies. Live on one channel is live overall
        // — user invocation and description trigger are channels, not rivals — so
        // nothing fires even though the description-trigger channel alone would.
        let skills = [member(
            "deploy",
            Some(("description", JsonValue::String(" ".to_string()))),
        )];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
        let registrations = BTreeMap::from([(
            "skill",
            vec![
                Registration::UserInvoked,
                description_trigger("description"),
            ],
        )]);

        assert!(
            reachable(
                &bound(Declared::Required, None),
                &registrations,
                &by_kind,
                &[],
                &Default::default(),
                &[],
                &[],
            )
            .is_empty()
        );
    }

    #[test]
    fn the_clause_s_guidance_rides_every_finding_it_produces() {
        // Guidance is the channel the gate teaches through at the moment of failure, so it
        // arrives on the finding beside the severity — one channel, read off the one
        // clause, exactly as the `degree` and `reached-from` judges carry their own
        // clause's.
        let skills = [
            member(
                "alpha",
                Some(("description", JsonValue::String(" ".to_string()))),
            ),
            member(
                "beta",
                Some(("description", JsonValue::String(" ".to_string()))),
            ),
        ];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
        let registrations = BTreeMap::from([("skill", vec![description_trigger("description")])]);
        let counsel = "Give the skill a description, or retire it.";

        let diags = reachable(
            &bound(Declared::Advisory, Some(counsel)),
            &registrations,
            &by_kind,
            &[],
            &Default::default(),
            &[],
            &[],
        );
        assert_eq!(diags.len(), 2, "both dead members fire, got: {diags:#?}");
        for diag in &diags {
            assert_eq!(diag.severity, Severity::Warn);
            assert_eq!(
                diag.guidance.as_deref(),
                Some(counsel),
                "every unreachable finding carries the clause's guidance, got: {diag:#?}"
            );
        }

        // And a clause that declared none leaves the channel empty rather than inventing
        // counsel the author never wrote.
        let silent = reachable(
            &bound(Declared::Advisory, None),
            &registrations,
            &by_kind,
            &[],
            &Default::default(),
            &[],
            &[],
        );
        assert_eq!(
            silent.len(),
            2,
            "both dead members fire without counsel too, got: {silent:#?}"
        );
        assert!(silent.iter().all(|diag| diag.guidance.is_none()));
    }

    #[test]
    fn no_root_reachable_clause_judges_nothing() {
        // Opt-in is the judge's own test, over the selections it is handed: the same dead
        // description-trigger under a root selection binding some *other* predicate — and
        // under no selection at all — produces nothing.
        let skills = [member(
            "standards",
            Some(("description", JsonValue::String(" ".to_string()))),
        )];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
        let registrations = BTreeMap::from([("skill", vec![description_trigger("description")])]);

        let other = vec![crate::common::one_clause_selection(
            Selector::Root,
            Declared::Advisory,
            Predicate::Count {
                min: 0,
                max: usize::MAX,
            },
            None,
            Vec::new(),
        )];
        assert!(
            reachable(
                &other,
                &registrations,
                &by_kind,
                &[],
                &Default::default(),
                &[],
                &[]
            )
            .is_empty()
        );
        assert!(
            reachable(
                &[],
                &registrations,
                &by_kind,
                &[],
                &Default::default(),
                &[],
                &[]
            )
            .is_empty()
        );
    }
}

/// The addressing rule a declared target *set* carries: which member of the set an
/// authored address names is read off the written text alone, never inferred from the
/// member population. The corpus is the same rule-routing-to-skill harness throughout —
/// only the edge's declared `to` moves — so each case isolates the addressing.
mod target_set {
    use super::*;

    /// The rule/skill corpus every case here routes over: a `style` rule whose
    /// `routes_to` carries `target`, and a `standards` skill.
    fn routing_harness(label: &str, target: &str) -> std::path::PathBuf {
        let root = common::tmpdir(label);
        common::write_rule_skill_harness(
            &root,
            "style",
            &common::scoped_routing_rule(None, Some(target)),
            "standards",
            &common::clean_skill("standards"),
        );
        root
    }

    #[test]
    fn a_multi_kind_set_resolves_a_kind_qualified_address_to_that_kind() {
        let root = routing_harness("set-qualified", "skill:standards");
        common::write_lock(
            &root,
            Declarations {
                assembly: vec![common::edge_to_set("rule", "routes_to", &["skill", "rule"])],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            run.ok,
            "a `kind:name` address naming a declared kind resolves within it ⇒ zero, got:\n{}",
            run.output
        );
    }

    #[test]
    fn a_multi_kind_set_dangles_a_bare_name_that_would_be_unique_across_the_set() {
        // `standards` names exactly one member across `skill` and `rule` — inferring it
        // would resolve. It must not: resolution reads the written text, so the answer
        // can never flip as members come and go.
        let root = routing_harness("set-bare", "standards");
        common::write_lock(
            &root,
            Declarations {
                assembly: vec![common::edge_to_set("rule", "routes_to", &["skill", "rule"])],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "a bare name against a multi-kind set resolves to nothing ⇒ non-zero, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("standards") && run.output.contains("routes_to"),
            "the finding names the authored spelling and the reference field, got:\n{}",
            run.output
        );
    }

    #[test]
    fn a_multi_kind_set_dangles_an_address_naming_an_undeclared_kind() {
        let root = routing_harness("set-foreign", "agent:standards");
        common::write_lock(
            &root,
            Declarations {
                assembly: vec![common::edge_to_set("rule", "routes_to", &["skill", "rule"])],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "an address naming a kind outside the declared set resolves to nothing ⇒ non-zero, got:\n{}",
            run.output
        );
    }

    #[test]
    fn a_one_element_set_resolves_a_bare_name_within_its_one_kind() {
        let root = routing_harness("singleton-bare", "standards");
        common::write_lock(
            &root,
            Declarations {
                assembly: vec![common::edge_to_set("rule", "routes_to", &["skill"])],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            run.ok,
            "a one-element set resolves a bare name within its one kind ⇒ zero, got:\n{}",
            run.output
        );
    }

    #[test]
    fn an_admissibility_finding_names_the_unmodeled_element_not_the_set() {
        let root = routing_harness("set-unmodeled", "skill:standards");
        common::write_lock(
            &root,
            Declarations {
                assembly: vec![common::edge_to_set(
                    "rule",
                    "routes_to",
                    &["skill", "sorcery"],
                )],
                ..Declarations::default()
            },
            Vec::new(),
        );

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "a set declaring a kind `temper` does not model is inadmissible ⇒ non-zero"
        );
        assert!(
            run.output.contains("sorcery"),
            "the finding names the unmodeled element, got:\n{}",
            run.output
        );
        assert!(
            !run.output.contains("`skill`, `sorcery`") && !run.output.contains("skill or sorcery"),
            "the finding names the element, never the whole set — the modeled sibling is not at fault, got:\n{}",
            run.output
        );
    }

    mod embedded_mention {
        use super::*;

        /// The `note` layout host: a custom kind under `specs/`, hosting the embedded
        /// `requirement` members its `templates` column admits.
        fn note_kind() -> KindFactRow {
            KindFactRow {
                templates: vec![TemplateRow {
                    kind: "requirement".to_string(),
                    path: None,
                }],
                ..common::kind_facts("note", "specs", "note.md")
            }
        }

        /// One embedded `requirement` nested under the `note` host.
        fn requirement_row(key: &str, leaf: &str) -> NestedMemberRow {
            NestedMemberRow {
                host: "note:note".to_string(),
                kind: "requirement".to_string(),
                key: key.to_string(),
                leaves: BTreeMap::from([("chosen".to_string(), leaf.into())]),
                collections: Vec::new(),
                placed_edges: None,
                rendered_lines: None,
                rendered_chars: None,
            }
        }

        /// The canonical spelling of the same leaf: the head is the host's own
        /// `<kind>:<name>` address, which is what the nested-member address this leaf is a
        /// tail of carries. Pinned beside the bare short form below so the one parser is
        /// held to both — retiring either would re-spell locks the corpus already commits.
        #[test]
        fn a_mention_targeting_a_host_qualified_embedded_leaf_resolves_clean() {
            let root = common::tmpdir("mention-embedded-leaf-qualified");
            fs::create_dir_all(root.join("specs")).unwrap();
            fs::write(root.join("specs/note.md"), "# Note\n\nBody.\n").unwrap();
            common::write_rule_skill_harness(
                &root,
                "style",
                &common::scoped_routing_rule(None, Some("standards")),
                "standards",
                &common::clean_skill("standards"),
            );

            common::write_lock(
                &root,
                Declarations {
                    mentions: vec![common::mention(
                        "rule:style",
                        "note:note/requirement/my-req/chosen",
                    )],
                    kinds: vec![note_kind()],
                    nested_members: vec![requirement_row("my-req", "some value")],
                    ..Declarations::default()
                },
                Vec::new(),
            );

            let run = common::check_in(&root, &[], None);
            assert!(
                run.ok,
                "a mention targeting a host-qualified embedded leaf resolves ⇒ zero, got:\n{}",
                run.output
            );
        }

        #[test]
        fn a_host_qualified_mention_with_a_bogus_key_still_fires_a_route_finding() {
            // Non-vacuity for the case above: the canonical spelling is not a spelling the
            // resolver waves through — a key no nested member carries dangles under it
            // exactly as it does under the bare form.
            let root = common::tmpdir("mention-embedded-leaf-qualified-bogus");
            fs::create_dir_all(root.join("specs")).unwrap();
            fs::write(root.join("specs/note.md"), "# Note\n\nBody.\n").unwrap();
            common::write_rule_skill_harness(
                &root,
                "style",
                &common::scoped_routing_rule(None, Some("standards")),
                "standards",
                &common::clean_skill("standards"),
            );

            common::write_lock(
                &root,
                Declarations {
                    mentions: vec![common::mention(
                        "rule:style",
                        "note:note/requirement/ghost-req/chosen",
                    )],
                    kinds: vec![note_kind()],
                    nested_members: vec![requirement_row("my-req", "some value")],
                    ..Declarations::default()
                },
                Vec::new(),
            );

            let run = common::check_in(&root, &[], None);
            assert!(
                !run.ok,
                "a host-qualified leaf address under a bogus key dangles ⇒ non-zero, got:\n{}",
                run.output
            );
            assert!(
                run.output.contains("root.resolves"),
                "the finding is a route one, got:\n{}",
                run.output
            );
        }

        #[test]
        fn a_mention_targeting_a_real_embedded_leaf_resolves_clean() {
            let root = common::tmpdir("mention-embedded-leaf-resolves");
            fs::create_dir_all(root.join("specs")).unwrap();
            fs::write(root.join("specs/note.md"), "# Note\n\nBody.\n").unwrap();
            common::write_rule_skill_harness(
                &root,
                "style",
                &common::scoped_routing_rule(None, Some("standards")),
                "standards",
                &common::clean_skill("standards"),
            );

            common::write_lock(
                &root,
                Declarations {
                    mentions: vec![common::mention(
                        "rule:style",
                        "note/requirement/my-req/chosen",
                    )],
                    kinds: vec![note_kind()],
                    nested_members: vec![requirement_row("my-req", "some value")],
                    ..Declarations::default()
                },
                Vec::new(),
            );

            let run = common::check_in(&root, &[], None);
            assert!(
                run.ok,
                "a mention targeting a real embedded leaf resolves ⇒ zero, got:\n{}",
                run.output
            );
        }

        #[test]
        fn a_mention_targeting_a_bogus_embedded_leaf_key_fires_a_route_finding() {
            let root = common::tmpdir("mention-embedded-leaf-bogus-key");
            fs::create_dir_all(root.join("specs")).unwrap();
            fs::write(root.join("specs/note.md"), "# Note\n\nBody.\n").unwrap();
            common::write_rule_skill_harness(
                &root,
                "style",
                &common::scoped_routing_rule(None, Some("standards")),
                "standards",
                &common::clean_skill("standards"),
            );

            common::write_lock(
                &root,
                Declarations {
                    mentions: vec![common::mention(
                        "rule:style",
                        "note/requirement/my-req/rejected",
                    )],
                    kinds: vec![note_kind()],
                    nested_members: vec![requirement_row("my-req", "some value")],
                    ..Declarations::default()
                },
                Vec::new(),
            );

            let run = common::check_in(&root, &[], None);
            assert!(
                !run.ok,
                "a mention targeting a bogus embedded leaf key dangles ⇒ non-zero"
            );
            assert!(
                run.output.contains("root.resolves"),
                "the finding is a route one, got:\n{}",
                run.output
            );
        }

        #[test]
        fn a_mention_targeting_a_nested_member_resolves_clean() {
            // The grain beside the two above: the nested member *itself*, addressed by its
            // own three-segment `<host-address>/<kind>/<key>` identity. That address names
            // a member the corpus carries, so the mention resolves — reading it as a
            // four-segment leaf address instead would dangle a member that exists.
            let root = common::tmpdir("mention-nested-member-resolves");
            fs::create_dir_all(root.join("specs")).unwrap();
            fs::write(root.join("specs/note.md"), "# Note\n\nBody.\n").unwrap();
            common::write_rule_skill_harness(
                &root,
                "style",
                &common::scoped_routing_rule(None, Some("standards")),
                "standards",
                &common::clean_skill("standards"),
            );

            common::write_lock(
                &root,
                Declarations {
                    mentions: vec![common::mention(
                        "rule:style",
                        "note:note/requirement/my-req",
                    )],
                    kinds: vec![note_kind()],
                    nested_members: vec![requirement_row("my-req", "some value")],
                    ..Declarations::default()
                },
                Vec::new(),
            );

            let run = common::check_in(&root, &[], None);
            assert!(
                run.ok,
                "a mention targeting a real nested member resolves ⇒ zero, got:\n{}",
                run.output
            );
        }

        #[test]
        fn a_mention_targeting_a_nested_member_no_host_carries_fires_a_route_finding() {
            // Non-vacuity for the case above: the member grain still dangles on a key no
            // host carries, so the clean verdict there is resolution, not a swallowed one.
            let root = common::tmpdir("mention-nested-member-ghost");
            fs::create_dir_all(root.join("specs")).unwrap();
            fs::write(root.join("specs/note.md"), "# Note\n\nBody.\n").unwrap();
            common::write_rule_skill_harness(
                &root,
                "style",
                &common::scoped_routing_rule(None, Some("standards")),
                "standards",
                &common::clean_skill("standards"),
            );

            common::write_lock(
                &root,
                Declarations {
                    mentions: vec![common::mention("rule:style", "note:note/requirement/ghost")],
                    kinds: vec![note_kind()],
                    nested_members: vec![requirement_row("my-req", "some value")],
                    ..Declarations::default()
                },
                Vec::new(),
            );

            let run = common::check_in(&root, &[], None);
            assert!(
                !run.ok,
                "a mention targeting a key no host carries dangles ⇒ non-zero"
            );
            assert!(
                run.output.contains("root.resolves"),
                "the finding is a route one, got:\n{}",
                run.output
            );
            assert!(
                run.output.contains("note:note/requirement/ghost"),
                "the finding names the whole authored address, got:\n{}",
                run.output
            );
        }
    }
}

/// **Containment is an incidence**: a host carries one derived edge to
/// each embedded member its body composes, under `contains:<kind>` for the admitted
/// kind. The adopter's floor — "every rule body carries at least one directive or
/// consult" — is one `degree` bound over the union of two `contains:` fields, and the
/// same bound *unfiltered* counts no containment arc at all, so no standing clause's
/// verdict moves.
mod containment_incidence {
    use super::*;
    use std::collections::BTreeMap;

    use temper::extract::Features;
    use temper::graph;

    /// The `rule` kind admitting two embedded child kinds — `directive` and `consult`,
    /// the body vocabulary the adopter's floor ranges over. Every other fact is the
    /// built-in's, so the row relocates rather than collides.
    fn rule_admitting_directive_and_consult() -> KindFactRow {
        KindFactRow {
            templates: vec![
                TemplateRow {
                    kind: "directive".to_string(),
                    path: None,
                },
                TemplateRow {
                    kind: "consult".to_string(),
                    path: None,
                },
            ],
            ..common::rule_kind_facts(None, &[])
        }
    }

    /// One embedded member of `kind`, keyed `key`, nested under the rule `host`.
    fn composed(host: &str, kind: &str, key: &str) -> NestedMemberRow {
        NestedMemberRow {
            host: format!("rule:{host}"),
            kind: kind.to_string(),
            key: key.to_string(),
            leaves: BTreeMap::new(),
            collections: Vec::new(),
            placed_edges: None,
            rendered_lines: None,
            rendered_chars: None,
        }
    }

    /// The three rules every end-to-end case here writes: `style` composes a directive,
    /// `voice` composes a consult, `terse` composes neither.
    fn write_three_rules(root: &Path) {
        for name in ["style", "voice", "terse"] {
            common::write_rule(root, name);
        }
    }

    /// Opt every rule into `gate`, so the bound ranges over all three. Authored *after*
    /// the lock: `author_rule_satisfies` edits the lock `write_lock` just wrote.
    fn opt_three_rules_in(root: &Path) {
        for name in ["style", "voice", "terse"] {
            common::author_rule_satisfies(root, name, &["gate"]);
        }
    }

    /// The two nested rows `style` and `voice` carry.
    fn composed_rows() -> Vec<NestedMemberRow> {
        vec![
            composed("style", "directive", "no-force-push"),
            composed("voice", "consult", "rust"),
        ]
    }

    #[test]
    fn containment_arcs_are_one_per_composed_embedded_member_and_none_for_a_file_child() {
        // The family read straight off the composed corpus: the host `rule:style`
        // composes two embedded members, so it carries exactly two arcs — one per
        // member, each under its own kind's `contains:` field, each landing on the
        // member's whole address. A *file* child owns its own unit rather than a fence
        // in the host's body, so its identity is no nested address and it yields none.
        let rules = [common::features("style")];
        let directives = [common::features("rule:style/directive/no-force-push")];
        let consults = [common::features("rule:style/consult/rust")];
        // A `supporting-doc` — the built-in `path`-carrying template's child. Its
        // identity is its own file's, never `<host>/<kind>/<key>`.
        let docs = [common::features("reference")];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([
            ("rule", &rules[..]),
            ("directive", &directives[..]),
            ("consult", &consults[..]),
            ("supporting-doc", &docs[..]),
        ]);

        let mut arcs: Vec<(String, String, String, String)> = graph::containment_edges(&by_kind)
            .into_iter()
            .map(|edge| (edge.from.0, edge.from.1, edge.field, edge.to.1))
            .collect();
        arcs.sort();

        assert_eq!(
            arcs,
            vec![
                (
                    "rule".to_string(),
                    "style".to_string(),
                    "contains:consult".to_string(),
                    "rule:style/consult/rust".to_string(),
                ),
                (
                    "rule".to_string(),
                    "style".to_string(),
                    "contains:directive".to_string(),
                    "rule:style/directive/no-force-push".to_string(),
                ),
            ],
            "one arc per composed embedded member, none for the file child"
        );
    }

    #[test]
    fn a_floor_filtered_to_two_contains_fields_ranges_over_their_union() {
        let root = common::tmpdir("containment-union-floor");
        // The adopter's floor: every rule body carries at least one directive **or**
        // consult — one `degree` bound over `contains:directive` ∪ `contains:consult`.
        // `style` composes a directive and `voice` a consult, so both clear it; `terse`
        // composes neither and is the sole finding.
        write_three_rules(&root);
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![rule_admitting_directive_and_consult()],
                nested_members: composed_rows(),
                requirements: vec![degree_requirement(
                    Some("rule"),
                    DegreeBoundRow {
                        incoming: None,
                        outgoing: Some(edge_bound(Some(1), None)),
                    },
                    Some(&["contains:directive", "contains:consult"]),
                )],
                ..Declarations::default()
            },
            Vec::new(),
        );

        opt_three_rules_in(&root);

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "a rule composing neither admitted kind falls outside the floor ⇒ non-zero, got:\n{}",
            run.output
        );
        let degree_findings = run.output.matches("requirement.gate.degree").count();
        assert_eq!(
            degree_findings, 1,
            "exactly the one rule composing neither fires, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("but `terse` has 0"),
            "the finding names the rule whose body composes neither, got:\n{}",
            run.output
        );
        assert!(
            !run.output.contains("but `style` has") && !run.output.contains("but `voice` has"),
            "a body composing either admitted kind clears the union floor, got:\n{}",
            run.output
        );
    }

    #[test]
    fn the_same_floor_unfiltered_counts_no_containment_arc() {
        let root = common::tmpdir("containment-unfiltered-floor");
        // The identical bound with no field set. An unfiltered bound ranges over every
        // edge at the member *but* containment, so the two composing rules are read as
        // pointing at nothing and fire — while `terse`, composing nothing and declaring
        // one ordinary `routes_to`, keeps today's verdict and stays silent.
        write_three_rules(&root);
        fs::write(
            root.join(".claude/rules/terse.md"),
            common::scoped_routing_rule(None, Some("standards")),
        )
        .unwrap();
        common::write_skill(&root, "standards", &common::clean_skill("standards"));
        common::write_lock(
            &root,
            Declarations {
                kinds: vec![rule_admitting_directive_and_consult()],
                assembly: routes_to_edge(),
                nested_members: composed_rows(),
                requirements: vec![degree_requirement(
                    Some("rule"),
                    DegreeBoundRow {
                        incoming: None,
                        outgoing: Some(edge_bound(Some(1), None)),
                    },
                    None,
                )],
                ..Declarations::default()
            },
            Vec::new(),
        );

        opt_three_rules_in(&root);

        let run = common::check_in(&root, &[], None);
        assert!(
            !run.ok,
            "an unfiltered bound counts no containment arc, so the composing rules fail \
             it ⇒ non-zero, got:\n{}",
            run.output
        );
        let degree_findings = run.output.matches("requirement.gate.degree").count();
        assert_eq!(
            degree_findings, 2,
            "the two composing rules fire and the routing one does not, got:\n{}",
            run.output
        );
        assert!(
            run.output.contains("but `style` has 0") && run.output.contains("but `voice` has 0"),
            "containment is invisible to an unfiltered bound, got:\n{}",
            run.output
        );
        assert!(
            !run.output.contains("but `terse` has"),
            "a rule declaring one `routes_to` keeps today's verdict, got:\n{}",
            run.output
        );
    }
}

/// The **node species** an address binds, at the depth the model nests to: the segment
/// count decides the grain, so a mention naming a nested member two layers down binds
/// that member's node and resolves against the corpus, while the same spelling one
/// segment shorter is a leaf address resolved against the serialized leaves.
mod node_grain {
    use super::*;
    use std::collections::BTreeMap;

    use temper::extract::Features;
    use temper::graph::MentionDeclaration;

    /// The route-resolution findings one mention at `target` draws over a corpus holding
    /// exactly `members` under `kind` — the verdict with the grain it searched at in its
    /// own words.
    fn route(kind: &str, members: &[Features], target: &str) -> Vec<String> {
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([(kind, members)]);
        let edges = temper::graph::resolved_mention_edges(&[MentionDeclaration {
            member: "rule:style".to_string(),
            target: target.to_string(),
        }]);
        temper::graph::route_mentions(&edges, &by_kind, &BTreeMap::new())
            .iter()
            .map(|diagnostic| diagnostic.message.clone())
            .collect()
    }

    #[test]
    fn a_five_segment_address_binds_a_member_node_and_a_four_segment_one_a_leaf() {
        let deep = "service:alpha/domain/common/decision/authority";
        let members = [common::features(deep)];

        assert!(
            route("decision", &members, deep).is_empty(),
            "a five-segment address is the member's own identity and resolves to it"
        );

        // Non-vacuity, with the grain in its own words: a five-segment address no member
        // bears dangles as a *member*, not as a leaf the corpus was never searched for.
        let ghost = route(
            "decision",
            &members,
            "service:alpha/domain/common/decision/ghost",
        );
        assert_eq!(ghost.len(), 1);
        assert!(
            ghost[0].contains("resolves to no member"),
            "an odd count dangles at member grain, got: {}",
            ghost[0]
        );

        // One segment shorter is the other parity: leaf grain, searched against the
        // serialized leaves.
        let leaf = route("decision", &members, "service:alpha/domain/common/purpose");
        assert_eq!(leaf.len(), 1);
        assert!(
            leaf[0].contains("resolves to no leaf"),
            "an even count dangles at leaf grain, got: {}",
            leaf[0]
        );
    }
}

/// The dangling-route harness the clause cases share: a rule whose `routes_to` names
/// `absent` beside the one skill `standards`, under a lock declaring the edge and no root
/// row, so the shipped root default binds.
fn dangling_route_harness(label: &str) -> std::path::PathBuf {
    let root = common::tmpdir(label);
    common::write_rule_skill_harness(
        &root,
        "style",
        &common::scoped_routing_rule(None, Some("absent")),
        "standards",
        &common::clean_skill("standards"),
    );
    common::write_lock(
        &root,
        Declarations {
            assembly: routes_to_edge(),
            ..Declarations::default()
        },
        Vec::new(),
    );
    root
}

/// The shipped `resolves` clause's guidance opens with this sentence; a finding carrying
/// it carries the clause's teaching, not a fixed check's bare message.
const RESOLVES_GUIDANCE: &str = "A reference this member declares";

#[test]
fn a_dangling_edge_finding_carries_a_clause_label() {
    let root = dangling_route_harness("dangling-label");

    let run = common::check_in(&root, &[], Some("github"));
    let findings = run.findings();
    let route = common::findings_for(&findings, "root.resolves");
    assert_eq!(
        route.len(),
        1,
        "the dangling route reports under the root `resolves` clause's label, got: \
         {findings:#?}"
    );
    assert!(
        route[0].contains("absent") && route[0].contains("routes_to"),
        "the labelled finding still names the target and the field, got: {}",
        route[0]
    );

    let human = common::check_in(&root, &[], None);
    assert!(
        human.output.contains(RESOLVES_GUIDANCE),
        "and it carries the clause's guidance, got:\n{}",
        human.output
    );
}

#[test]
fn a_dangling_edge_fires_at_error_severity_by_default() {
    let root = dangling_route_harness("dangling-default-severity");

    let run = common::check_in(&root, &[], Some("github"));
    let findings = run.findings();
    // Located by its message rather than its label, so the property holds whatever
    // address the finding reports under.
    let route: Vec<_> = findings
        .iter()
        .filter(|line| line.contains("routes to `absent`"))
        .collect();
    assert!(
        !route.is_empty() && route.iter().all(|line| line.starts_with("::error")),
        "a dangling route is an error by default, got: {findings:#?}"
    );
    assert!(!run.ok, "and it fails the run, got:\n{}", run.output);
}

#[test]
fn a_dial_over_the_dangling_edge_clause_lowers_its_severity_and_it_still_reports() {
    let root = dangling_route_harness("dangling-dialed");
    common::write_sibling(
        &root,
        ".temper/dial.toml",
        "name = \"workstation\"\n\n[[clause]]\nid = \"root.resolves\"\nseverity = \"advisory\"\n",
    );

    let run = common::check_in(&root, &[], Some("github"));
    let findings = run.findings();
    let route = common::findings_for(&findings, "root.resolves");
    assert_eq!(
        route.len(),
        1,
        "a dial never deletes: the dangling route still reports, got: {findings:#?}"
    );
    assert!(
        route[0].starts_with("::warning"),
        "at the dialed `advisory` severity, got: {}",
        route[0]
    );
    assert!(
        run.ok,
        "so the dangling route alone no longer fails the run, got:\n{}",
        run.output
    );
}

#[test]
fn an_unbacked_import_finding_carries_a_clause_label() {
    let root = common::tmpdir("unbacked-label");
    common::write_skill(&root, "standards", &common::clean_skill("standards"));
    common::write_sibling(
        &root,
        "CLAUDE.md",
        "# Memory\n\nSee @docs/missing.md for more.\n",
    );

    let run = common::check_harness_in(&root, Some("github"));
    let findings = run.findings();
    let unbacked = common::findings_for(&findings, "root.import-backed");
    assert_eq!(
        unbacked.len(),
        1,
        "the unbacked import reports under the root `import-backed` clause's label, got: \
         {findings:#?}"
    );
    assert!(
        unbacked[0].starts_with("::warning") && unbacked[0].contains("docs/missing.md"),
        "at the clause's advisory default, naming the target, got: {}",
        unbacked[0]
    );

    let human = common::check_harness_in(&root, None);
    assert!(
        human
            .output
            .contains("This member's `@path` import names no member"),
        "and it carries the clause's guidance, got:\n{}",
        human.output
    );
}
