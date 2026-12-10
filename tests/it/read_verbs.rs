//! Proofs over the unified read verb, `explain`: target-species resolution (member / requirement / leaf
//! address), the member-vs-requirement collision error, the qualified-prefix escape
//! hatch, and coverage disclosure — plus the surviving library-level default-contract-binding
//! proofs over `why`, one of the traversals `explain` composes.
//!
//! The traversal engine ([`temper::read`]) is a library `explain` reuses, so this file
//! exercises the read library directly where it can, and spawns the binary where what a
//! proof holds is the verb's own output or what it does to disk.

use std::collections::BTreeMap;

use temper::compose::Requirement;
use temper::contract::LoadMoment;
use temper::coverage;
use temper::drift::{self, CollectionAddressRow, LayoutRegionRow, LayoutRow, TemplateRow};
use temper::extract::{EmbeddedMember, Features};
use temper::read::{self, CustomMember};
use temper::tap::{self, TAP_RECORD_VERSION, TapEvent, TapRecord};
use temper::telemetry::LoadCondition;

use crate::common;

/// A member's [`Features`] as the read family reads them: its id, the requirements it
/// opts into, and a `description` field (so `impact`'s reachability strand has a
/// non-panicking registration input). The inert tail comes from [`common::features`], the
/// one home the integration fixtures share; only the columns this file varies are spelled.
fn feature(id: &str, satisfies: &[&str]) -> Features {
    let mut fields = BTreeMap::new();
    fields.insert(
        "description".to_string(),
        serde_json::Value::String("d".to_string()),
    );
    Features {
        fields,
        body_lines: 1,
        source_dir: Some(id.to_string()),
        satisfies: satisfies.iter().map(|s| (*s).to_string()).collect(),
        ..common::features(id)
    }
}

/// A `required`/advisory requirement with everything else defaulted.
fn req(name: &str, required: bool) -> Requirement {
    Requirement {
        name: name.to_string(),
        prose: None,
        kind: None,
        required,
        clauses: Vec::new(),
        verifier: None,
    }
}

#[test]
fn a_member_target_walks_why_impact_and_context() {
    // `solo` names no requirement, so it resolves unambiguously as a member and its
    // explanation carries all three member-grain traversals: why's forward walk,
    // impact's blast radius, and context's neighborhood. `why`/`requirements` read a
    // member's rationale off `custom`, so it is threaded there too (existence alone
    // would resolve off `by_kind`).
    let custom = [CustomMember {
        kind: "spec".to_string(),
        id: "solo".to_string(),
        satisfies: Vec::new(),
    }];
    let members = [feature("solo", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let out = common::Explain {
        custom: &custom,
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("solo");
    assert!(
        out.contains("everything that holds it in place"),
        "the member species includes why's forward walk: {out}"
    );
    assert!(
        out.contains("the blast radius if it is removed or renamed"),
        "the member species includes impact's blast radius: {out}"
    );
    assert!(
        out.contains("its declared neighborhood"),
        "the member species includes context's neighborhood: {out}"
    );
}

#[test]
fn a_requirement_target_walks_the_reverse_roster() {
    // `only-req` names no member, so it resolves unambiguously as a requirement and
    // narrates through `requirements`'s reverse walk (satisfier set, coverage, blast
    // radius) alone. `filler` satisfies it via `custom`, so its rationale narrates
    // (`by_kind`'s decidable `Features::satisfies` carries none).
    let custom = [CustomMember {
        kind: "spec".to_string(),
        id: "filler".to_string(),
        satisfies: vec![temper::document::Satisfies::new("only-req")],
    }];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let roster = BTreeMap::from([("only-req".to_string(), req("only-req", true))]);

    let out = common::Explain {
        custom: &custom,
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("only-req");
    assert!(out.contains("Requirement `only-req`:"), "{out}");
    assert!(out.contains("Satisfied by:"), "{out}");
    assert!(out.contains("`filler`"), "{out}");
    // Member-grain traversals never fire for a requirement target.
    assert!(!out.contains("everything that holds it in place"), "{out}");
}

#[test]
fn a_requirement_targets_authored_prose_narrates_verbatim() {
    // The requirement's `prose` — carried, never interpreted (contract.md,
    // "requirement — a shipped kind, not a primitive") — must reach `explain`'s
    // narration exactly as authored.
    let custom = [CustomMember {
        kind: "spec".to_string(),
        id: "filler".to_string(),
        satisfies: vec![temper::document::Satisfies::new("only-req")],
    }];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let roster = BTreeMap::from([(
        "only-req".to_string(),
        Requirement {
            prose: Some("the corpus carries a north-star intent spec".to_string()),
            ..req("only-req", true)
        },
    )]);

    let out = common::Explain {
        custom: &custom,
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("only-req");
    assert!(
        out.contains("the corpus carries a north-star intent spec"),
        "explain must narrate the requirement's authored prose verbatim: {out}"
    );
}

#[test]
fn a_requirements_kind_facet_never_narrows_its_satisfier_set() {
    // The requirement's `kind` facet is not a second selector: selectors are atomic and
    // do not compose, so narrowing is an each-grain clause over the opt-in selection and
    // never a filter on it (contract.md, "selection"). Here the sole opt-in member is of
    // the *other* kind — a `skill` opting into a `kind: rule` requirement — which is the
    // case the two sides must agree on: the gate counts it (`coverage::check` is
    // kind-blind by construction) so the read must narrate it, and the wrong kind is then
    // the narrowing clause's finding to raise, never a member silently absent from the set.
    let members = [feature("quickstart", &["rules-documented"])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &members[..])]);
    let roster = BTreeMap::from([(
        "rules-documented".to_string(),
        Requirement {
            kind: Some("rule".to_string()),
            ..req("rules-documented", true)
        },
    )]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("requirement:rules-documented");
    assert!(
        out.contains("required, filled by 1 member(s)"),
        "the wrong-kind opt-in fills the requirement, exactly as the gate counts it: {out}"
    );
    assert!(
        out.contains("Satisfied by:") && out.contains("`quickstart` (skill)"),
        "and the satisfier is named, with its own kind, rather than dropped: {out}"
    );

    // The same corpus through the gate: no `requirement.count`, so read and verdict
    // state one fact between them.
    let unfilled: Vec<String> =
        coverage::check(&roster, &members, &common::shipped_requirement_clauses())
            .into_iter()
            .filter(|diagnostic| diagnostic.rule == "requirement.count")
            .map(|diagnostic| diagnostic.artifact)
            .collect();
    assert!(
        unfilled.is_empty(),
        "the gate reports nothing unfilled over the same stream the read narrated as \
         filled: {unfilled:?}"
    );
}

#[test]
fn a_member_known_only_to_by_kind_resolves_without_a_spurious_not_found() {
    // `live` is discovered live off disk (`by_kind`) but never threaded into the
    // rationale-carrying custom listing — a drift `main.rs`'s two-source wiring can
    // produce (`by_kind`'s features resolve live off the harness root, while the
    // custom listing is populated only for non-built-in kinds). `why` must
    // resolve existence off `by_kind`, the same corpus the dispatcher's own species
    // resolution already used to dispatch here — never report it not-found and have
    // `impact`/`context` (called right after, over the same target) narrate it anyway.
    let members = [feature("live", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("live");
    assert!(
        !out.contains("No member named `live`"),
        "a member `by_kind` already resolved is never reported not-found: {out}"
    );
    assert!(
        out.contains("everything that holds it in place"),
        "it still narrates why's forward walk: {out}"
    );
    assert!(
        !out.contains("`import`"),
        "no output suggests the retired `import` verb: {out}"
    );
}

#[test]
fn a_requirement_satisfied_only_in_by_kind_reports_filled_agreeing_with_the_gate() {
    // `locked` satisfies `req` only through `by_kind` — the corpus `roster::selections`
    // (the gate) counts satisfiers from — never threaded into `custom`. `explain` must
    // report the same fill status the gate reports: filled, never unfilled, even
    // though the custom listing carries no rationale-bearing record of it.
    let members = [feature("locked", &["req"])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster = BTreeMap::from([("req".to_string(), req("req", true))]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("req");
    assert!(out.contains("Requirement `req`:"), "{out}");
    assert!(
        out.contains("required, filled by 1 member(s)"),
        "the gate counts `locked` as a satisfier, so `explain` must too: {out}"
    );
    assert!(
        !out.contains("required, and unfilled"),
        "a locked satisfier must never narrate the requirement as unfilled: {out}"
    );
    assert!(out.contains("`locked`"), "{out}");
}

#[test]
fn a_leaf_address_walks_impact_and_context_at_leaf_grain_and_discloses_coverage() {
    let mut leafy = feature("20-surface", &[]);
    leafy.nested_members = vec![EmbeddedMember {
        kind: "decision".to_string(),
        key: "surface-authority".to_string(),
        leaves: BTreeMap::from([("chosen".to_string(), "the surface is canonical".into())]),
        members: Vec::new(),
    }];
    let members = [leafy];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    // A leaf address never dispatches to `why`/`requirements`, so no custom member is
    // needed to back it. Both spellings of the leaf's head are driven: the canonical
    // `<kind>:<name>` host address the nested grain spells, and the bare member id the
    // committed locks and the SDK's own leaf writer use. One grammar, two accepted
    // spellings, one narration.
    for target in [
        "spec:20-surface/decision/surface-authority/chosen",
        "20-surface/decision/surface-authority/chosen",
    ] {
        let out = common::Explain {
            by_kind: &by_kind,
            roster: &roster,
            ..Default::default()
        }
        .run(target);
        assert!(
            out.contains("leaf grain:"),
            "impact's leaf-grain header for `{target}`: {out}"
        );
        assert!(
            out.contains("its declared neighborhood"),
            "context's leaf-grain header for `{target}`: {out}"
        );
        assert!(out.contains("Fallout: none"), "`{target}`: {out}");
        assert!(
            out.contains("Coverage:"),
            "a leaf-grain answer discloses coverage (`specs/intent.md`) for `{target}`: {out}"
        );
    }

    // Non-vacuity beside the two that resolve: a leaf address whose head names a member
    // under the wrong kind resolves to nothing, so the assertions above are not passing on
    // a head the resolver ignores.
    let foreign = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("rule:20-surface/decision/surface-authority/chosen");
    assert!(
        foreign.contains("No leaf"),
        "a host-qualified head naming the wrong kind resolves to no leaf: {foreign}"
    );
}

#[test]
fn an_address_qualified_target_is_read_at_leaf_grain_however_it_is_spelled() {
    // The `address:` qualifier *is* the grain declaration: resolution settles the species
    // off the prefix, so every strand beneath it answers in the leaf reader's voice —
    // including for a target the leaf grammar refuses. A slashless `address:` target is a
    // malformed leaf address, never a missing member.
    let mut leafy = feature("20-surface", &[]);
    leafy.nested_members = vec![EmbeddedMember {
        kind: "decision".to_string(),
        key: "surface-authority".to_string(),
        leaves: BTreeMap::from([("chosen".to_string(), "the surface is canonical".into())]),
        members: Vec::new(),
    }];
    let members = [leafy];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let malformed = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("address:chosen");
    assert!(
        malformed.contains("`chosen` is not a well-formed leaf address"),
        "a slashless `address:` target reads the leaf grammar's refusal: {malformed}"
    );
    assert!(
        malformed.contains("`<member>/<kind>/<key>/<child-path>`"),
        "the refusal names the form it wanted: {malformed}"
    );
    assert!(
        !malformed.contains("No member named `chosen` is in the surface"),
        "`address:` never falls back to the member voice: {malformed}"
    );

    // Non-vacuity at the other side of the same qualifier: a well-formed `address:`
    // target still resolves against the corpus above and narrates the leaf whole.
    let resolved = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("address:20-surface/decision/surface-authority/chosen");
    assert!(
        resolved.contains("Authored value: \"the surface is canonical\""),
        "a well-formed `address:` target narrates the leaf's value: {resolved}"
    );
    assert!(
        resolved.contains("Citations ("),
        "and its citers: {resolved}"
    );
    assert!(
        resolved.contains("Coverage:"),
        "and the leaf-grain coverage disclosure: {resolved}"
    );
}

#[test]
fn a_deep_member_address_is_explained_at_member_grain_never_as_a_leaf() {
    // The segment count decides the grain, so a nested member two layers down — five
    // segments — is a member address and `explain` consults the corpus for it. Read as a
    // leaf address it answered "no leaf" at a grain the address never named, with no
    // corpus consulted at all.
    let deep = "service:alpha/domain/common/decision/authority";
    let members = [feature(deep, &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("decision", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run(deep);
    for strand in [
        "everything that holds it in place",
        "the blast radius if it is removed or renamed",
        "its declared neighborhood",
    ] {
        assert!(
            out.contains(&format!("Member `{deep}` (decision) — {strand}")),
            "the `{strand}` strand narrates at member grain: {out}"
        );
    }
    assert!(
        !out.contains("No leaf") && !out.contains("is not a well-formed leaf address"),
        "no strand re-reads a member address at leaf grain: {out}"
    );

    // The refusal is the member grain's too: a five-segment address no member bears is
    // not found, never narrated as a missing leaf.
    let ghost = "service:alpha/domain/common/decision/ghost";
    let refusal = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run(ghost);
    assert!(
        refusal.contains(&format!(
            "No member, requirement, kind, pattern, or leaf address named `{ghost}`"
        )),
        "a member address no member bears refuses at member grain: {refusal}"
    );
    assert!(
        !refusal.contains("No leaf"),
        "the leaf reader has no voice at member grain: {refusal}"
    );

    // Non-vacuity at the other parity: one segment shorter is a leaf address, read
    // against the serialized leaves exactly as it always was.
    let leaf = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("service:alpha/domain/common/purpose");
    assert!(
        leaf.contains("No leaf `service:alpha/domain/common/purpose`"),
        "an even count is leaf grain: {leaf}"
    );
}

#[test]
fn a_member_vs_requirement_collision_errors_with_both_qualified_spellings() {
    // `shared` is both a member id and a requirement name — `explain` never guesses
    // which the author meant. Species resolution checks `by_kind` alone (never
    // `custom`), so no custom member is needed to trigger the collision.
    let members = [feature("shared", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &members[..])]);
    let roster = BTreeMap::from([("shared".to_string(), req("shared", false))]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("shared");
    assert!(
        out.contains("names more than one thing"),
        "the collision is reported, never silently resolved: {out}"
    );
    assert!(out.contains("`member:shared`"), "{out}");
    assert!(out.contains("`requirement:shared`"), "{out}");
}

#[test]
fn a_qualified_prefix_resolves_directly_even_when_ambiguous() {
    // The same collision as above, but spelled explicitly — the qualifier is always
    // accepted, bypassing the ambiguity check entirely. `shared` is backed as a custom
    // member too, so the `member:` spelling's `why` walk actually resolves.
    let custom = [CustomMember {
        kind: "spec".to_string(),
        id: "shared".to_string(),
        satisfies: Vec::new(),
    }];
    let members = [feature("shared", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster = BTreeMap::from([("shared".to_string(), req("shared", false))]);

    let as_member = common::Explain {
        custom: &custom,
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("member:shared");
    assert!(
        as_member.contains("everything that holds it in place"),
        "an explicit `member:` spelling resolves as a member, no collision error: {as_member}"
    );

    let as_requirement = common::Explain {
        custom: &custom,
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("requirement:shared");
    assert!(
        as_requirement.contains("Requirement `shared`:"),
        "an explicit `requirement:` spelling resolves as a requirement: {as_requirement}"
    );
}

#[test]
fn an_unrecognized_target_is_a_clean_read_naming_no_namespace() {
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("ghost");
    assert!(
        out.contains("No member, requirement, kind, pattern, or leaf address named `ghost`"),
        "{out}"
    );
}

/// Default-contract-binding narration over the read family's public `why` API: a default contract is named for its kind — never a
/// `<kind>.<source>` package, and never every non-rule kind defaulting to the skill
/// default contract. A memory member is threaded as a custom member the way a
/// built-in reaches the read family. Skills/rules keep their own default contracts —
/// these exercise the resolution branches directly.
mod default_contract_binding {
    use std::collections::BTreeMap;

    use temper::compose::Requirement;
    use temper::extract::Features;
    use temper::read::{self, CustomMember};

    /// Narrate one custom member (its `kind` and `id`) through `why` over an otherwise-empty
    /// corpus, returning the stdout narration. The roster/edge inputs are empty, so the
    /// governing-default-contract line is all this exercises.
    fn why_kind(kind: &str, id: &str) -> String {
        let custom = [CustomMember {
            kind: kind.to_string(),
            id: id.to_string(),
            satisfies: Vec::new(),
        }];
        let roster: BTreeMap<String, Requirement> = BTreeMap::new();
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
        read::why(&custom, &roster, &BTreeMap::new(), &by_kind, &[], &[], id)
    }

    #[test]
    fn a_memory_member_names_its_own_default_contract_never_the_skill_default_contract() {
        // `memory` binds the `memory` default contract — never mis-narrated as the
        // `skill` default contract, the default-to-skill bug this entry closes.
        let memory = why_kind("memory", "project-memory");
        assert!(
            memory.contains("binds the `memory` default contract"),
            "a memory member is bound to its own default contract: {memory}"
        );
        assert!(
            !memory.contains("binds the `skill` default contract"),
            "a memory member is never narrated as skill-bound: {memory}"
        );
    }

    #[test]
    fn a_builtin_name_resolves_to_its_bound_default_contract() {
        // `skill`/`rule` each name their own default contract — the kind's bare label.
        let skill = why_kind("skill", "reviewer");
        assert!(
            skill.contains("binds the `skill` default contract"),
            "{skill}"
        );
        let rule = why_kind("rule", "collaboration");
        assert!(rule.contains("binds the `rule` default contract"), "{rule}");
    }

    #[test]
    fn a_kind_with_no_default_contract_falls_back_to_its_own_name() {
        // A kind with no author binding and no embedded default contract is named by
        // its own kind name, not silently mis-bound to the skill default contract.
        let out = why_kind("adr", "0001-adopt-temper");
        assert!(out.contains("binds the `adr` default contract"), "{out}");
        assert!(!out.contains("binds the `skill` default contract"), "{out}");
    }
}

/// Append `records` to a fresh workspace through the real tap writer, then read them
/// back — driving the field strand off the true on-disk record shape and the reader's own
/// older-version counting, never a hand-built readout.
fn tap_readout(records: &[TapRecord]) -> tap::LogReadout {
    let workspace = common::tmpdir("field-strand");
    for record in records {
        tap::append(&workspace, record).unwrap();
    }
    tap::read_log(&temper::bytes::Bytes::new(), &workspace).unwrap()
}

#[test]
fn a_member_target_narrates_its_tap_event_counts_and_denominators() {
    // Two skill members share the `SkillInvoked` denominator; a `ToolUse` for a tool no
    // kind declares (`Bash`) joins to no member, so it never enters a denominator — the
    // join is through the lock, never a raw string tally.
    let skills = [feature("deploy", &[]), feature("audit", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let readout = tap_readout(&[
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "deploy"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "deploy"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "deploy"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "audit"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "audit"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "Bash"),
    ]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        ..Default::default()
    }
    .run("deploy");
    assert!(
        out.contains("its local telemetry"),
        "the member target carries a field strand: {out}"
    );
    assert!(
        out.contains("`SkillInvoked` — 3 of 5"),
        "the member's counts + denominators are joined through the lock: {out}"
    );
    assert!(
        !out.contains("ToolUse"),
        "an event naming no declared member is never counted against the members: {out}"
    );
    // The field strand is joined beside — never in place of — the other member strands.
    assert!(
        out.contains("everything that holds it in place"),
        "why's forward walk still narrates: {out}"
    );
}

#[test]
fn an_older_version_record_surfaces_as_a_count_never_a_silent_skip() {
    let skills = [feature("deploy", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    // One current record and one an older tap wrote, both naming `deploy`. The older one
    // still materializes, so it is counted in the totals AND surfaced as an older line.
    let readout = tap_readout(&[
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "deploy"),
        common::tap_record(TAP_RECORD_VERSION - 1, TapEvent::SkillInvoked, "deploy"),
    ]);
    assert_eq!(
        readout.older_version, 1,
        "the reader counts the older record: {readout:?}"
    );

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        ..Default::default()
    }
    .run("deploy");
    assert!(
        out.contains("Older records: 1 line an older tap wrote"),
        "the older record surfaces as a counted line: {out}"
    );
    assert!(
        out.contains("never") && out.contains("skipped"),
        "the older record is counted, never silently skipped: {out}"
    );
    assert!(
        out.contains("`SkillInvoked` — 2 of 2"),
        "the older record is counted in the totals, not dropped: {out}"
    );
}

#[test]
fn an_absent_log_narrates_no_field_strand_and_explain_still_reads() {
    let skills = [feature("deploy", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    // The bare `explain` helper threads an absent log (an empty readout).
    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("deploy");
    assert!(
        !out.contains("its local telemetry"),
        "an absent log narrates no field strand at all: {out}"
    );
    // The member still narrates whole — `explain` returns normally, so `main` exits zero.
    assert!(
        out.contains("everything that holds it in place"),
        "the other strands still narrate over an absent log: {out}"
    );
}

#[test]
fn declared_tap_wiring_against_an_empty_log_states_absence_for_each_population() {
    let skills = [feature("deploy", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster = BTreeMap::from([(
        "tap-required".to_string(),
        Requirement {
            verifier: Some(temper::compose::Verifier::Telemetry {
                events: vec!["SkillInvoked".to_string()],
            }),
            ..req("tap-required", true)
        },
    )]);

    // The bare `explain` helper threads an absent log (an empty readout).
    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("deploy");
    assert!(
        out.contains("its local telemetry"),
        "an absent log with declared telemetry narrates the field strand: {out}"
    );
    for population in ["primary checkout", "linked worktrees"] {
        assert!(
            out.contains(&format!(
                "  • {population} — no records — the lock declares tap registrations"
            )),
            "each population's absence is stated against the declared wiring: {out}"
        );
    }
    // The member still narrates whole — the field strand is only added.
    assert!(
        out.contains("everything that holds it in place"),
        "the other strands still narrate: {out}"
    );
}

/// `why`'s edge narration route-resolves mentions against the same corpus the gate's
/// `route_mentions` does: a mention to a discovered member narrates as a
/// resolved edge, a mention to an absent target as a dangling mention — never folded into
/// the resolved set as though it pointed at a real member.
mod mention_narration {
    use std::collections::BTreeMap;

    use temper::compose::Requirement;
    use temper::extract::Features;
    use temper::graph::{self, MentionDeclaration};
    use temper::read;

    use super::feature;

    /// The lifted mention edge the read family folds in — built through the real lift so
    /// the edge carries the `mention` field route resolution keys on.
    fn mention_edges(member: &str, target: &str) -> Vec<graph::ResolvedEdge> {
        graph::resolved_mention_edges(&[MentionDeclaration {
            member: member.to_string(),
            target: target.to_string(),
        }])
    }

    #[test]
    fn a_mention_to_a_discovered_member_narrates_as_a_resolved_edge() {
        // `style` mentions `skill:standards`, present in the corpus — the mention resolves
        // and narrates as an edge the citing member points at, exactly as the gate resolves
        // it.
        let rules = [feature("style", &[])];
        let skills = [feature("standards", &[])];
        let by_kind: BTreeMap<&str, &[Features]> =
            BTreeMap::from([("rule", &rules[..]), ("skill", &skills[..])]);
        let roster: BTreeMap<String, Requirement> = BTreeMap::new();
        let mentions = mention_edges("rule:style", "skill:standards");

        let out = read::why(
            &[],
            &roster,
            &BTreeMap::new(),
            &by_kind,
            &[],
            &mentions,
            "style",
        );
        assert!(
            out.contains("it points at `standards` (skill) via its `mention` field"),
            "a mention to a discovered member narrates as a resolved edge: {out}"
        );
        assert!(
            !out.contains("dangling mention"),
            "a resolved mention is never narrated as dangling: {out}"
        );
    }

    #[test]
    fn a_deferred_mention_to_an_absent_target_narrates_as_dangling() {
        // `style` mentions `skill:ghost`, absent from the corpus — the deferred mention
        // dangles. `why` narrates it as the gate's route verdict, never folded into the
        // resolved edge set as though it reached a real member.
        let rules = [feature("style", &[])];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("rule", &rules[..])]);
        let roster: BTreeMap<String, Requirement> = BTreeMap::new();
        let mentions = mention_edges("rule:style", "skill:ghost");

        let out = read::why(
            &[],
            &roster,
            &BTreeMap::new(),
            &by_kind,
            &[],
            &mentions,
            "style",
        );
        assert!(
            out.contains("dangling mention") && out.contains("ghost"),
            "a mention to an absent target narrates as a dangling mention naming its target: {out}"
        );
        assert!(
            !out.contains("it points at `ghost`"),
            "a dangling mention is never narrated as a resolved edge: {out}"
        );
    }

    #[test]
    fn a_dangling_mention_to_a_bare_name_narrates_it_as_a_requirement() {
        // The species half that already held: a bare name binds the reserved requirement
        // node, and `why` names it by species — never `` `ghost-req` (requirement) ``, as
        // though the corpus declared a kind called `requirement`.
        let rules = [feature("style", &[])];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("rule", &rules[..])]);
        let roster: BTreeMap<String, Requirement> = BTreeMap::new();
        let mentions = mention_edges("rule:style", "ghost-req");

        let out = read::why(
            &[],
            &roster,
            &BTreeMap::new(),
            &by_kind,
            &[],
            &mentions,
            "style",
        );
        assert!(
            out.contains("it mentions requirement `ghost-req`, which resolves to nothing"),
            "a dangling bare-name mention narrates its target as a requirement: {out}"
        );
        assert!(
            !out.contains("(requirement)"),
            "the reserved requirement node is never named as a kind: {out}"
        );
    }

    #[test]
    fn a_dangling_mention_to_a_leaf_address_narrates_it_as_a_leaf() {
        // `EMBEDDED_LEAF_KIND` is a marker distinct from every artifact kind, so naming it
        // in the kind slot tells a reader the surface declares a kind called `embedded`.
        // A leaf is named by species, exactly as a requirement is.
        let rules = [feature("style", &[])];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("rule", &rules[..])]);
        let roster: BTreeMap<String, Requirement> = BTreeMap::new();
        let mentions = mention_edges("rule:style", "rule:other/hook/on-enter/command");

        let out = read::why(
            &[],
            &roster,
            &BTreeMap::new(),
            &by_kind,
            &[],
            &mentions,
            "style",
        );
        assert!(
            out.contains(
                "it mentions leaf `rule:other/hook/on-enter/command`, which resolves to nothing"
            ),
            "a dangling leaf-address mention narrates its target as a leaf: {out}"
        );
        assert!(
            !out.contains("(embedded)"),
            "the reserved embedded-leaf marker is never named as a kind: {out}"
        );
    }

    #[test]
    fn a_mention_from_a_leaf_address_narrates_the_leaf_as_a_leaf() {
        // The incoming side of the same species question: the mention *source* is a leaf
        // address the SDK's own leaf writer emits, and the target resolves, so the edge
        // lands in the resolved set `why` narrates as an edge in.
        let rules = [feature("style", &[])];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("rule", &rules[..])]);
        let roster: BTreeMap<String, Requirement> = BTreeMap::new();
        let mentions = mention_edges("style/hook/on-enter/command", "rule:style");

        let out = read::why(
            &[],
            &roster,
            &BTreeMap::new(),
            &by_kind,
            &[],
            &mentions,
            "style",
        );
        assert!(
            out.contains("leaf `style/hook/on-enter/command` points at it via its `mention` field"),
            "a mention from a leaf address narrates its source as a leaf: {out}"
        );
        assert!(
            !out.contains("(embedded)"),
            "the reserved embedded-leaf marker is never named as a kind: {out}"
        );
    }
}

/// `why` narrates the **containment** family in its own voice: a host
/// contains the embedded members its body composes, and an embedded member is contained
/// by its host. It is a derived incidence over the admission and the composed members —
/// never a declared reference field — so the narration must not spell it "via its
/// `<field>` field", which would name a declaration no author wrote.
mod containment_narration {
    use std::collections::BTreeMap;

    use temper::compose::Requirement;
    use temper::extract::Features;
    use temper::read;

    use super::feature;

    /// The host rule `style` and the one `directive` its body composes — the embedded
    /// member's identity is its whole `<host-address>/<kind>/<key>` address.
    fn composing_corpus() -> ([Features; 1], [Features; 1]) {
        (
            [feature("style", &[])],
            [feature("rule:style/directive/no-force-push", &[])],
        )
    }

    #[test]
    fn a_host_narrates_the_members_its_body_composes_as_containment() {
        let (rules, directives) = composing_corpus();
        let by_kind: BTreeMap<&str, &[Features]> =
            BTreeMap::from([("rule", &rules[..]), ("directive", &directives[..])]);
        let roster: BTreeMap<String, Requirement> = BTreeMap::new();

        let out = read::why(&[], &roster, &BTreeMap::new(), &by_kind, &[], &[], "style");
        assert!(
            out.contains(
                "it contains `rule:style/directive/no-force-push` (directive) — an embedded \
                 member its body composes"
            ),
            "the host narrates its containment of the member its body composes: {out}"
        );
        assert!(
            !out.contains("via its `contains:directive` field"),
            "containment is an incidence, never a declared field the narration names: {out}"
        );
        assert!(
            !out.contains("it points at no member"),
            "a host whose body composes a member does not read as pointing at nothing: {out}"
        );
    }

    #[test]
    fn an_embedded_member_narrates_the_host_that_contains_it() {
        let (rules, directives) = composing_corpus();
        let by_kind: BTreeMap<&str, &[Features]> =
            BTreeMap::from([("rule", &rules[..]), ("directive", &directives[..])]);
        let roster: BTreeMap<String, Requirement> = BTreeMap::new();

        let out = read::why(
            &[],
            &roster,
            &BTreeMap::new(),
            &by_kind,
            &[],
            &[],
            "rule:style/directive/no-force-push",
        );
        assert!(
            out.contains("`style` (rule) contains it — its body composes this member"),
            "the embedded member narrates the host that contains it: {out}"
        );
        assert!(
            !out.contains("points at it via its `contains:directive` field"),
            "containment is an incidence, never a declared field the narration names: {out}"
        );
        assert!(
            !out.contains("Edges in: no member points at it."),
            "a contained member does not read as one nothing reaches: {out}"
        );
    }
}

#[test]
fn explain_narrates_kind_guidance_in_governing_contract() {
    // A kind's authored guidance in its contract rides the governing contract
    // narration, visible at the moment of authoring via `explain`.
    use temper::contract::{Contract, Predicate, Severity};
    let custom = [CustomMember {
        kind: "spec".to_string(),
        id: "myspec".to_string(),
        satisfies: Vec::new(),
    }];
    let members = [feature("myspec", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();
    let mut contracts: BTreeMap<String, Contract> = BTreeMap::new();
    let mut governing = common::clause_contract(
        "spec",
        vec![common::labelled_clause(
            "spec",
            Severity::Required,
            Predicate::Required {
                field: "name".to_string(),
            },
        )],
    );
    governing.guidance = Some("A spec documents the harness's shape.".to_string());
    contracts.insert("spec".to_string(), governing);

    let out = common::Explain {
        custom: &custom,
        roster: &roster,
        contracts: &contracts,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("myspec");
    assert!(
        out.contains("A spec documents the harness's shape."),
        "guidance appears in the governing contract narration: {out}"
    );
    assert!(
        out.contains("  • `spec.required.name`"),
        "clauses still appear alongside guidance, under the address a lock stamps: {out}"
    );
}

#[test]
fn explain_lists_a_when_bodys_address_under_its_host_clauses() {
    // The narration promises every address a finding here can print. A body clause files
    // under its own, so listing the host alone would leave an author reading a `rule` id
    // `explain` never named — and dialing it on faith.
    use temper::contract::{Clause, Contract, Predicate, Severity};
    let custom = [CustomMember {
        kind: "spec".to_string(),
        id: "myspec".to_string(),
        satisfies: Vec::new(),
    }];
    let members = [feature("myspec", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();
    let mut contracts: BTreeMap<String, Contract> = BTreeMap::new();
    contracts.insert(
        "spec".to_string(),
        Contract {
            name: "spec".to_string(),
            guidance: None,
            clauses: vec![Clause {
                label: "spec.when.source=github".to_string(),
                severity: Severity::Required,
                guidance: None,
                source: None,
                predicate: Predicate::When {
                    guard: Box::new(Predicate::Enum {
                        field: "source".to_string(),
                        values: vec!["github".to_string()],
                    }),
                    body: vec![Clause {
                        label: "spec.when.source=github.required.repo".to_string(),
                        severity: Severity::Advisory,
                        guidance: None,
                        source: None,
                        predicate: Predicate::Required {
                            field: "repo".to_string(),
                        },
                    }],
                },
            }],
        },
    );

    let out = common::Explain {
        custom: &custom,
        roster: &roster,
        contracts: &contracts,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("myspec");

    assert!(
        out.contains("  • `spec.when.source=github`"),
        "the host guard is still named: {out}"
    );
    assert!(
        out.contains("    ◦ `spec.when.source=github.required.repo`"),
        "and its body clause's own address sits under it: {out}"
    );
}

#[test]
fn explain_omits_governing_contract_guidance_when_absent() {
    // A kind with no guidance emits no guidance line in the governing contract
    // narration, but still narrates the clauses normally.
    use temper::contract::{Contract, Predicate, Severity};
    let custom = [CustomMember {
        kind: "spec".to_string(),
        id: "myspec".to_string(),
        satisfies: Vec::new(),
    }];
    let members = [feature("myspec", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();
    let mut contracts: BTreeMap<String, Contract> = BTreeMap::new();
    contracts.insert(
        "spec".to_string(),
        common::clause_contract(
            "spec",
            vec![common::labelled_clause(
                "spec",
                Severity::Required,
                Predicate::Required {
                    field: "name".to_string(),
                },
            )],
        ),
    );

    let out = common::Explain {
        custom: &custom,
        roster: &roster,
        contracts: &contracts,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("myspec");
    // Guidance narration marker (‣) should not appear.
    assert!(
        !out.contains("‣"),
        "no guidance marker appears when guidance is absent: {out}"
    );
    assert!(
        out.contains("  • `spec.required.name`"),
        "clauses still narrate normally, under the address a lock stamps: {out}"
    );
}

#[test]
fn explain_narrates_a_bare_kinds_guidance_with_no_member_of_it_in_the_corpus() {
    // The pre-member surface (embedded delivery): a bare kind name
    // resolves and narrates its declared guidance/cite even though no member of that
    // kind exists anywhere in the corpus — the whole point of teaching at authoring
    // time rather than at a member's own moment of failure.
    use temper::contract::Contract;
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();
    let mut contracts: BTreeMap<String, Contract> = BTreeMap::new();
    contracts.insert(
        "decision".to_string(),
        Contract {
            name: "decision".to_string(),
            guidance: Some("State the decision's rationale, not just its verdict.".to_string()),
            clauses: Vec::new(),
        },
    );
    // The cite rides the kind's own fact row: `Contract` has no column for it.
    let kinds = [drift::KindFactRow {
        cite: Some("https://example.com/decisions (retrieved 2026-07-24)".to_string()),
        ..common::kind_facts("decision", "decisions", "*.md")
    }];

    let out = common::Explain {
        roster: &roster,
        contracts: &contracts,
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("decision");
    assert!(
        out.contains("State the decision's rationale, not just its verdict."),
        "a bare kind name narrates its declared guidance with no member of it present: {out}"
    );
    assert!(
        out.contains("https://example.com/decisions"),
        "a bare kind name narrates its declared cite alongside its guidance: {out}"
    );
}

/// The contract map naming every row's kind — the existence oracle both kind
/// spellings resolve against, so a kind target's case threads it beside `kinds`.
fn kind_contracts(kinds: &[drift::KindFactRow]) -> BTreeMap<String, temper::contract::Contract> {
    kinds
        .iter()
        .map(|row| {
            (
                row.name.clone(),
                temper::contract::Contract {
                    name: row.name.clone(),
                    guidance: None,
                    clauses: Vec::new(),
                },
            )
        })
        .collect()
}

#[test]
fn a_kind_qualified_name_no_kind_declares_is_not_found() {
    // The explicit `kind:` spelling is checked against the same kind set the bare name
    // resolves against: `kind:frobnicate` is a name nothing declares, and reading it as
    // a kind with nothing to teach would say "no guidance declared" — an answer only a
    // *declared* kind gives — for a kind that does not exist.
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let kinds = [common::kind_facts("decision", "decisions", "*.md")];

    let missing = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:frobnicate");
    assert!(
        missing.contains(
            "No member, requirement, kind, pattern, or leaf address named `kind:frobnicate`"
        ),
        "a qualified name no kind declares is NotFound: {missing}"
    );
    assert!(
        !missing.contains("No authoring guidance is declared"),
        "it never reads as a declared kind with nothing to teach: {missing}"
    );

    // The declared kind narrates under the same spelling: unguided, but its row still
    // says where a member of it lands and how a reference to one is spelled.
    let declared = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:decision");
    assert!(
        declared.contains("Kind `decision`") && declared.contains("`decision:<name>`"),
        "the declared-but-unguided kind still narrates under the same spelling: {declared}"
    );
    assert!(
        !declared.contains("No member, requirement, kind, pattern, or leaf address named"),
        "and is never the NotFound the undeclared name gets: {declared}"
    );
}

#[test]
fn a_layout_kind_narrates_its_regions_in_order_and_a_document_that_fits_them() {
    // The authoring entry point for a kind whose body is typed: an author with no
    // member of it to copy reads the regions the document is parsed as, in order, and a
    // skeleton carrying every position the reader binds.
    let kinds = [drift::KindFactRow {
        content: Some(common::intent_layout_row()),
        ..common::kind_facts("intent", "specs", "intent.md")
    }];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();

    let out = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:intent");
    let region_lines: Vec<&str> = out
        .lines()
        .filter(|line| {
            line.starts_with("  1.") || line.starts_with("  2.") || line.starts_with("  3.")
        })
        .collect();
    assert_eq!(region_lines.len(), 3, "one line per declared region: {out}");
    assert!(
        region_lines[0].contains("prose") && region_lines[0].contains("preamble"),
        "the first region is the verbatim prose one, which takes the preamble: {out}"
    );
    assert!(
        region_lines[1].contains("field `intent`"),
        "the second region names the field slot it fills: {out}"
    );
    assert!(
        region_lines[2].contains("collection of `invariant`"),
        "the third region names the member kind its child headings instantiate: {out}"
    );

    let skeleton = out
        .split("A document that fits it:")
        .nth(1)
        .unwrap_or_default();
    assert!(
        skeleton.contains("<the preamble"),
        "the skeleton opens on the preamble the prose region captures: {out}"
    );
    assert!(
        skeleton.contains("<the span filling the `intent` field>"),
        "the skeleton marks the heading whose span fills the field slot: {out}"
    );
    assert!(
        skeleton.contains("## <heading>") && skeleton.contains("one `invariant` member"),
        "the skeleton marks a collection child heading as one member: {out}"
    );
    // The layout declares no heading text, so the skeleton must not invent one.
    assert!(
        !skeleton.contains("# Intent"),
        "a heading a region binds is a placeholder, never a title the layout never declared: {out}"
    );
}

#[test]
fn a_layouts_trailing_prose_region_still_leads_the_skeleton() {
    // The preamble is the span before the first heading whatever position its region
    // takes, so a trailing prose region's span still opens the document — the one thing
    // reading the region list top-to-bottom would get backwards.
    let kinds = [drift::KindFactRow {
        content: Some(LayoutRow {
            regions: vec![
                LayoutRegionRow {
                    region: "field".to_string(),
                    import: None,
                    slot: Some("intent".to_string()),
                    member_kind: None,
                    key: None,
                },
                LayoutRegionRow {
                    region: "prose".to_string(),
                    import: None,
                    slot: None,
                    member_kind: None,
                    key: None,
                },
            ],
        }),
        ..common::kind_facts("intent", "specs", "intent.md")
    }];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();

    let out = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:intent");
    let skeleton = out
        .split("A document that fits it:")
        .nth(1)
        .unwrap_or_default();
    let preamble = skeleton
        .find("<the preamble")
        .expect("the skeleton carries a preamble");
    let heading = skeleton
        .find("# <heading>")
        .expect("the skeleton carries the field's heading");
    assert!(
        preamble < heading,
        "the preamble leads the skeleton though its region is declared last: {out}"
    );
}

#[test]
fn a_composed_kind_narrates_the_embedded_kinds_it_admits_and_their_leaves() {
    // A composed kind — one admitting child kinds into its own body, through a
    // path-less template or a layout collection — is the shape an author most needs
    // told: what may be embedded, and what each embedded member is made of.
    let kinds = [drift::KindFactRow {
        templates: vec![
            TemplateRow {
                kind: "decision".to_string(),
                path: None,
            },
            TemplateRow {
                kind: "supporting-doc".to_string(),
                path: Some("*.md".to_string()),
            },
        ],
        content: Some(common::intent_layout_row()),
        ..common::kind_facts("spec", "specs", "*.md")
    }];
    let mut chosen = feature("spec:s/decision/baked-projection", &[]);
    chosen.fields = BTreeMap::from([
        (
            "because".to_string(),
            serde_json::Value::String("the projection is not the database".to_string()),
        ),
        (
            "chosen".to_string(),
            serde_json::Value::String("declaration rows".to_string()),
        ),
    ]);
    let decisions = [chosen];
    let invariants: [Features; 0] = [];
    let by_kind: BTreeMap<&str, &[Features]> =
        BTreeMap::from([("decision", &decisions[..]), ("invariant", &invariants[..])]);

    let out = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:spec");
    assert!(
        out.contains("• `decision` — the leaves its members carry today: `because`, `chosen`"),
        "an admitted embedded kind narrates the leaves its members carry: {out}"
    );
    assert!(
        out.contains("• `invariant` — no member of it is in this surface yet"),
        "a layout collection's member kind is admitted too, and an empty one says so: {out}"
    );
    assert!(
        out.contains("• `supporting-doc` — at `*.md`"),
        "a templated file child is narrated as a unit of its own, never an embedded kind: {out}"
    );
}

#[test]
fn a_hosted_kinds_declared_leaf_set_renders_with_no_member_of_it_present() {
    // The moment the column exists for: `decision` is admitted into a `spec` body and the
    // surface holds no decision member anywhere, so the corpus union can teach nothing.
    // Its own row carries the leaf set derived at emit from the value type — the type is
    // the declaration — and that is what the adopter reads before authoring one.
    // `invariant` declares none, so its strand still falls back to what its members carry.
    let kinds = [
        drift::KindFactRow {
            templates: vec![
                TemplateRow {
                    kind: "decision".to_string(),
                    path: None,
                },
                TemplateRow {
                    kind: "invariant".to_string(),
                    path: None,
                },
            ],
            ..common::kind_facts("spec", "specs", "*.md")
        },
        drift::KindFactRow {
            leaves: vec!["chosen".to_string(), "because".to_string()],
            ..common::kind_facts("decision", "specs/decisions", "*.md")
        },
        common::kind_facts("invariant", "specs/invariants", "*.md"),
    ];
    let mut held = feature("spec:s/invariant/one-home", &[]);
    held.fields = BTreeMap::from([(
        "statement".to_string(),
        serde_json::Value::String("one job, one home".to_string()),
    )]);
    let invariants = [held];
    let decisions: [Features; 0] = [];
    let by_kind: BTreeMap<&str, &[Features]> =
        BTreeMap::from([("decision", &decisions[..]), ("invariant", &invariants[..])]);

    let out = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:spec");
    assert!(
        out.contains("• `decision` — the leaves a member of it carries: `chosen`, `because`"),
        "the declared set renders in declaration order with no member of the kind present: {out}"
    );
    assert!(
        !out.contains("`decision` — no member of it is in this surface yet"),
        "and it displaces the empty-corpus line rather than sitting beside it: {out}"
    );
    assert!(
        out.contains("• `invariant` — the leaves its members carry today: `statement`"),
        "a hosted kind whose row declares no set still narrates the corpus union: {out}"
    );
}

#[test]
fn a_vowel_initial_hosting_kind_narrates_both_hosted_strands_with_no_article_before_its_name() {
    // The narration cannot know how a kind name is pronounced, so it never composes an
    // English article ahead of one: `a `intent` member` is wrong for every vowel-initial
    // kind, and `an` would be wrong for every other. Both hosted-kinds strands spell the
    // article-free form the locus strand already uses — `a member of `{name}``.
    let kinds = [drift::KindFactRow {
        templates: vec![
            TemplateRow {
                kind: "invariant".to_string(),
                path: None,
            },
            TemplateRow {
                kind: "supporting-doc".to_string(),
                path: Some("*.md".to_string()),
            },
        ],
        ..common::kind_facts("intent", "specs", "intent.md")
    }];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();

    let out = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:intent");
    assert!(
        out.contains("Kinds it hosts in its own body — a member of `intent` admits these"),
        "the embedded strand names the kind without an article before it: {out}"
    );
    assert!(
        out.contains("each owns its own unit, under that of a member of `intent`"),
        "and so does the file-children strand: {out}"
    );
    assert!(
        !out.contains("a `intent`") && !out.contains("an `intent`"),
        "neither article is composed ahead of the kind name: {out}"
    );
}

#[test]
fn a_registration_kinds_locus_and_address_form_render_with_no_member_of_it_present() {
    // The adopter's actual moment: `hook` is declared, the surface carries no hook member
    // anywhere, and the two things they need told are where a member of it lands and how a
    // reference to one is spelled. Both read off the declaration alone — with `by_kind`
    // empty, no line below can have come from a corpus read.
    //
    // The locus is not either/or: a registration kind carries a collection address *and* a
    // `governs` pair, saying different things — where the member keys, and where the
    // document carrying it is discovered.
    let kinds = [drift::KindFactRow {
        unit_shape: Some("file".to_string()),
        registration: vec!["event(event)".to_string()],
        shape: Some("fields".to_string()),
        collection_address: Some(CollectionAddressRow {
            key_path: "hooks.<Event>".to_string(),
            entry_shape: "group-array(hooks;matcher)".to_string(),
        }),
        ..common::kind_facts("hook", ".claude", "settings.json")
    }];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();

    let out = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:hook");
    assert!(
        out.contains("`hooks.<Event>`") && out.contains("`settings.json` manifest"),
        "the collection address names which manifest and which key path a member keys at: {out}"
    );
    assert!(
        out.contains("`.claude/settings.json`"),
        "the governs pair names the document a member of it is discovered in: {out}"
    );
    assert!(
        out.contains("`event(event)`"),
        "the declared registration channel is named in its wire spelling: {out}"
    );
    assert!(
        out.contains("`hook:<name>`"),
        "a kind with a locus of its own spells the top-level address form: {out}"
    );
    assert!(
        !out.contains("/hook/<key>"),
        "no kind hosts `hook`, so no host-qualified form is invented for it: {out}"
    );
}

#[test]
fn a_hosted_kind_spells_the_host_qualified_address_form_and_names_the_kinds_that_host_it() {
    // Three arms over one member-less surface. A top-level kind takes `<kind>:<name>`; a
    // kind only ever hosted takes `<host-address>/<kind>/<key>` and names its hosts — and
    // `supporting-doc` is hosted as a *file* child, whose declaration row still carries a
    // host-qualified address, so the host scan must read path-bearing templates too. A
    // kind declaring nothing at all keeps the clean "nothing declared" line, address form
    // included: the form rides the same guard rather than rendering off the kind name.
    let kinds = [
        common::rule_kind_facts(None, &["always"]),
        common::skill_kind_facts(None, &[]),
        // The nested-file locus: no `governs` pair of its own, its path fact living in the
        // host's template.
        common::builtin_kind_row("supporting-doc"),
        drift::KindFactRow {
            locus_root: None,
            locus_glob: Vec::new(),
            ..common::kind_facts("orphan", "", "")
        },
    ];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();

    let top_level = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:rule");
    let rule_glob = &common::builtin_kind_row("rule").locus_glob[0];
    assert!(
        top_level.contains(&format!("discovered at `{rule_glob}`")),
        "a file-locus kind names the document a member of it is discovered in: {top_level}"
    );
    assert!(
        top_level.contains("`rule:<name>`"),
        "and spells its top-level address form: {top_level}"
    );
    assert!(
        !top_level.contains("Kinds that host it"),
        "no kind hosts `rule`, so it grows no hosting strand: {top_level}"
    );

    let hosted = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:supporting-doc");
    assert!(
        hosted.contains("`skill` — as a file child, at `*.md`"),
        "a file child names the kind that hosts it and the path under the host's unit: {hosted}"
    );
    assert!(
        hosted.contains("`<host-address>/supporting-doc/<key>`"),
        "a kind only ever hosted takes the host-qualified address form: {hosted}"
    );
    assert!(
        !hosted.contains("`supporting-doc:<name>`"),
        "and never the top-level form, which no locus of its own would back: {hosted}"
    );

    let bare = common::Explain {
        contracts: &kind_contracts(&kinds),
        kind_facts: &kinds,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("kind:orphan");
    assert!(
        bare.contains("No authoring guidance is declared"),
        "a kind declaring nothing at all still narrates cleanly: {bare}"
    );
    assert!(
        !bare.contains("orphan:<name>") && !bare.contains("/orphan/<key>"),
        "the address form rides the same guard rather than rendering off the kind name: {bare}"
    );
}

#[test]
fn explain_narrates_a_kind_absent_guidance_cleanly() {
    // A kind resolved by bare name that declares neither guidance nor cite narrates a
    // clean "nothing declared" line — never silence (which would read as an
    // unresolved target) and never a stray guidance bullet with nothing behind it.
    use temper::contract::Contract;
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();
    let mut contracts: BTreeMap<String, Contract> = BTreeMap::new();
    contracts.insert(
        "decision".to_string(),
        Contract {
            name: "decision".to_string(),
            guidance: None,
            clauses: Vec::new(),
        },
    );

    let out = common::Explain {
        roster: &roster,
        contracts: &contracts,
        by_kind: &by_kind,
        ..Default::default()
    }
    .run("decision");
    assert!(
        out.contains("No authoring guidance is declared"),
        "an absent-guidance kind still narrates cleanly rather than silently: {out}"
    );
    assert!(
        !out.contains('‣'),
        "no guidance marker appears when there is no guidance to mark: {out}"
    );
}

/// A custom embedded kind declaring `guidance`/`cite`, admitted over `memory` with no
/// member of it ever instantiated — the exact shape embedded delivery exists for: a kind
/// absent a unit is not a kind absent counsel.
const EMBEDDED_KIND_GUIDANCE_PROGRAM: &str = r#"
import { harness, kind, text } from "@dtmd/temper";
import { memory } from "@dtmd/temper/claude-code";

const decision = kind<Record<never, never>>({
  name: "decision",
  locus: { kind: "embedded" },
  unitShape: "file",
  registration: [{ via: "always" }],
  guidance: "State the decision's rationale, not just its verdict.",
  cite: "https://example.com/decisions (retrieved 2026-07-24)",
});

export default harness({
  members: [memory({ name: "CLAUDE", prose: text`# Notes` })],
  admit: [{ host: memory, admits: [decision], prose: true }],
});
"#;

#[test]
fn explain_narrates_a_custom_embedded_kinds_guidance_after_a_full_sdk_round_trip() {
    // Embedded delivery, proven end to end rather than by hand-built
    // `Contract`s: a custom embedded kind's declared guidance/cite ride a
    // locus-optional kind-fact row through the real SDK `emit`, reconstruct as a
    // `CustomKind` off the lock, and `explain kind:<name>` narrates them with no
    // member of the kind ever authored.
    common::ensure_sdk_built();
    let (harness, into) = common::wire_sdk_harness(
        "embedded-kind-guidance-round-trip",
        EMBEDDED_KIND_GUIDANCE_PROGRAM,
    );
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect("the SDK program emits a lock carrying the embedded kind's row");

    let out = common::explain_in(&harness, "kind:decision");
    assert!(
        out.contains("State the decision's rationale, not just its verdict."),
        "the embedded kind's declared guidance narrates through the real lock: {out}"
    );
    assert!(
        out.contains("https://example.com/decisions"),
        "the embedded kind's declared cite narrates through the real lock: {out}"
    );
}

/// A `.claude/settings.json` whose one `PreToolUse` matcher group carries one clean
/// `command` handler — the smallest harness where an embedded member exists **only**
/// because a host kind's own read composed it. A registration row drops its `fields` at
/// the lock, so no `nested_member` row carries this handler: the lock-only corpus
/// cannot see it, and the gate's two-contributor one can.
const ONE_HANDLER_SETTINGS: &str = r#"{
  "hooks": {
    "PreToolUse": [
      { "matcher": "Bash", "hooks": [ { "type": "command", "command": "echo guard" } ] }
    ]
  }
}"#;

#[test]
fn explain_narrates_a_composed_handler_member_the_gate_judged() {
    // The read ranges over the same embedded corpus the gate does (contract.md, "Read
    // verbs": "Every reading is a projection over the same resolved edges the gate
    // uses"). A handler composed off its host hook's manifest read reaches no
    // `nested_member` row, so a lock-only corpus answered "No member named …" from all
    // three strands about a member `check` had just judged.
    let harness = common::tmpdir("explain-composed-handler");
    common::write_settings(&harness, ONE_HANDLER_SETTINGS);

    // The vacuity pin, on the check side of this very fixture: the handler is a member
    // the gate checked, so the narration below is judged against a non-empty corpus
    // rather than agreeing with an absence twice.
    let (findings, _ok) = common::check_harness(&harness);
    let checked = common::findings_for(&findings, "coverage.checked");
    assert_eq!(
        checked.len(),
        1,
        "expected exactly one checked summary, got: {findings:#?}"
    );
    assert!(
        checked[0].contains("handler (1 embedded)"),
        "the gate checks the composed handler as a member: {}",
        checked[0]
    );

    let out = common::explain_in(&harness, "member:hook:PreToolUse:Bash/handler/0");
    assert!(
        !out.contains("is in the surface"),
        "the member the gate judged resolves through `explain`, never as absent: {out}"
    );
    // All three strands narrate it, each by the line only that strand prints.
    assert!(
        out.contains("everything that holds it in place"),
        "the `why` strand narrates the composed member: {out}"
    );
    assert!(
        out.contains("the blast radius if it is removed or renamed"),
        "the `impact` strand narrates the composed member: {out}"
    );
    assert!(
        out.contains("its declared neighborhood"),
        "the `context` strand narrates the composed member: {out}"
    );
    // And it narrates it as a `handler`, under its host's containment — the two facts
    // the composed corpus is what carries.
    assert!(
        out.contains("`handler` kind binds the `handler` default contract"),
        "the composed member takes its kind's contract, the one the gate judged it \
         under: {out}"
    );
    assert!(
        out.contains("`PreToolUse:Bash` (hook) contains it"),
        "and reads as its host hook's composed child: {out}"
    );
}

#[test]
fn explain_narrates_a_builtin_kinds_floor_facts_on_a_harness_carrying_no_member_of_it() {
    // `emit` writes a `kind` row only for a kind the assembly declares a member of, so a
    // read off the committed family alone left `explain kind:agent` on an agent-less
    // harness at the "nothing declared" line — exactly the adopter a bare-kind narration
    // exists for (contract.md, "Read verbs"). The embedded built-in lock's own rows lie
    // underneath the committed ones, so the floor answers where the harness is silent.
    let harness = common::scaffold("explain-builtin-kind-floor-facts");
    common::write_lock(&harness, drift::Declarations::default(), Vec::new());

    let out = common::explain_in(&harness, "kind:agent");
    assert!(
        !out.contains("No authoring guidance is declared"),
        "a built-in kind the harness has no member of narrates its floor facts, not the \
         empty line: {out}"
    );
    assert!(
        out.contains("`.claude/agents/**/*.md`"),
        "the floor row names where an agent lands — locus root and glob: {out}"
    );
    assert!(
        out.contains("`description-trigger(description)`"),
        "and the registration channel an agent reaches the session on: {out}"
    );
    assert!(
        out.contains("`agent:<name>`"),
        "and the address form a reference to one is spelled in: {out}"
    );
}

#[test]
fn a_committed_kind_row_for_a_builtin_kind_wins_over_the_embedded_one() {
    // Precedence, name-keyed and **wholesale**: the committed row is the harness's own
    // authored declaration for the kind, so the floor never shows through its gaps — a
    // half-backfilled reading would narrate a locus and a channel the harness never
    // declared together.
    let harness = common::scaffold("explain-committed-kind-row-wins");
    common::write_lock(
        &harness,
        drift::Declarations {
            kinds: vec![common::kind_facts("agent", "docs/agents", "*.md")],
            ..drift::Declarations::default()
        },
        Vec::new(),
    );

    let out = common::explain_in(&harness, "kind:agent");
    assert!(
        out.contains("`docs/agents/*.md`"),
        "the committed row's locus is the one narrated: {out}"
    );
    assert!(
        !out.contains(".claude/agents"),
        "the embedded row's locus never shows through it: {out}"
    );
    assert!(
        !out.contains("description-trigger"),
        "nor does any other column of the row the committed one displaced: {out}"
    );
}

#[test]
fn a_requirement_with_a_telemetry_verifier_narrates_the_field_strand() {
    let skills = [
        feature("skill-a", &["telemetry-req"]),
        feature("skill-b", &["telemetry-req"]),
    ];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster = BTreeMap::from([(
        "telemetry-req".to_string(),
        Requirement {
            name: "telemetry-req".to_string(),
            prose: None,
            kind: None,
            required: false,
            clauses: Vec::new(),
            verifier: Some(temper::compose::Verifier::Telemetry {
                events: vec!["SkillInvoked".to_string()],
            }),
        },
    )]);

    let readout = tap_readout(&[
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-a"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-a"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-b"),
    ]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        ..Default::default()
    }
    .run("requirement:telemetry-req");
    assert!(
        out.contains("its local telemetry"),
        "a requirement target carries a field strand when the verifier is Telemetry: {out}"
    );
    assert!(
        out.contains("Requirement `telemetry-req`"),
        "the requirement name is narrated: {out}"
    );
    assert!(
        out.contains("`SkillInvoked`"),
        "the declared event name is narrated: {out}"
    );
}

#[test]
fn a_requirement_with_no_telemetry_verifier_gets_no_field_strand() {
    let skills = [feature("skill-a", &["script-req"])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster = BTreeMap::from([(
        "script-req".to_string(),
        Requirement {
            name: "script-req".to_string(),
            prose: None,
            kind: None,
            required: false,
            clauses: Vec::new(),
            verifier: Some(temper::compose::Verifier::Script {
                path: "tests/verify.sh".to_string(),
            }),
        },
    )]);

    let readout = tap_readout(&[common::tap_record(
        TAP_RECORD_VERSION,
        TapEvent::SkillInvoked,
        "skill-a",
    )]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        ..Default::default()
    }
    .run("requirement:script-req");
    assert!(
        !out.contains("its local telemetry"),
        "a requirement with a script verifier carries no field strand: {out}"
    );
    assert!(
        out.contains("Requirement `script-req`"),
        "the requirement is still narrated: {out}"
    );
}

#[test]
fn a_requirement_telemetry_field_strand_shows_event_counts_per_satisfier() {
    let skills = [
        feature("skill-a", &["telemetry-req"]),
        feature("skill-b", &["telemetry-req"]),
    ];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster = BTreeMap::from([(
        "telemetry-req".to_string(),
        Requirement {
            name: "telemetry-req".to_string(),
            prose: None,
            kind: None,
            required: false,
            clauses: Vec::new(),
            verifier: Some(temper::compose::Verifier::Telemetry {
                events: vec!["SkillInvoked".to_string(), "ToolUse".to_string()],
            }),
        },
    )]);

    let readout = tap_readout(&[
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-a"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-a"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-b"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "skill-a"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "skill-b"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "skill-b"),
    ]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        ..Default::default()
    }
    .run("requirement:telemetry-req");
    assert!(
        out.contains("`SkillInvoked` — 3 record"),
        "all declared events' counts are narrated: {out}"
    );
    assert!(
        out.contains("`ToolUse` — 3 record"),
        "the second declared event is also narrated: {out}"
    );
    assert!(
        out.contains("2 distinct member"),
        "distinct members among satisfiers are counted: {out}"
    );
}

#[test]
fn a_requirement_telemetry_field_strand_names_zero_hit_satisfiers() {
    let skills = [
        feature("skill-a", &["telemetry-req"]),
        feature("skill-b", &["telemetry-req"]),
        feature("skill-c", &["telemetry-req"]),
    ];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster = BTreeMap::from([(
        "telemetry-req".to_string(),
        Requirement {
            name: "telemetry-req".to_string(),
            prose: None,
            kind: None,
            required: false,
            clauses: Vec::new(),
            verifier: Some(temper::compose::Verifier::Telemetry {
                events: vec!["SkillInvoked".to_string()],
            }),
        },
    )]);

    let readout = tap_readout(&[
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-a"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-b"),
    ]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        ..Default::default()
    }
    .run("requirement:telemetry-req");
    assert!(
        out.contains("Satisfiers with zero records"),
        "zero-hit satisfiers are named: {out}"
    );
    assert!(
        out.contains("`skill-c`"),
        "the specific zero-hit satisfier is listed: {out}"
    );
    let zero_section = out.split("Satisfiers with zero records").last().unwrap();
    assert!(
        zero_section.contains("`skill-c`") && !zero_section.contains("`skill-a`"),
        "only zero-hit satisfiers are listed, not skill-a which has records: {out}"
    );
}

#[test]
fn an_unfilled_telemetry_requirement_with_an_empty_log_narrates_the_field_strand() {
    let skills = [feature("skill-a", &[]), feature("skill-b", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster = BTreeMap::from([(
        "unfilled-telemetry-req".to_string(),
        Requirement {
            name: "unfilled-telemetry-req".to_string(),
            prose: None,
            kind: None,
            required: false,
            clauses: Vec::new(),
            verifier: Some(temper::compose::Verifier::Telemetry {
                events: vec!["SkillInvoked".to_string()],
            }),
        },
    )]);

    let readout = tap_readout(&[]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        ..Default::default()
    }
    .run("requirement:unfilled-telemetry-req");
    assert!(
        out.contains("No member satisfies it."),
        "the requirement is narrated as unfilled: {out}"
    );
    assert!(
        out.contains("its local telemetry"),
        "an unfilled requirement with declared telemetry still narrates a field strand: {out}"
    );
    assert!(
        out.contains("no satisfiers"),
        "the field strand notes that the requirement has no satisfiers: {out}"
    );
}

#[test]
fn an_unfilled_telemetry_requirement_narrates_records_against_the_declared_member_corpus() {
    let skills = [feature("skill-a", &[]), feature("skill-b", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster = BTreeMap::from([(
        "unfilled-telemetry-req".to_string(),
        Requirement {
            name: "unfilled-telemetry-req".to_string(),
            prose: None,
            kind: None,
            required: false,
            clauses: Vec::new(),
            verifier: Some(temper::compose::Verifier::Telemetry {
                events: vec!["SkillInvoked".to_string()],
            }),
        },
    )]);

    let readout = tap_readout(&[
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-a"),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "skill-b"),
    ]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        ..Default::default()
    }
    .run("requirement:unfilled-telemetry-req");
    assert!(
        out.contains("No member satisfies it."),
        "the requirement is narrated as unfilled: {out}"
    );
    assert!(
        out.contains("its local telemetry"),
        "the field strand is present: {out}"
    );
    assert!(
        out.contains("no satisfiers"),
        "the field strand notes the absence of satisfiers: {out}"
    );
    assert!(
        out.contains("declared member corpus"),
        "the field strand notes it reports against the declared member corpus: {out}"
    );
    assert!(
        out.contains("`SkillInvoked` — 2 record"),
        "events from declared members are counted, even with no satisfiers: {out}"
    );
    assert!(
        out.contains("2 distinct member"),
        "distinct members among declared members are counted: {out}"
    );
}

#[test]
fn a_nested_instructions_loaded_record_joins_to_its_placement_folded_member_id() {
    // A nested CLAUDE.md with id `subdir:CLAUDE` (placement-folded by fold_file_id).
    // An InstructionsLoaded record naming the repo-relative path should normalize
    // to the placement-folded id via the lock's path-to-id map, joining to the member.
    let memories = [feature("subdir:CLAUDE", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("memory", &memories[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    // TapRecord with the repo-relative path as identity.
    let readout = tap_readout(&[common::tap_record(
        TAP_RECORD_VERSION,
        TapEvent::InstructionsLoaded,
        ".claude/subdir/CLAUDE.md",
    )]);

    // Build path_to_id map: maps the repo-relative path to the placement-folded id.
    let mut path_to_id: BTreeMap<String, String> = BTreeMap::new();
    path_to_id.insert(
        ".claude/subdir/CLAUDE.md".to_string(),
        "subdir:CLAUDE".to_string(),
    );

    let out = common::Explain {
        roster: &roster,
        by_kind: &by_kind,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        path_to_id: &path_to_id,
        ..Default::default()
    }
    .run("subdir:CLAUDE");
    assert!(
        out.contains("its local telemetry"),
        "the nested member's field strand narrates telemetry: {out}"
    );
    assert!(
        out.contains("`InstructionsLoaded` — 1 of 1"),
        "the InstructionsLoaded record names the nested member's placement-folded id and joins: {out}"
    );
}

#[test]
fn an_instructionsloaded_record_whose_path_no_discovered_member_or_lock_row_names_joins_no_member()
{
    // A root rule `x` the map carries, beside a load of a nested rule sharing its stem
    // that no member was read from (gitignored, say): only the mapped load credits `x`.
    let rules = [feature("x", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("rule", &rules[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();
    let readout = tap_readout(&[
        common::tap_record(
            TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            ".claude/rules/x.md",
        ),
        common::tap_record(
            TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            "apps/web/.claude/rules/x.md",
        ),
    ]);
    let path_to_id = BTreeMap::from([(".claude/rules/x.md".to_string(), "x".to_string())]);

    let out = common::Explain {
        roster: &roster,
        by_kind: &by_kind,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        path_to_id: &path_to_id,
        ..Default::default()
    }
    .run("x");
    assert!(
        out.contains("`InstructionsLoaded` — 1 of 1"),
        "only the mapped load joins, in the count and the denominator: {out}"
    );
    assert!(
        !out.contains("outside the project root"),
        "an unmapped in-tree load is not narrated as off-root: {out}"
    );
}

#[test]
fn a_kind_qualified_member_address_resolves_as_member() {
    let custom = [CustomMember {
        kind: "memory".to_string(),
        id: "CLAUDE".to_string(),
        satisfies: Vec::new(),
    }];
    let members = [feature("CLAUDE", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("memory", &members[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let out = common::Explain {
        custom: &custom,
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("memory:CLAUDE");
    assert!(
        out.contains("everything that holds it in place"),
        "a kind-qualified member address resolves as a member and narrates why: {out}"
    );
    assert!(
        !out.contains("No member"),
        "it does not fall through to bare-name resolution: {out}"
    );
}

#[test]
fn an_undeclared_kind_in_qualified_form_is_not_found() {
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("unknown:CLAUDE");
    assert!(
        out.contains(
            "No member, requirement, kind, pattern, or leaf address named `unknown:CLAUDE`"
        ),
        "an undeclared kind in qualified form is NotFound: {out}"
    );
}

#[test]
fn a_bare_name_in_multiple_kinds_is_ambiguous() {
    let custom = [
        CustomMember {
            kind: "skill".to_string(),
            id: "shared".to_string(),
            satisfies: Vec::new(),
        },
        CustomMember {
            kind: "rule".to_string(),
            id: "shared".to_string(),
            satisfies: Vec::new(),
        },
    ];
    let skills = [feature("shared", &[])];
    let rules = [feature("shared", &[])];
    let by_kind: BTreeMap<&str, &[Features]> =
        BTreeMap::from([("skill", &skills[..]), ("rule", &rules[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();

    let out = common::Explain {
        custom: &custom,
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("shared");
    assert!(
        out.contains("names more than one thing"),
        "a bare name in multiple kinds is ambiguous: {out}"
    );
    assert!(
        out.contains("`skill:shared`"),
        "the ambiguity names the first qualified form: {out}"
    );
    assert!(
        out.contains("`rule:shared`"),
        "the ambiguity names the second qualified form: {out}"
    );
}

#[test]
fn explain_resolves_a_nested_file_child_at_its_host_qualified_address() {
    // A nested file child's identity is its whole `<host-address>/<kind>/<key>` address,
    // so that is the spelling `explain` answers — the same one an embedded member already
    // resolved at, over one grammar.
    let harness = common::tmpdir("explain-file-child-address");
    common::write_host_with_home(&harness, "alpha");
    common::write_host_with_home(&harness, "beta");

    // Non-vacuity, on the check side of this very fixture: both children are members the gate judged, so the
    // narrations below are read against a live corpus rather than agreeing with an
    // absence twice.
    let (findings, ok) = common::check_harness(&harness);
    let checked = common::findings_for(&findings, "coverage.checked");
    assert!(
        checked
            .iter()
            .any(|line| line.contains("supporting-doc (2)")),
        "the gate checks both file children as members: {findings:#?}"
    );
    assert!(
        ok,
        "two hosts each carrying a `home` checks clean: {findings:#?}"
    );

    let out = common::explain_in(&harness, "skill:alpha/supporting-doc/home");
    assert!(
        out.contains("Member `skill:alpha/supporting-doc/home` (supporting-doc)"),
        "the file child resolves at its host-qualified address: {out}"
    );
    // And it resolves under the host its address names, never the other carrier's.
    assert!(
        out.contains("`alpha` (skill) contains it"),
        "the host segment is what the child resolves under: {out}"
    );
    assert!(
        !out.contains("beta"),
        "the same key under another host is a different member: {out}"
    );
}

#[test]
fn explain_refuses_a_bare_file_child_key_two_hosts_carry_by_naming_both() {
    // Resolution is total: an address names exactly one thing or the verb refuses. The
    // bare key is the short form, and it resolves only while one host carries it — carried
    // by two it names nothing, and every carrier's full address comes back as the spelling
    // to retry with.
    let harness = common::tmpdir("explain-file-child-bare-key");
    common::write_host_with_home(&harness, "alpha");

    let only = common::explain_in(&harness, "home");
    assert!(
        only.contains("Member `skill:alpha/supporting-doc/home` (supporting-doc)"),
        "one carrier: the bare key resolves to the member it can only mean: {only}"
    );

    common::write_host_with_home(&harness, "beta");
    let both = common::explain_in(&harness, "home");
    assert!(
        both.contains("`home` names more than one thing in the surface"),
        "two carriers: the bare key names nothing, and `explain` never guesses: {both}"
    );
    for carrier in [
        "`skill:alpha/supporting-doc/home`",
        "`skill:beta/supporting-doc/home`",
    ] {
        assert!(
            both.contains(carrier),
            "every carrier is named as the spelling to retry with — {carrier} missing: {both}"
        );
    }
}

/// Three declared layers — an `area` at an `at` locus, a `page` nested under it owning a
/// directory unit of its own, and a `leaf` nested under the page. The read side's own
/// two-layer corpus: the grammar reads an address of any depth, and this is the corpus
/// behind it.
const TWO_LAYER_PROGRAM: &str = r#"
import { harness, kind, text } from "@dtmd/temper";

const leaf = kind<object>({
  name: "leaf",
  locus: { kind: "nested-file" },
  unitShape: "file",
});

const page = kind<object>({
  name: "page",
  locus: { kind: "nested-file" },
  unitShape: "directory",
  templates: [{ kind: leaf, path: "*.md" }],
});

const area = kind<object>({
  name: "area",
  locus: { kind: "at", root: ".claude/areas", glob: "*/AREA.md" },
  unitShape: "directory",
  registration: [],
  templates: [{ kind: page, path: "*/PAGE.md" }],
});

const ops = area({ name: "ops", prose: text`# Ops` });
const gate = page({ name: "gate", host: ops, prose: text`# The gate` });
const risk = page({ name: "risk", host: ops, prose: text`# Risk` });

export default harness({
  members: [
    ops,
    gate,
    risk,
    leaf({ name: "home", host: gate, prose: text`# Gate home` }),
    leaf({ name: "home", host: risk, prose: text`# Risk home` }),
  ],
});
"#;

#[test]
fn explain_resolves_a_two_layer_address_composing_through_both_hosts() {
    // A nested member's identity *is* its address, and any member's address may host
    // (`specs/model/representation.md`, "member"), so a child two layers down answers to
    // five segments. The grammar already read that depth; this is the first corpus that
    // actually wears one.
    common::ensure_sdk_built();
    let (harness, into) = common::wire_sdk_harness("explain-two-layer", TWO_LAYER_PROGRAM);
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect("the two-layer program emits every layer's projection");

    // Non-vacuity on the check side of this very fixture: both layers are members the
    // gate judged, so the narrations below read against a live corpus rather than
    // agreeing with an absence.
    let (findings, ok) = common::check_harness(&harness);
    let checked = common::findings_for(&findings, "coverage.checked");
    assert!(
        checked.iter().any(|line| line.contains("page (2)"))
            && checked.iter().any(|line| line.contains("leaf (2)")),
        "both nested layers are checked members: {findings:#?}"
    );
    assert!(ok, "the two-layer corpus checks clean: {findings:#?}");

    // The middle layer at its own three-segment address …
    let middle = common::explain_in(&harness, "area:ops/page/gate");
    assert!(
        middle.contains("Member `area:ops/page/gate` (page)"),
        "the middle layer resolves at its own address: {middle}"
    );

    // … and the layer beneath it at five, the grandparent intact.
    let deep = common::explain_in(&harness, "area:ops/page/gate/leaf/home");
    assert!(
        deep.contains("Member `area:ops/page/gate/leaf/home` (leaf)"),
        "the two-layer child resolves at its composed address: {deep}"
    );
    assert!(
        deep.contains("`area:ops/page/gate` (page) contains it"),
        "and the host it resolves under is the middle layer, at its own composed \
         address — not the `area` two layers up, and not a `page:gate` with the \
         grandparent dropped: {deep}"
    );

    // The host segment is the whole of what tells the two `home`s apart: one key, two
    // sibling pages, two members.
    let sibling = common::explain_in(&harness, "area:ops/page/risk/leaf/home");
    assert!(
        sibling.contains("`area:ops/page/risk` (page) contains it"),
        "the sibling page's same-keyed child is a different member, under its own \
         host: {sibling}"
    );
    assert!(
        !sibling.contains("gate"),
        "and nothing of the other carrier leaks into it: {sibling}"
    );

    // And a host flattened to `<kind>:<name>` names nothing: the grandparent is not
    // optional decoration on the address, it is part of the identity.
    let flattened = common::explain_in(&harness, "page:gate/leaf/home");
    assert!(
        !flattened.contains("Member `page:gate/leaf/home`"),
        "a one-layer spelling of a two-layer member resolves to nothing: {flattened}"
    );
}

/// The gate's findings over `roster` once with its verifiers stripped — the baseline a
/// declared (or absent) verifier must not move.
fn verdict_without_verifiers(
    roster: &BTreeMap<String, Requirement>,
    members: &[Features],
) -> (Vec<String>, Vec<String>) {
    let render = |roster: &BTreeMap<String, Requirement>| -> Vec<String> {
        coverage::check(roster, members, &common::shipped_requirement_clauses())
            .into_iter()
            .map(|d| format!("{} {}", d.rule, d.artifact))
            .collect()
    };
    let stripped: BTreeMap<String, Requirement> = roster
        .iter()
        .map(|(name, r)| {
            (
                name.clone(),
                Requirement {
                    verifier: None,
                    ..r.clone()
                },
            )
        })
        .collect();
    (render(roster), render(&stripped))
}

#[test]
fn explain_names_a_review_held_requirements_reader() {
    let members = [feature("filler", &["reviewed-req"])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &members[..])]);
    let roster = BTreeMap::from([(
        "reviewed-req".to_string(),
        Requirement {
            verifier: Some(temper::compose::Verifier::Review {
                prose: "a maintainer reads the diff".to_string(),
            }),
            ..req("reviewed-req", true)
        },
    )]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("requirement:reviewed-req");
    assert!(
        out.contains("Held by review: \"a maintainer reads the diff\"."),
        "a review verifier narrates its reader's prose verbatim: {out}"
    );
    assert!(!out.contains("Unheld"), "{out}");

    let (declared, stripped) = verdict_without_verifiers(&roster, &members);
    assert_eq!(
        declared, stripped,
        "a review never moves the gate's verdict"
    );
}

#[test]
fn explain_names_a_requirement_with_no_verifier_as_unheld() {
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let roster = BTreeMap::from([("bare-req".to_string(), req("bare-req", false))]);

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("requirement:bare-req");
    assert!(
        out.contains("Unheld — no verifier is declared"),
        "a requirement declaring no verifier narrates as unheld: {out}"
    );
    assert!(!out.contains("Held by"), "{out}");

    // The optional requirement's unfilled advisory is the fill clause's, not unheldness.
    let unheld: Vec<String> = coverage::check(&roster, &[], &common::shipped_requirement_clauses())
        .into_iter()
        .map(|d| d.rule)
        .filter(|rule| rule != "requirement.count")
        .collect();
    assert!(
        unheld.is_empty(),
        "unheld is narration, never a finding: {unheld:?}"
    );
}

#[test]
fn explain_names_script_and_telemetry_verifiers() {
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
    let roster = BTreeMap::from([
        (
            "script-req".to_string(),
            Requirement {
                verifier: Some(temper::compose::Verifier::Script {
                    path: "tests/verify.sh".to_string(),
                }),
                ..req("script-req", false)
            },
        ),
        (
            "tap-req".to_string(),
            Requirement {
                verifier: Some(temper::compose::Verifier::Telemetry {
                    events: vec!["SkillInvoked".to_string()],
                }),
                ..req("tap-req", false)
            },
        ),
    ]);

    let script = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("requirement:script-req");
    assert!(
        script.contains("Held by script: `tests/verify.sh`."),
        "{script}"
    );
    let tap = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        ..Default::default()
    }
    .run("requirement:tap-req");
    assert!(
        tap.contains("Held by telemetry over `SkillInvoked`."),
        "{tap}"
    );
}

/// The impact strand's "reachability that dies with it" over the gate's own inputs: the
/// registration map across built-in *and* custom kinds, and liveness propagated over the
/// resolved declared references chained with the `@import` arcs — exactly what the
/// gate's `reachable` reads, driven end to end through the real binary.
mod impact_reachability_parity {
    use std::fs;

    use temper::drift::Declarations;

    use crate::common;

    #[test]
    fn explain_impact_names_a_custom_kind_member_kept_live_only_by_the_explained_member() {
        // A custom `note` kind whose only channel is a description trigger: `orphan`'s
        // blank description makes its own world edge dead, and `CLAUDE.md` (an
        // unconditionally loaded memory member) `@import`s it — the one arc carrying its
        // liveness. Removing `CLAUDE` therefore unreaches `orphan`, as the gate's
        // `reachable` would report it.
        let harness = common::scaffold("impact-custom-kind-registration");
        fs::create_dir_all(harness.join("notes")).unwrap();
        fs::write(
            harness.join("notes/orphan.md"),
            "---\ndescription: \"\"\n---\n\n# Orphan\n",
        )
        .unwrap();
        fs::write(
            harness.join("notes/standalone.md"),
            "---\ndescription: \"present\"\n---\n\n# Standalone\n",
        )
        .unwrap();
        fs::write(harness.join("CLAUDE.md"), "# Memory\n\n@notes/orphan.md\n").unwrap();
        common::write_lock(
            &harness,
            Declarations {
                kinds: vec![temper::drift::KindFactRow {
                    format: Some("yaml-frontmatter".to_string()),
                    unit_shape: Some("file".to_string()),
                    registration: vec!["description-trigger(description)".to_string()],
                    ..common::kind_facts("note", "notes", "*.md")
                }],
                ..Default::default()
            },
            Vec::new(),
        );

        let out = common::explain_in(&harness, "CLAUDE");
        assert!(
            out.contains("`orphan` (note) — its own registration is dead"),
            "the custom-kind member kept live only by `CLAUDE`'s import dies with it: {out}"
        );
        assert!(
            !out.contains("`standalone` (note)"),
            "a custom-kind member with a live channel of its own never orphans: {out}"
        );
    }

    #[test]
    fn explain_impact_names_a_member_kept_live_only_by_a_declared_edge_from_the_explained_member() {
        // `orphan` is a rule whose `paths` glob matches no file, so its own `paths-match`
        // channel is dead; `hub` (no `paths`, so unconditionally loaded) names it through a
        // declared `routes_to` reference — no `@import` anywhere. The gate's `reachable`
        // holds `orphan` live through that resolved edge, so removing `hub` unreaches it.
        let harness = common::scaffold("impact-declared-edge-carrier");
        let rules = harness.join(".claude/rules");
        fs::create_dir_all(&rules).unwrap();
        fs::write(
            rules.join("hub.md"),
            "---\nroutes_to:\n  - orphan\n---\n\n# Hub\n",
        )
        .unwrap();
        fs::write(
            rules.join("orphan.md"),
            "---\npaths:\n  - \"nowhere/**/*.never\"\n---\n\n# Orphan\n",
        )
        .unwrap();
        common::write_lock(
            &harness,
            Declarations {
                assembly: vec![common::edge("rule", "routes_to", "rule")],
                ..Default::default()
            },
            Vec::new(),
        );

        let out = common::explain_in(&harness, "hub");
        assert!(
            out.contains("points at `orphan`"),
            "the declared edge resolves, so the fixture exercises it: {out}"
        );
        assert!(
            out.contains("`orphan` (rule) — its own registration is dead"),
            "the member kept live only by `hub`'s declared edge dies with it: {out}"
        );
    }
}

// ---------------------------------------------------------------------------
// Checking never needs Node — the read verbs over an emitted harness.
// ---------------------------------------------------------------------------

/// A real SDK program the node-free read runs below emit once: a rule and a skill,
/// enough for a lock carrying member rows, the module closure, and the typecheck.
const NODELESS_PROGRAM: &str = r#"
import { harness, text } from "@dtmd/temper";
import { rule, skill } from "@dtmd/temper/claude-code";

const program = harness({
  members: [
    rule({
      name: "rust",
      paths: ["src/**/*.rs"],
      prose: text`
        # Rust conventions

        Errors via miette/thiserror.
      `,
    }),
    skill({
      name: "coordinate",
      description: "Use when coordinating agents across axes.",
      prose: text`
        # Coordinate

        Drive the team.
      `,
    }),
  ],
});

export default program;
"#;

/// Running the program is the author's act (`emit`, with Node); reading what it
/// emitted is not. The harness is emitted through the real seam, then `check` and
/// `explain` run with `PATH` pointing at an empty directory — no `node`, no `npm`,
/// no `tsc` resolvable — and must read the committed lock and projections exactly as
/// they do with the full `PATH`.
#[test]
fn check_and_explain_run_over_an_emitted_harness_with_node_absent_from_the_path() {
    let (harness, into) = common::wire_sdk_harness("nodeless-read", NODELESS_PROGRAM);
    drift::emit_program(&into, temper::drift::EmitOptions::default()).unwrap();

    let empty_path = common::tmpdir("nodeless-path");
    assert_eq!(
        std::fs::read_dir(&empty_path).unwrap().count(),
        0,
        "the stand-in PATH must resolve nothing"
    );

    let with_node = common::check_in(&harness, &[], Some("github"));
    let without_node = common::check_in_on_path(&harness, &[], Some("github"), Some(&empty_path));
    assert!(
        with_node.ok,
        "the freshly emitted harness checks green:\n{}",
        with_node.output
    );
    assert!(
        without_node.ok,
        "check passes with node absent from the PATH:\n{}",
        without_node.output
    );
    assert_eq!(
        without_node.output, with_node.output,
        "check reads the same verdict with or without node on the PATH"
    );

    for (target, header) in [
        ("coordinate", "Member `coordinate` (skill)"),
        ("rule:rust", "Member `rust` (rule)"),
    ] {
        let with_node = common::explain_in(&harness, target);
        let without_node = common::explain_in_on_path(&harness, target, Some(&empty_path));
        assert!(
            with_node.contains(header),
            "explain `{target}` narrates the member:\n{with_node}"
        );
        assert_eq!(
            without_node, with_node,
            "explain `{target}` reads the same with or without node on the PATH"
        );
    }
}

// ---------------------------------------------------------------------------
// A read verb never gates.
// ---------------------------------------------------------------------------

/// `explain` narrates; it never judges. Over a harness `check` refuses with an
/// error-severity finding, `explain` still reads the failing member and exits zero —
/// the finding is the gate's verdict, never the read verb's.
#[test]
fn explain_exits_zero_over_a_harness_with_an_error_severity_finding() {
    let harness = common::tmpdir("explain-never-gates");
    common::write_skill(
        &harness,
        "coordinate",
        "---\nname: coordinate\n---\n\n# Coordinate\n\nDrive the team.\n",
    );

    let (findings, ok) = common::check_harness(&harness);
    assert!(!ok, "the fixture fails the gate: {findings:?}");
    let errors = common::findings_for(&findings, "skill.required.description");
    assert!(
        errors.iter().any(|line| line.starts_with("::error")),
        "the gate's refusal is an error-severity finding: {findings:?}"
    );

    let (exit_ok, narration) = common::explain_run_in(&harness, "coordinate", None);
    assert!(
        narration.contains("Member `coordinate` (skill)"),
        "explain reads the member the gate refuses:\n{narration}"
    );
    assert!(
        exit_ok,
        "explain exits zero whatever the gate's verdict:\n{narration}"
    );
}

/// Every verb but `emit` reads the lock and never writes it — a drifted member included,
/// since a reader that "repaired" drift in place would be a second lock producer.
#[test]
fn check_guard_and_explain_leave_the_lock_byte_identical() {
    let root = common::tmpdir("read-verbs-lock-untouched");
    let clean = "# Clean\n\nA projected rule.\n";
    let clean_hash = common::sha256_hex(clean.as_bytes());
    common::write_sibling(&root, ".claude/rules/clean.md", clean);
    common::write_sibling(
        &root,
        ".claude/rules/drifted.md",
        "# Drifted\n\nHand-edited.\n",
    );
    common::GuardLock::declaring("block")
        .member(
            "rule",
            "clean",
            ".claude/rules/clean.md",
            &clean_hash,
            &clean_hash,
        )
        .member("rule", "drifted", ".claude/rules/drifted.md", "abc", "abc")
        .write(&root);
    let lock = root.join(temper::WORKSPACE_DIR).join(temper::LOCK_FILENAME);
    let before = std::fs::read(&lock).unwrap();
    let unchanged = |verb: &str| {
        assert_eq!(
            std::fs::read(&lock).unwrap(),
            before,
            "`{verb}` must leave the lock byte identical — emit is its sole producer"
        );
    };

    common::check_in(&root, &[], None);
    unchanged("check");
    common::check_harness_in(&root, None);
    unchanged("check --harness");

    for (path, code) in [
        (".claude/rules/clean.md", 2),
        (".claude/rules/drifted.md", 2),
        ("README.md", 0),
    ] {
        let (exit, output) = common::run_guard(&root, &common::guard_write_payload(path));
        assert_eq!(
            exit,
            Some(code),
            "guard read the lock's `block` mode: {output}"
        );
        unchanged("guard");
    }
    common::run_guard(
        &root,
        &common::guard_edit_payload(".claude/rules/drifted.md", "Hand", "Re"),
    );
    unchanged("guard (edit)");

    for target in ["clean", "rule:drifted", "absent"] {
        common::explain_in(&root, target);
        unchanged("explain");
    }
}

/// A program minting a requirement subkind, `decision`, with its own `tell` field, and
/// declaring one member of it that a rule fills.
const DECISION_REQUIREMENT_PROGRAM: &str = r#"
import { extend, harness, requirement, text } from "@dtmd/temper";
import type { RequirementFields } from "@dtmd/temper";
import { rule } from "@dtmd/temper/claude-code";

interface Decision extends RequirementFields {
  readonly tell?: string;
}
const decision = extend<RequirementFields, Decision>(requirement, { name: "decision" });

const program = harness({
  members: [
    decision({ name: "pinned-toolchain", prose: text`The toolchain is pinned.`, tell: "a bumped compiler" }),
    rule({ name: "toolchain", prose: text`Pin the toolchain.`, satisfies: ["pinned-toolchain"] }),
  ],
});

export default program;
"#;

#[test]
fn a_requirement_subkinds_field_reaches_explain_as_a_leaf() {
    let (harness, into) =
        common::wire_sdk_harness("explain-requirement-leaf", DECISION_REQUIREMENT_PROGRAM);
    drift::emit_program(&into, drift::EmitOptions::default()).unwrap();

    // The requirement's own read names its kind, its address, and its leaf.
    let narration = common::explain_in(&harness, "pinned-toolchain");
    assert!(
        narration.contains("Requirement `pinned-toolchain`")
            && narration
                .contains("A member of kind `decision`, at `root/decision/pinned-toolchain`")
            && narration.contains("`root/decision/pinned-toolchain/tell` — \"a bumped compiler\""),
        "the requirement's narration carries its subkind leaf, got:\n{narration}"
    );

    // The leaf address resolves at leaf grain, under the root host.
    let leaf = common::explain_in(&harness, "root/decision/pinned-toolchain/tell");
    assert!(
        leaf.contains("Leaf `root/decision/pinned-toolchain/tell`")
            && leaf.contains("Authored value: \"a bumped compiler\""),
        "the subkind's field reads as a leaf, got:\n{leaf}"
    );
}

#[test]
fn explain_on_a_member_states_what_loads_it_and_when() {
    // One harness carrying a skill, a path-scoped rule and a memory file behind an open
    // absence gate: each names the channel its kind registers, the moment that channel
    // loads it, and its rendered size in characters.
    let harness = common::scaffold("explain-load-and-moment");
    common::write_skill(&harness, "demo", &common::clean_skill("demo"));
    common::write_sibling(
        &harness,
        ".claude/rules/style.md",
        &common::scoped_rule(Some("src/**/*.rs")),
    );
    common::write_sibling(&harness, "src/lib.rs", "fn main() {}\n");
    common::write_sibling(&harness, "AGENTS.md", "# Notes\n");

    let skill = common::explain_in(&harness, "demo");
    assert!(
        skill.contains("`demo` (skill) — what loads it, when, and what it costs"),
        "the skill carries the load strand: {skill}"
    );
    assert!(
        skill.contains("`user-invoked`: its body loads when it is invoked by name."),
        "the skill names its by-name channel: {skill}"
    );
    assert!(
        skill.contains(
            "`description-trigger(description)`: its `description` is listed from session start"
        ),
        "the skill names its listing channel and moment: {skill}"
    );

    let rule = common::explain_in(&harness, "style");
    assert!(
        rule.contains(
            "`paths-match(paths)`: loaded when Claude reads a file matching `src/**/*.rs`."
        ),
        "the path-scoped rule names its channel and the reads that load it: {rule}"
    );
    assert!(
        rule.contains("its rendered body costs about"),
        "the rule states its cost: {rule}"
    );

    let memory = common::explain_in(&harness, "AGENTS");
    assert!(
        memory.contains("`on-read-beneath`: loaded at launch, while its absence gate is open."),
        "the memory file names its channel and launch moment: {memory}"
    );
    assert!(
        memory.contains("Its launch absence gate is open"),
        "a gated document states its gate is open: {memory}"
    );
    assert!(
        memory.contains("its rendered body costs about 8 characters of context"),
        "the memory file states its rendered size in characters: {memory}"
    );

    // Shut the gate: the same member now states which document shut it.
    common::write_sibling(&harness, "CLAUDE.md", "# Claude\n");
    let shut = common::explain_in(&harness, "AGENTS");
    assert!(
        shut.contains("Its launch gate is shut: `CLAUDE.md` sits in the working directory"),
        "a shut gate names its closer: {shut}"
    );
}

#[test]
fn explain_states_a_subdirectory_memory_loads_on_a_read_beneath_its_directory() {
    // The memory kind's `on-read-beneath` channel reads the load moment off placement:
    // the root's `CLAUDE.md` at launch, a subdirectory's — at either documented
    // location — on the first read beneath its directory.
    let harness = common::scaffold("explain-subdirectory-memory");
    common::write_sibling(&harness, "CLAUDE.md", "# Root\n");
    common::write_sibling(&harness, "apps/web/CLAUDE.md", "# Web\n");
    common::write_sibling(&harness, "apps/api/.claude/CLAUDE.md", "# Api\n");

    let root = common::explain_in(&harness, "CLAUDE");
    assert!(
        root.contains("`on-read-beneath`: loaded at launch"),
        "the root memory loads at launch: {root}"
    );

    let web = common::explain_in(&harness, "apps:web:CLAUDE");
    assert!(
        web.contains(
            "`on-read-beneath`: loaded on demand, the first time Claude reads a file beneath `apps/web/`."
        ),
        "a subdirectory memory loads on a read beneath its directory: {web}"
    );
    assert!(
        !web.contains("loaded at launch"),
        "a subdirectory memory never claims a launch load: {web}"
    );

    let api = common::explain_in(&harness, "apps:api:.claude:CLAUDE");
    assert!(
        api.contains("the first time Claude reads a file beneath `apps/api/`."),
        "a `.claude/` placement folds into the directory holding it: {api}"
    );
}

#[test]
fn explain_states_a_nested_rule_without_paths_loads_on_a_read_beneath_its_directory() {
    // A subdirectory's own `.claude/rules/` registers on a read beneath that
    // subdirectory, as its memory does; a root rule without `paths` loads at launch.
    let harness = common::scaffold("explain-nested-rule");
    common::write_sibling(&harness, ".claude/rules/root.md", "# Root\n");
    common::write_sibling(&harness, "apps/web/.claude/rules/x.md", "# Web\n");
    common::write_sibling(
        &harness,
        "apps/web/.claude/rules/scoped.md",
        "---\npaths: [\"apps/web/src/**\"]\n---\n# Scoped\n",
    );
    common::write_sibling(&harness, "apps/web/src/main.ts", "");

    let root = common::explain_in(&harness, "root");
    assert!(
        root.contains("`on-read-beneath`: loaded at launch"),
        "a root rule without `paths` loads at launch: {root}"
    );

    let web = common::explain_in(&harness, "apps:web:x");
    assert!(
        web.contains(
            "`on-read-beneath`: loaded on demand, the first time Claude reads a file beneath `apps/web/`."
        ),
        "a nested rule loads on a read beneath its directory: {web}"
    );
    assert!(
        !web.contains("so it loads at launch")
            && !web.contains("`on-read-beneath`: loaded at launch"),
        "a nested rule never claims a launch load: {web}"
    );

    let scoped = common::explain_in(&harness, "apps:web:scoped");
    assert!(
        scoped.contains(
            "`on-read-beneath`: registered on demand, the first time Claude reads a file beneath `apps/web/`; its `paths` hold the load until a match."
        ),
        "a nested scoped rule registers beneath its directory and loads on a match: {scoped}"
    );
}

#[test]
fn explain_states_a_skill_with_paths_joins_the_listing_on_a_read_of_a_match() {
    // A skill's own `paths` register its listing, not its body: the read of a match
    // joins it to the listing, and until then its description is not listed.
    let harness = common::scaffold("explain-paths-listed-skill");
    common::write_skill(
        &harness,
        "scoped",
        "---\nname: scoped\ndescription: Use when editing the web app.\npaths:\n  - apps/web/**\n---\n# scoped\n\nBody.\n",
    );
    common::write_sibling(&harness, "apps/web/index.ts", "export {};\n");
    common::write_skill(&harness, "open", &common::clean_skill("open"));

    let scoped = common::explain_in(&harness, "scoped");
    assert!(
        scoped.contains(
            "`paths-listing(paths)`: it joins the listing when Claude reads a file matching `apps/web/**`"
        ),
        "a paths-bearing skill lists on a read of a match: {scoped}"
    );
    assert!(
        scoped.contains(
            "`description-trigger(description)`: its `description` is listed once its `paths` open"
        ),
        "its description channel defers to the paths listing: {scoped}"
    );

    let open = common::explain_in(&harness, "open");
    assert!(
        open.contains(
            "`paths-listing(paths)`: it declares no `paths`, so it is listed from session start."
        ),
        "a skill without paths is listed from session start: {open}"
    );
}

/// A scaffold carrying the nested skill `apps/web/.claude/skills/deploy/` whose `paths`
/// are `globs`, a file beneath `apps/web/`, and a root skill scoped to `src/**/*.rs`.
fn nested_skill_harness(name: &str, globs: &str) -> std::path::PathBuf {
    let harness = common::scaffold(name);
    common::write_sibling(
        &harness,
        "apps/web/.claude/skills/deploy/SKILL.md",
        &format!(
            "---\nname: deploy\ndescription: Use when deploying the web app.\npaths:\n  - {globs}\n---\n# deploy\n\nBody.\n"
        ),
    );
    common::write_sibling(&harness, "apps/web/src/x.rs", "");
    common::write_skill(
        &harness,
        "rooted",
        "---\nname: rooted\ndescription: Use when editing Rust.\npaths:\n  - src/**/*.rs\n---\n# rooted\n\nBody.\n",
    );
    harness
}

#[test]
fn explain_narrates_a_nested_skills_listing_as_opening_on_a_read_beneath_its_subdirectory_whatever_its_paths_say()
 {
    for (name, globs) in [
        ("explain-nested-skill-rs", "src/**/*.rs"),
        ("explain-nested-skill-zzz", "zzz/**"),
    ] {
        let harness = nested_skill_harness(name, globs);
        let nested = common::explain_in(&harness, "apps:web:deploy");
        assert!(
            nested.contains(
                "`paths-listing(paths)`: it joins the listing when Claude reads a file beneath `apps/web/`, whatever its `paths` say"
            ),
            "a nested skill lists on a read beneath its subdirectory ({globs}): {nested}"
        );
        assert!(
            nested.contains(
                "`description-trigger(description)`: its `description` is listed once Claude reads a file beneath `apps/web/`"
            ),
            "its description channel names the subdirectory ({globs}): {nested}"
        );
        assert!(
            !nested.contains(&format!("`{globs}`")),
            "a nested skill's listing never names its globs ({globs}): {nested}"
        );

        // A root skill's listing still opens on its globs, from the root.
        let rooted = common::explain_in(&harness, "rooted");
        assert!(
            rooted.contains(
                "`paths-listing(paths)`: dead — its `paths` globs match no file in the repository"
            ),
            "a root skill's globs still judge its listing from the root: {rooted}"
        );
    }
}

#[test]
fn explain_never_reports_a_nested_skills_paths_listing_channel_dead_when_its_globs_match_no_file() {
    let harness = nested_skill_harness("explain-nested-skill-never-dead", "zzz/**");
    assert!(
        !harness.join("zzz").exists() && harness.join("apps/web/src/x.rs").is_file(),
        "the nested skill's globs match no file, and a file sits beneath its subdirectory"
    );
    let nested = common::explain_in(&harness, "apps:web:deploy");
    assert!(
        nested.contains("`paths-listing(paths)`:"),
        "the nested skill's listing channel is narrated: {nested}"
    );
    assert!(
        !nested.contains("dead"),
        "a nested skill's listing is never dead by its globs: {nested}"
    );
}

#[test]
fn explain_on_a_model_invocable_skill_states_its_listing_cost_in_characters() {
    // The listing entry is the skill contract's own `listing` clause measure: the
    // `description` + `when_to_use` characters, cut at the per-entry cap. A skill
    // withheld by `disable-model-invocation: true` is not listed, and says so.
    let harness = common::scaffold("explain-listing-cost");
    let description = "Use when listing is the task at hand.";
    common::write_skill(
        &harness,
        "listed",
        &format!(
            "---\nname: listed\ndescription: {description}\nwhen_to_use: Now.\n---\n# listed\n\nBody.\n"
        ),
    );
    common::write_skill(
        &harness,
        "quiet",
        "---\nname: quiet\ndescription: Use when quiet is the task.\ndisable-model-invocation: true\n---\n# quiet\n\nBody.\n",
    );

    let listed = common::explain_in(&harness, "listed");
    let chars = description.chars().count() + "Now.".chars().count();
    assert!(
        listed.contains(&format!(
            "Its listing entry costs {chars} characters on every request (`description` + `when_to_use`"
        )),
        "a model-invocable skill states its listing cost in characters: {listed}"
    );

    let quiet = common::explain_in(&harness, "quiet");
    assert!(
        quiet.contains("withheld from the listing (`disable-model-invocation: true`)"),
        "a withheld skill states it costs no listing characters: {quiet}"
    );
    assert!(
        quiet.contains("withheld — its `disable-model-invocation` is `true`"),
        "and its description channel reads as withheld: {quiet}"
    );
}

#[test]
fn explain_states_how_a_permission_path_pattern_resolves() {
    // Each `Read`/`Edit` path pattern in a settings member's permission lists reads with
    // the anchor it resolves at — one rule per pattern shape — and nothing judges it.
    let harness = common::scaffold("explain-permission-path-anchors");
    common::write_sibling(
        &harness,
        ".claude/settings.json",
        r#"{
  "permissions": {
    "allow": ["Edit(/src/**)", "Bash(cargo build:*)"],
    "ask": ["Read(./notes/*.md)"],
    "deny": ["Read(//etc/secrets/**)", "Read(~/.ssh/**)"]
  }
}
"#,
    );

    let (green, narration) = common::explain_run_in(&harness, "settings", None);
    assert!(green, "explain stays a read: {narration}");
    for line in [
        "`permissions.allow` rule `Edit(/src/**)`: `Edit` path pattern `/src/**` anchors at the settings source — for project and local settings, the session's primary working directory, not the filesystem root, so it matches `<primary working directory>/src/**`.",
        "`permissions.ask` rule `Read(./notes/*.md)`: `Read` path pattern `./notes/*.md` anchors at the current directory, so it matches `<cwd>/notes/*.md`.",
        "`permissions.deny` rule `Read(//etc/secrets/**)`: `Read` path pattern `//etc/secrets/**` anchors at the filesystem root, so it matches `/etc/secrets/**`.",
        "`permissions.deny` rule `Read(~/.ssh/**)`: `Read` path pattern `~/.ssh/**` anchors at your home directory, so it matches `~/.ssh/**`.",
    ] {
        assert!(
            narration.contains(line),
            "the settings member states the rule's anchor `{line}`, got:\n{narration}"
        );
    }
    assert!(
        !narration.contains("Bash(cargo build:*)`:"),
        "a rule with no path pattern resolves nothing: {narration}"
    );
}

#[test]
fn explain_names_an_agent_that_shares_a_built_in_agents_name() {
    // An agent named `Explore` overrides the built-in, and `explain` says so; an agent
    // with its own name carries no such line. Neither is a finding.
    let harness = common::scaffold("explain-built-in-agent-name");
    common::write_sibling(
        &harness,
        ".claude/agents/Explore.md",
        "---\nname: Explore\ndescription: Use when exploring the codebase cheaply.\nmodel: haiku\n---\nExplore the codebase.\n",
    );
    common::write_sibling(
        &harness,
        ".claude/agents/reviewer.md",
        "---\nname: reviewer\ndescription: Use when reviewing a change.\n---\nReview the change.\n",
    );

    let explore = common::explain_in(&harness, "Explore");
    assert!(
        explore.contains(
            "Its `name` `Explore` is a built-in agent's name: as a user or project subagent it overrides the built-in `Explore` agent."
        ),
        "the agent named `Explore` states it overrides the built-in, got:\n{explore}"
    );
    let reviewer = common::explain_in(&harness, "reviewer");
    assert!(
        !reviewer.contains("built-in agent's name"),
        "an agent with its own name shares no built-in's: {reviewer}"
    );
}

#[test]
fn explain_reads_another_engines_divergent_built_in_row_as_the_embedded_built_in() {
    // The lock snapshots the built-in `memory` row with a registration the embedded
    // built-in does not carry, and authored guidance riding it, under another engine's
    // stamp: the row is stale, so `explain` narrates the embedded built-in, as `check`
    // judges it, and the snapshot's guidance never reaches the narration.
    let root = stale_builtin_memory_lock();
    let narration = common::explain_in(&root, "memory");
    assert!(
        narration.contains("Kind `memory`"),
        "the stale lock's `memory` is narrated at all, got:\n{narration}"
    );
    assert!(
        !narration.contains("Snapshot guidance another engine wrote."),
        "another engine's built-in row is stale and never overlays the embedded built-in, got:\n{narration}"
    );
}

#[test]
fn explain_narrates_a_stale_built_in_rows_kind_with_the_embedded_guidance() {
    let root = stale_builtin_memory_lock();
    let embedded = common::explain_in(&common::tmpdir("explain-embedded-memory"), "memory");
    let narration = common::explain_in(&root, "memory");
    // Explain narrates a kind's guidance as its `‣` line.
    let guidance_line = |text: &str| {
        text.lines()
            .find(|line| line.trim_start().starts_with('‣'))
            .map(str::to_owned)
    };
    let embedded_guidance = guidance_line(&embedded);
    assert!(
        embedded_guidance.is_some(),
        "the embedded `memory` narrates a guidance line to compare against, got:\n{embedded}"
    );
    assert_eq!(
        guidance_line(&narration),
        embedded_guidance,
        "the stale lock's `memory` narrates the embedded built-in's guidance, got:\n{narration}"
    );
}

/// A harness whose lock snapshots the built-in `memory` row — a registration the
/// embedded built-in does not carry, and authored guidance — under another engine's stamp.
fn stale_builtin_memory_lock() -> std::path::PathBuf {
    let root = common::tmpdir("explain-stale-builtin-row");
    std::fs::write(root.join("CLAUDE.md"), "# Project\n\nBuild with cargo.\n").unwrap();
    common::write_lock(
        &root,
        drift::Declarations {
            kinds: vec![drift::KindFactRow {
                unit_shape: Some("file".to_string()),
                registration: vec!["user-invoked".to_string()],
                guidance: Some("Snapshot guidance another engine wrote.".to_string()),
                ..common::kind_facts("memory", ".", "**/CLAUDE.md")
            }],
            ..drift::Declarations::default()
        },
        Vec::new(),
    );
    common::restamp_lock(&root, common::ANOTHER_ENGINE);
    root
}

/// The field strand for the project's `CLAUDE` memory over a log holding one in-tree
/// load of its `CLAUDE.md` beside one user-scope `~/.claude/CLAUDE.md` load — the same
/// basename, so a stem fold by basename would join both.
fn claude_field_strand_beside_a_user_scope_load() -> String {
    let memories = [feature("CLAUDE", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("memory", &memories[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();
    let readout = tap_readout(&[
        common::tap_record(
            TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            "CLAUDE.md",
        ),
        common::tap_record(
            TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            "/home/someone/.claude/CLAUDE.md",
        ),
    ]);
    let path_to_id = BTreeMap::from([("CLAUDE.md".to_string(), "CLAUDE".to_string())]);
    common::Explain {
        roster: &roster,
        by_kind: &by_kind,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        path_to_id: &path_to_id,
        ..Default::default()
    }
    .run("CLAUDE")
}

#[test]
fn an_instructions_loaded_record_outside_the_project_root_joins_no_member() {
    let out = claude_field_strand_beside_a_user_scope_load();
    assert!(
        out.contains("`InstructionsLoaded` — 1 of 1"),
        "only the in-tree load enters the count and the denominator: {out}"
    );
}

#[test]
fn the_field_strand_counts_loads_outside_the_project_root_in_one_line() {
    let out = claude_field_strand_beside_a_user_scope_load();
    let lines: Vec<&str> = out
        .lines()
        .filter(|line| line.contains("outside the project root"))
        .collect();
    assert_eq!(
        lines,
        [
            "Outside the project: 1 `InstructionsLoaded` record naming a path outside the \
             project root — a scope temper does not read, joined to no member."
        ],
        "the off-root load is counted in one line: {out}"
    );
}

/// The field strand for `member`, declared to load at `moment`, over `records` written
/// through the real tap writer — the project `CLAUDE.md` memory and the `rust` rule
/// joined by the lock's path-to-id map, as a represented harness's lock carries them.
fn judged_field_strand(member: &str, moment: LoadMoment, records: &[TapRecord]) -> String {
    let condition = LoadCondition {
        moment,
        globs: Vec::new(),
        home: String::new(),
        kind: "rule".to_string(),
        cite: None,
    };
    field_strand_under(member, condition, records)
}

/// [`judged_field_strand`] for `member` declared under the whole `condition`.
fn field_strand_under(member: &str, condition: LoadCondition, records: &[TapRecord]) -> String {
    let memories = [feature("CLAUDE", &[])];
    let rules = [feature("rust", &[])];
    let by_kind: BTreeMap<&str, &[Features]> =
        BTreeMap::from([("memory", &memories[..]), ("rule", &rules[..])]);
    let readout = tap_readout(records);
    let path_to_id = BTreeMap::from([
        ("CLAUDE.md".to_string(), "CLAUDE".to_string()),
        (".claude/rules/rust.md".to_string(), "rust".to_string()),
    ]);
    let load_conditions = BTreeMap::from([(member.to_string(), condition)]);
    common::Explain {
        by_kind: &by_kind,
        tap_records: &readout.records,
        tap_older_version: readout.older_version,
        path_to_id: &path_to_id,
        load_conditions: &load_conditions,
        ..Default::default()
    }
    .run(member)
}

#[test]
fn a_launch_member_missing_from_a_session_whose_record_opens_with_a_launch_load_is_a_load_finding()
{
    let out = judged_field_strand(
        "CLAUDE",
        LoadMoment::Launch,
        &[
            common::load_record("s1", "CLAUDE.md", "session_start", None),
            common::load_record("s2", ".claude/rules/rust.md", "session_start", None),
        ],
    );
    assert!(
        out.contains(
            "judged in the 2 sessions whose record opens with a launch load — loaded in 1 of 2"
        ),
        "both live sessions are judged: {out}"
    );
    assert!(
        out.contains("• finding — session `s2` opened with a launch load but never loaded it."),
        "the live session missing the launch load is a finding: {out}"
    );
    assert!(
        !out.contains("session `s1`"),
        "the loading session conforms: {out}"
    );
}

#[test]
fn a_launch_member_loaded_in_every_session_whose_record_opens_with_a_launch_load_conforms() {
    let out = judged_field_strand(
        "CLAUDE",
        LoadMoment::Launch,
        &[
            common::load_record("s1", "CLAUDE.md", "session_start", None),
            common::load_record("s2", ".claude/rules/rust.md", "session_start", None),
            common::load_record("s2", "CLAUDE.md", "session_start", None),
        ],
    );
    assert!(
        out.contains("• conforms — every live session loaded it."),
        "{out}"
    );
    assert!(
        !out.contains("finding"),
        "no session misses the load: {out}"
    );
}

#[test]
fn a_session_whose_record_opens_with_no_launch_load_judges_no_launch_member() {
    // `s2` opens on a skill invocation, so the record cannot prove the tap was live for
    // its launch: its never loading `CLAUDE` is no finding.
    let out = judged_field_strand(
        "CLAUDE",
        LoadMoment::Launch,
        &[
            common::load_record("s1", "CLAUDE.md", "session_start", None),
            TapRecord {
                session: "s2".to_string(),
                ..common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "deploy")
            },
            common::load_record("s2", ".claude/rules/rust.md", "session_start", None),
        ],
    );
    assert!(
        out.contains(
            "judged in the 1 session whose record opens with a launch load — loaded in 1 of 1"
        ),
        "only the live session is judged: {out}"
    );
    assert!(!out.contains("finding"), "{out}");

    let unjudged = judged_field_strand(
        "CLAUDE",
        LoadMoment::Launch,
        &[common::load_record(
            "s1",
            ".claude/rules/rust.md",
            "path_glob_match",
            Some("src/lib.rs"),
        )],
    );
    assert!(
        unjudged.contains("no session's record opens with a launch load")
            && unjudged.contains("launch load is unjudged"),
        "with no live session, the launch member is unjudged: {unjudged}"
    );
    assert!(!unjudged.contains("finding"), "{unjudged}");
}

/// A launch member's field strand over a log mixing two sessions whose launch loads all
/// lie at user scope with one in-project session that loads it.
fn launch_strand_beside_off_tree_only_sessions() -> String {
    judged_field_strand(
        "CLAUDE",
        LoadMoment::Launch,
        &[
            common::load_record(
                "s1",
                "/home/someone/.claude/CLAUDE.md",
                "session_start",
                None,
            ),
            common::load_record("s1", "CLAUDE.md", "session_start", None),
            common::load_record(
                "s2",
                "/home/someone/.claude/CLAUDE.md",
                "session_start",
                None,
            ),
            common::load_record("s3", "../elsewhere/CLAUDE.md", "session_start", None),
        ],
    )
}

#[test]
fn a_session_whose_launch_loads_all_lie_outside_the_project_root_leaves_the_launch_denominator() {
    let out = launch_strand_beside_off_tree_only_sessions();
    assert!(
        out.contains(
            "judged in the 1 session whose record opens with a launch load — loaded in 1 of 1"
        ),
        "only the in-project session is judged: {out}"
    );
    assert!(!out.contains("finding"), "{out}");
}

#[test]
fn launch_conformance_counts_the_sessions_whose_launch_loads_lie_outside_the_project_root_in_one_line()
 {
    let out = launch_strand_beside_off_tree_only_sessions();
    let lines: Vec<&str> = out
        .lines()
        .filter(|line| line.contains("session") && line.contains("outside the project root"))
        .collect();
    assert_eq!(
        lines,
        [
            "  Outside the project: 2 sessions whose launch loads all lie outside the project \
             root — no proof the tap was live in this project, so left out of the judgment."
        ],
        "the off-tree-only sessions are counted once: {out}"
    );
}

#[test]
fn a_session_with_an_in_project_launch_load_that_never_loads_the_launch_member_is_a_finding() {
    let out = judged_field_strand(
        "CLAUDE",
        LoadMoment::Launch,
        &[
            common::load_record(
                "s1",
                "/home/someone/.claude/CLAUDE.md",
                "session_start",
                None,
            ),
            common::load_record("s1", ".claude/rules/rust.md", "session_start", None),
        ],
    );
    assert!(
        out.contains("• finding — session `s1` opened with a launch load but never loaded it."),
        "an in-project launch load proves the session live: {out}"
    );
    assert!(!out.contains("whose launch loads all lie"), "{out}");
}

#[test]
fn an_on_demand_member_whose_record_shows_no_trigger_reads_as_unexercised_never_failing() {
    let out = judged_field_strand(
        "rust",
        LoadMoment::OnDemand,
        &[common::load_record(
            "s1",
            "CLAUDE.md",
            "session_start",
            None,
        )],
    );
    assert!(
        out.contains("declared to load on demand; no record shows its trigger, so it is unexercised — never a failure."),
        "{out}"
    );
    assert!(
        !out.contains("finding"),
        "an unexercised member never fails: {out}"
    );
}

#[test]
fn an_on_demand_members_load_reports_its_trigger_path_as_coverage() {
    let out = judged_field_strand(
        "rust",
        LoadMoment::OnDemand,
        &[
            common::load_record("s1", "CLAUDE.md", "session_start", None),
            common::load_record(
                "s1",
                ".claude/rules/rust.md",
                "path_glob_match",
                Some("src/lib.rs"),
            ),
            common::load_record(
                "s2",
                ".claude/rules/rust.md",
                "path_glob_match",
                Some("src/lib.rs"),
            ),
            common::load_record(
                "s2",
                ".claude/rules/rust.md",
                "path_glob_match",
                Some("src/main.rs"),
            ),
        ],
    );
    assert!(out.contains("coverage:"), "{out}");
    assert!(
        out.contains("• triggered by a read of `src/lib.rs` — 2 loads"),
        "each trigger path is reported with its loads: {out}"
    );
    assert!(
        out.contains("• triggered by a read of `src/main.rs` — 1 load"),
        "{out}"
    );
    assert!(!out.contains("finding"), "{out}");
}

#[test]
fn a_tap_log_naming_a_missing_launch_load_leaves_the_check_verdict_unchanged() {
    let root = common::tmpdir("field-strand-check-hermetic");
    std::fs::write(root.join("CLAUDE.md"), "# Project\n\nBuild with cargo.\n").unwrap();
    common::write_lock(&root, drift::Declarations::default(), Vec::new());
    let before = common::check_harness_in(&root, None);

    // A live session that never loads the project memory: `explain` judges the miss.
    let workspace = root.join(temper::WORKSPACE_DIR);
    for record in [
        common::load_record(
            "s1",
            "/home/someone/.claude/CLAUDE.md",
            "session_start",
            None,
        ),
        common::load_record("s1", ".claude/rules/style.md", "session_start", None),
        common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "Bash"),
    ] {
        tap::append(
            &workspace,
            &TapRecord {
                session: "s1".to_string(),
                ..record
            },
        )
        .unwrap();
    }
    let narration = common::explain_in(&root, "CLAUDE");
    assert!(
        narration.contains("finding — session `s1` opened with a launch load but never loaded it."),
        "the log does name a missing launch load: {narration}"
    );

    let after = common::check_harness_in(&root, None);
    assert_eq!(
        (after.ok, &after.output),
        (before.ok, &before.output),
        "check's verdict ignores the tap log"
    );
}

/// `explain`'s narration of the nested rule `apps/web/.claude/rules/x.md`, scoped to
/// `src/**/*.rs`, over one tapped load of it on a read of `trigger`.
fn nested_rule_loaded_on(label: &str, trigger: &str) -> String {
    let root = common::tmpdir(label);
    std::fs::create_dir_all(root.join("apps/web/src")).unwrap();
    std::fs::write(root.join("apps/web/src/x.rs"), "").unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/x.rs"), "").unwrap();
    // Emitted, so the lock's path-to-id row joins the tapped path to the nested id.
    common::write_lock(
        &root,
        drift::Declarations {
            kinds: vec![common::builtin_kind_row("rule")],
            ..Default::default()
        },
        vec![drift::PayloadMember {
            location: Some("apps/web/.claude/rules/x.md".to_string()),
            ..common::rule_member("apps:web:x", Some(&["src/**/*.rs"]), "Use cargo.\n")
        }],
    );
    assert!(root.join("apps/web/.claude/rules/x.md").is_file());
    tap::append(
        &root.join(temper::WORKSPACE_DIR),
        &common::load_record(
            "s1",
            "apps/web/.claude/rules/x.md",
            "path_glob_match",
            Some(trigger),
        ),
    )
    .unwrap();
    let narration = common::explain_in(&root, "apps:web:x");
    assert!(
        narration.contains("triggered by a read of"),
        "the nested rule's load is judged: {narration}"
    );
    narration
}

#[test]
fn a_nested_rule_loaded_on_a_read_beneath_its_subdirectory_that_its_globs_match_from_there_reports_no_provider_face_disagreement()
 {
    let narration = nested_rule_loaded_on("provider-face-nested-rule-beneath", "apps/web/src/x.rs");
    assert!(!narration.contains("Provider face"), "{narration}");
}

#[test]
fn a_nested_rule_loaded_on_a_root_read_its_globs_name_root_relative_reports_a_provider_face_disagreement()
 {
    let narration = nested_rule_loaded_on("provider-face-nested-rule-root", "src/x.rs");
    assert!(
        narration.contains(
            "loaded it on a read of `src/x.rs`, which its globs (`src/**/*.rs`) do not match"
        ),
        "{narration}"
    );
}

/// A harness carrying no lock, with a root rule `x`, a nested rule `apps:web:x` sharing
/// its stem, and one tapped load of the nested rule's file.
fn lockless_nested_rule_load(label: &str) -> std::path::PathBuf {
    let harness = common::scaffold(label);
    common::write_sibling(&harness, ".claude/rules/x.md", "# Root\n");
    common::write_sibling(&harness, "apps/web/.claude/rules/x.md", "# Web\n");
    common::write_sibling(&harness, "apps/web/src/main.ts", "");
    assert!(!harness.join(".temper/temper.lock").exists());
    tap::append(
        &harness.join(temper::WORKSPACE_DIR),
        &common::load_record(
            "s1",
            "apps/web/.claude/rules/x.md",
            "nested_traversal",
            Some("apps/web/src/main.ts"),
        ),
    )
    .unwrap();
    harness
}

#[test]
fn a_tapped_load_of_a_nested_rule_with_no_lock_row_joins_its_nested_member_id() {
    let harness = lockless_nested_rule_load("tapped-nested-rule-lockless-joins");
    let web = common::explain_in(&harness, "apps:web:x");
    assert!(
        web.contains("`InstructionsLoaded` — 1 of 1"),
        "the nested rule's tapped load joins its nested member id: {web}"
    );
}

#[test]
fn a_tapped_load_of_a_nested_rule_with_no_lock_row_does_not_join_the_root_rule_sharing_its_stem() {
    let harness = lockless_nested_rule_load("tapped-nested-rule-lockless-root");
    let root = common::explain_in(&harness, "x");
    assert!(
        root.contains("its local telemetry"),
        "the root rule's field strand reads the log: {root}"
    );
    assert!(
        !root.contains("`InstructionsLoaded` — 1 of 1"),
        "the nested rule's load never credits the root rule sharing its stem: {root}"
    );
}

#[test]
fn a_tapped_load_of_a_root_subdirectory_rule_with_no_lock_row_joins_its_placed_member_id() {
    let harness = common::scaffold("tapped-subdir-rule-lockless");
    common::write_sibling(&harness, ".claude/rules/sub/x.md", "# Sub\n");
    tap::append(
        &harness.join(temper::WORKSPACE_DIR),
        &common::load_record("s1", ".claude/rules/sub/x.md", "session_start", None),
    )
    .unwrap();
    let sub = common::explain_in(&harness, "sub:x");
    assert!(
        sub.contains("`InstructionsLoaded` — 1 of 1"),
        "the subdirectory rule's tapped load keeps its placement: {sub}"
    );
}

/// The `rust` rule held back by `src/**`, under a kind citing `cite`.
fn path_scoped_rust(cite: Option<&str>) -> LoadCondition {
    LoadCondition {
        moment: LoadMoment::OnDemand,
        globs: vec!["src/**".to_string()],
        home: String::new(),
        kind: "rule".to_string(),
        cite: cite.map(str::to_string),
    }
}

#[test]
fn a_path_glob_match_load_whose_trigger_path_the_members_globs_do_not_match_is_a_finding_about_the_provider_face()
 {
    let out = field_strand_under(
        "rust",
        path_scoped_rust(None),
        &[
            common::load_record(
                "s1",
                ".claude/rules/rust.md",
                "path_glob_match",
                Some("src/lib.rs"),
            ),
            common::load_record(
                "s1",
                ".claude/rules/rust.md",
                "path_glob_match",
                Some("docs/guide.md"),
            ),
        ],
    );
    assert!(
        out.contains(
            "Provider face: 1 load its declared condition does not admit — the `rule` kind's \
             load model disagrees with the runtime, a finding about the face, never the author:"
        ),
        "{out}"
    );
    assert!(
        out.contains(
            "• finding — session `s1` loaded it on a read of `docs/guide.md`, which its globs \
             (`src/**`) do not match."
        ),
        "the unmatched trigger is the face's finding: {out}"
    );
    assert!(
        !out.contains("read of `src/lib.rs`, which"),
        "a matched trigger is admitted: {out}"
    );
}

#[test]
fn a_session_start_load_of_a_member_its_paths_hold_back_is_a_finding_about_the_provider_face() {
    let out = field_strand_under(
        "rust",
        path_scoped_rust(None),
        &[common::load_record(
            "s1",
            ".claude/rules/rust.md",
            "session_start",
            None,
        )],
    );
    assert!(
        out.contains(
            "• finding — session `s1` loaded it at session start, though its globs (`src/**`) \
             hold it back until a matching read."
        ),
        "{out}"
    );
    assert!(
        out.contains("a finding about the face, never the author"),
        "{out}"
    );

    let unscoped = judged_field_strand(
        "rust",
        LoadMoment::Launch,
        &[common::load_record(
            "s1",
            ".claude/rules/rust.md",
            "session_start",
            None,
        )],
    );
    assert!(
        !unscoped.contains("Provider face"),
        "a member no glob holds back admits its session-start load: {unscoped}"
    );
}

#[test]
fn a_provider_face_finding_names_the_fact_its_kind_cites() {
    let root = common::tmpdir("field-strand-provider-face-cite");
    std::fs::create_dir_all(root.join(".claude/rules")).unwrap();
    std::fs::write(
        root.join(".claude/rules/rust.md"),
        "---\npaths:\n  - \"src/**\"\n---\n\nUse cargo.\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/lib.rs"), "").unwrap();
    common::write_lock(&root, drift::Declarations::default(), Vec::new());
    let workspace = root.join(temper::WORKSPACE_DIR);
    tap::append(
        &workspace,
        &common::load_record(
            "s1",
            ".claude/rules/rust.md",
            "path_glob_match",
            Some("docs/guide.md"),
        ),
    )
    .unwrap();

    let narration = common::explain_in(&root, "rust");
    let cite = drift::kind_facts_over_floor(&[])
        .into_iter()
        .find(|row| row.name == "rule")
        .and_then(|row| row.cite)
        .expect("the built-in rule kind cites its load model");
    assert!(
        narration.contains(&format!("The `rule` kind's load model cites: {cite}")),
        "the finding names the rule kind's cite: {narration}"
    );
    assert!(
        narration.contains("read of `docs/guide.md`, which its globs (`src/**`) do not match"),
        "{narration}"
    );

    let uncited = field_strand_under(
        "rust",
        path_scoped_rust(None),
        &[common::load_record(
            "s1",
            ".claude/rules/rust.md",
            "session_start",
            None,
        )],
    );
    assert!(
        uncited.contains("The `rule` kind cites no fact for its load model."),
        "a kind with no cite says so: {uncited}"
    );
}

/// A playbook-shaped pattern row: its area lines and the three surfaces it produced.
fn deploy_pattern() -> drift::PatternRow {
    let member = |member: &str, surface: &str| drift::PatternMemberRow {
        member: member.to_string(),
        surface: surface.to_string(),
    };
    drift::PatternRow {
        id: "playbook-deploy".to_string(),
        title: "the `deploy` playbook".to_string(),
        area: vec![
            "Its rule loads on a read of `infra/**`; its skill is listed always.".to_string(),
            "Both the model and the user may invoke its skill.".to_string(),
        ],
        members: vec![
            member("rule:deploy", "the rule — the area's standing facts"),
            member("skill:deploy", "the skill — the router to its procedures"),
            member(
                "skill:deploy/supporting-doc/rollback",
                "the procedure for when a release must be undone",
            ),
        ],
    }
}

#[test]
fn explain_on_a_pattern_narrates_its_area_and_the_members_it_produces() {
    let out = common::Explain {
        patterns: &[deploy_pattern()],
        ..Default::default()
    }
    .run("pattern:playbook-deploy");
    assert!(
        out.contains("Pattern `playbook-deploy` — the `deploy` playbook."),
        "the pattern is named as a unit: {out}"
    );
    assert!(
        out.contains("Its area:\n  • Its rule loads on a read of `infra/**`")
            && out.contains("  • Both the model and the user may invoke its skill."),
        "every area line narrates: {out}"
    );
    for line in [
        "  • `rule:deploy` — the rule — the area's standing facts",
        "  • `skill:deploy` — the skill — the router to its procedures",
        "  • `skill:deploy/supporting-doc/rollback` — the procedure for when a release must be undone",
    ] {
        assert!(
            out.contains(line),
            "each member narrates with its surface ({line}): {out}"
        );
    }
    assert!(
        out.contains("It produces 3 members"),
        "the member count: {out}"
    );

    let bare = drift::PatternRow {
        id: "gate-hooks".to_string(),
        title: "the gate hooks".to_string(),
        area: Vec::new(),
        members: vec![drift::PatternMemberRow {
            member: "hook:SessionStart".to_string(),
            surface: "the advisory report at session start".to_string(),
        }],
    };
    let out = common::Explain {
        patterns: &[bare],
        ..Default::default()
    }
    .run("pattern:gate-hooks");
    assert!(
        out.contains("It declares no area") && out.contains("It produces 1 member,"),
        "a pattern with no area says so: {out}"
    );
}

#[test]
fn a_pattern_qualified_target_resolves_to_the_pattern() {
    let patterns = [deploy_pattern()];
    let out = common::Explain {
        patterns: &patterns,
        ..Default::default()
    }
    .run("pattern:playbook-deploy");
    assert!(
        out.starts_with("Pattern `playbook-deploy`"),
        "the qualified spelling resolves to the pattern: {out}"
    );
    let missing = common::Explain {
        patterns: &patterns,
        ..Default::default()
    }
    .run("pattern:playbook-ghost");
    assert!(
        missing.contains(
            "No member, requirement, kind, pattern, or leaf address named `pattern:playbook-ghost`"
        ),
        "a pattern the lock does not declare is not found: {missing}"
    );
}

/// Emit `program` through the real SDK into a fresh harness and narrate `target` off the
/// lock it wrote, returning the harness root beside the narration.
fn explain_after_emit(label: &str, program: &str, target: &str) -> (std::path::PathBuf, String) {
    common::ensure_sdk_built();
    let (harness, into) = common::wire_sdk_harness(label, program);
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect("the SDK program emits a lock");
    let out = common::explain_in(&harness, target);
    (harness, out)
}

/// The narration line naming the clause at `label`, when one does.
fn clause_line<'a>(out: &'a str, label: &str) -> Option<&'a str> {
    out.lines()
        .find(|line| line.trim_start().starts_with(&format!("• `{label}`")))
}

/// The opening words of the shipped `rule` kind's guidance.
const SHIPPED_RULE_COUNSEL: &str = "a rule reaches context on one of two schedules";

#[test]
fn explain_on_a_kind_marks_each_clause_in_force_built_in_or_authored() {
    // A shipped clause spread from the default keeps its identity, and so its mark; a
    // clause the program writes is its own even where it names a shipped predicate.
    let (_, out) = explain_after_emit(
        "explain-kind-clause-provenance",
        r#"
import { clause, harness, required } from "@dtmd/temper";
import { rule, ruleDefaultContract } from "@dtmd/temper/claude-code";

export default harness({
  members: [],
  expect: [
    {
      kind: rule,
      clauses: [...ruleDefaultContract, clause(required("paths"), { severity: "advisory" })],
    },
  ],
});
"#,
        "kind:rule",
    );
    assert!(
        out.contains("The clauses in force over it"),
        "the kind narrates its clauses in force: {out}"
    );
    let authored = clause_line(&out, "rule.required.paths")
        .unwrap_or_else(|| panic!("the authored clause is listed by its address: {out}"));
    assert!(
        authored.contains("(advisory, authored)"),
        "the program's own clause reads authored, with its severity: {authored}"
    );
    let shipped = clause_line(&out, "rule.glob-valid.paths")
        .unwrap_or_else(|| panic!("the spread shipped clause is listed by its address: {out}"));
    assert!(
        shipped.contains("(required, built-in)"),
        "the spread shipped clause reads built-in, with its severity: {shipped}"
    );
}

/// The heading the shipped clauses a declared contract leaves out are listed under.
const LEFT_OUT_HEADING: &str = "The shipped clauses its declared contract leaves out";

#[test]
fn explain_on_a_kind_names_each_shipped_clause_its_declared_contract_leaves_out() {
    // The declared contract keeps one shipped clause and drops the rest of the default.
    let (_, out) = explain_after_emit(
        "explain-kind-left-out-clauses",
        r#"
import { clause, harness, required } from "@dtmd/temper";
import { rule, ruleDefaultContract } from "@dtmd/temper/claude-code";

export default harness({
  members: [],
  expect: [
    {
      kind: rule,
      clauses: [
        ruleDefaultContract[1],
        clause(required("paths"), { severity: "advisory" }),
      ],
    },
  ],
});
"#,
        "kind:rule",
    );
    let shipped = temper::builtin::contract("rule").expect("rule ships a default contract");
    let dropped: Vec<&str> = shipped
        .clauses
        .iter()
        .map(|clause| clause.label.as_str())
        .filter(|label| *label != "rule.glob-valid.paths")
        .collect();
    assert!(
        !dropped.is_empty(),
        "the shipped rule contract carries clauses to drop"
    );
    let (in_force, left_out) = out
        .split_once(LEFT_OUT_HEADING)
        .unwrap_or_else(|| panic!("the dropped shipped clauses are listed: {out}"));
    assert!(
        in_force.contains("The clauses in force over it"),
        "the left-out list follows the clauses in force: {out}"
    );
    let left_out = left_out.split("\n\n").next().unwrap_or_default();
    for label in &dropped {
        assert!(
            clause_line(left_out, label).is_some(),
            "the dropped shipped clause `{label}` is named as left out: {left_out}"
        );
    }
    assert!(
        clause_line(left_out, "rule.glob-valid.paths").is_none(),
        "a kept shipped clause is never named as left out: {left_out}"
    );
}

#[test]
fn explain_on_a_kind_with_no_declared_contract_names_no_left_out_clause() {
    let (_, out) = explain_after_emit(
        "explain-kind-shipped-default",
        r#"
import { harness } from "@dtmd/temper";

export default harness({ members: [] });
"#,
        "kind:rule",
    );
    assert!(
        out.contains("(required, built-in)"),
        "the shipped default's clauses are in force: {out}"
    );
    assert!(
        !out.contains(LEFT_OUT_HEADING),
        "a kind on the shipped default leaves no clause out: {out}"
    );
}

#[test]
fn explain_on_a_kind_narrates_its_field_counsel() {
    let (_, out) = explain_after_emit(
        "explain-kind-field-counsel",
        r#"
import { harness, kind, text } from "@dtmd/temper";
import { memory } from "@dtmd/temper/claude-code";

const decision = kind<{ status?: string }>({
  name: "decision",
  locus: { kind: "embedded" },
  unitShape: "file",
  registration: [{ via: "always" }],
  guidance: "State the decision's rationale, not just its verdict.",
  fieldGuidance: { status: "One of proposed, accepted or superseded." },
});

export default harness({
  members: [memory({ name: "CLAUDE", prose: text`# Notes` })],
  admit: [{ host: memory, admits: [decision], prose: true }],
});
"#,
        "kind:decision",
    );
    assert!(
        out.contains("Its counsel (authored):"),
        "a custom kind's counsel reads authored: {out}"
    );
    assert!(
        out.contains("• `status`: One of proposed, accepted or superseded."),
        "the kind's field counsel narrates beside its own: {out}"
    );
}

/// A program relocating the built-in `rule` to `docs/rules/`, with `delta` spliced into
/// the relocation, and one member at the new locus.
fn relocated_rule_program(delta: &str) -> String {
    format!(
        r#"
import {{ harness, relocate, text }} from "@dtmd/temper";
import {{ rule }} from "@dtmd/temper/claude-code";

const local = relocate(rule, {{ locus: {{ root: "docs/rules", glob: "*.md" }}{delta} }});

export default harness({{
  members: [local({{ name: "style", prose: text`Use two-space indentation.` }})],
}});
"#
    )
}

#[test]
fn explain_on_a_relocated_built_in_declaring_no_counsel_narrates_its_base_counsel_marked_built_in()
{
    let (_, out) = explain_after_emit(
        "explain-relocated-base-counsel",
        &relocated_rule_program(""),
        "kind:rule",
    );
    assert!(
        out.contains("Its counsel (built-in):") && out.contains(SHIPPED_RULE_COUNSEL),
        "the relocation keeps its base counsel, marked built-in: {out}"
    );
    assert!(
        out.contains("`docs/rules/*.md`"),
        "and the narration is of the relocated kind, not the floor's: {out}"
    );
}

#[test]
fn explain_on_a_relocated_built_in_declaring_its_own_counsel_narrates_that_counsel_marked_authored()
{
    let (_, out) = explain_after_emit(
        "explain-relocated-own-counsel",
        &relocated_rule_program(r#", guidance: "Our rules are style facts only.""#),
        "kind:rule",
    );
    assert!(
        out.contains("Its counsel (authored):") && out.contains("Our rules are style facts only."),
        "the relocation's own counsel narrates, marked authored: {out}"
    );
    assert!(
        !out.contains(SHIPPED_RULE_COUNSEL),
        "and the base counsel it replaced never shows through: {out}"
    );
}

#[test]
fn a_relocated_built_in_declaring_no_counsel_still_projects_no_guidance_rule() {
    // Explain reading the base counsel is a read, never a projection: the relocation's
    // guidance rule carries what it declares, which is nothing.
    let (harness, _) = explain_after_emit(
        "relocated-no-counsel-projects-no-rule",
        &relocated_rule_program(""),
        "kind:rule",
    );
    let projected: Vec<String> = walkdir::WalkDir::new(&harness)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| {
            !entry
                .path()
                .components()
                .any(|c| c.as_os_str() == "node_modules")
        })
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        projected.iter().any(|name| name == "temper-sdk.md"),
        "the vacuity pin: the program's rules do project — the SDK counsel rule landed: {projected:?}"
    );
    assert!(
        !projected
            .iter()
            .any(|name| name.starts_with("temper-guidance-")),
        "no guidance rule projects for a relocation declaring no counsel: {projected:?}"
    );
}

/// A program whose rule is declared in its own module, `rules/toolchain.ts`, beside the
/// entry that composes it.
const SPLIT_MODULE_PROGRAM: &str = r#"
import { harness } from "@dtmd/temper";
import { toolchain } from "./rules/toolchain.ts";

const program = harness({ members: [toolchain] });

export default program;
"#;

/// The module that declares the rule [`SPLIT_MODULE_PROGRAM`] composes.
const TOOLCHAIN_RULE_MODULE: &str = r#"
import { text } from "@dtmd/temper";
import { rule } from "@dtmd/temper/claude-code";

export const toolchain = rule({ name: "toolchain", prose: text`Pin the toolchain.` });
"#;

#[test]
fn explain_on_a_member_names_the_source_path_that_declares_it() {
    let (harness, into) = common::wire_sdk_harness("explain-member-source", SPLIT_MODULE_PROGRAM);
    std::fs::create_dir_all(into.join("rules")).unwrap();
    std::fs::write(
        into.join("rules").join("toolchain.ts"),
        TOOLCHAIN_RULE_MODULE,
    )
    .unwrap();
    drift::emit_program(&into, drift::EmitOptions::default()).unwrap();

    for target in ["toolchain", "member:toolchain", "rule:toolchain"] {
        let narration = common::explain_in(&harness, target);
        assert!(
            narration.contains("Declared in `.temper/rules/toolchain.ts`"),
            "`explain {target}` names the module that declares the rule, not the entry \
             composing it, got:\n{narration}"
        );
        assert!(
            !narration.contains("Declared in `.temper/harness.ts`"),
            "the composing entry is not the declaring source, got:\n{narration}"
        );
    }
}

/// The overview's inputs: a `spec` kind with one member and an empty `decision` kind, one
/// required requirement `spec` fills, one advisory requirement nothing fills, and the
/// deploy pattern.
fn overview_fixture() -> String {
    use temper::contract::Contract;
    let contract = |name: &str| Contract {
        name: name.to_string(),
        clauses: Vec::new(),
        guidance: None,
    };
    let contracts: BTreeMap<String, Contract> = ["spec", "decision"]
        .into_iter()
        .map(|name| (name.to_string(), contract(name)))
        .collect();
    let roster: BTreeMap<String, Requirement> = BTreeMap::from([
        ("covered".to_string(), req("covered", true)),
        ("aspirational".to_string(), req("aspirational", false)),
    ]);
    let members = [feature("solo", &["covered"])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
    read::overview(
        &contracts,
        &roster,
        &[deploy_pattern()],
        &by_kind,
        &temper::telemetry::freshness(&[], false, std::time::SystemTime::now()),
        None,
    )
}

#[test]
fn explain_with_no_target_lists_the_harness_kinds_requirements_and_patterns() {
    let out = overview_fixture();
    for line in [
        "Kinds (2):",
        "  • `spec` — 1 member;",
        "  • 1 kind with no members — ask `temper explain` with any of `kind:decision`",
        "Requirements (2):",
        "  • `aspirational` — advisory, and unfilled — never a gate;",
        "  • `covered` — required, filled by 1 member(s);",
        "Patterns (1):",
        "  • `playbook-deploy` — the `deploy` playbook, producing 3 members;",
    ] {
        assert!(out.contains(line), "the overview carries {line:?}: {out}");
    }
}

#[test]
fn each_overview_line_names_the_explain_target_to_ask_next() {
    let out = overview_fixture();
    // The surface's lines; the tap populations that end the overview name no target.
    let surface = &out[..out
        .find("Tap populations")
        .expect("the overview ends with them")];
    let entries: Vec<&str> = surface
        .lines()
        .filter(|line| line.starts_with("  • "))
        .collect();
    assert_eq!(
        entries.len(),
        5,
        "one line per member-bearing kind, requirement and pattern, and one memberless \
         line: {out}"
    );
    assert!(
        entries.iter().any(|line| line.contains("`kind:decision`")),
        "the memberless line names `kind:decision`: {out}"
    );
    for target in [
        "kind:spec",
        "requirement:aspirational",
        "requirement:covered",
        "pattern:playbook-deploy",
    ] {
        let ask = format!("ask `temper explain {target}`");
        assert!(
            entries.iter().any(|line| line.ends_with(&ask)),
            "a line names {target} as the target to ask next: {out}"
        );
    }
}

#[test]
fn the_overview_lists_requirements_and_patterns_before_kinds() {
    let out = overview_fixture();
    let at = |heading: &str| {
        out.find(heading)
            .unwrap_or_else(|| panic!("the overview carries {heading:?}: {out}"))
    };
    let (requirements, patterns, kinds) = (at("Requirements ("), at("Patterns ("), at("Kinds ("));
    assert!(
        requirements < patterns && patterns < kinds,
        "requirements, then patterns, then kinds: {out}"
    );
}

/// Kinds `alpha` and `zeta` carry members, `beta` and `mid` carry none: alphabetical order
/// would interleave them, so the member-first order is the overview's, not the map's.
fn mixed_kinds_overview() -> String {
    use temper::contract::Contract;
    let contracts: BTreeMap<String, Contract> = ["alpha", "beta", "mid", "zeta"]
        .into_iter()
        .map(|name| {
            (
                name.to_string(),
                Contract {
                    name: name.to_string(),
                    clauses: Vec::new(),
                    guidance: None,
                },
            )
        })
        .collect();
    let alpha = [feature("a1", &[])];
    let zeta = [feature("z1", &[]), feature("z2", &[])];
    let by_kind: BTreeMap<&str, &[Features]> =
        BTreeMap::from([("alpha", &alpha[..]), ("zeta", &zeta[..])]);
    read::overview(
        &contracts,
        &BTreeMap::new(),
        &[],
        &by_kind,
        &temper::telemetry::freshness(&[], false, std::time::SystemTime::now()),
        None,
    )
}

#[test]
fn the_overview_lists_kinds_with_members_before_the_memberless_line() {
    let out = mixed_kinds_overview();
    let kinds = &out[out.find("Kinds (4):").expect("a kinds heading")
        ..out
            .find("Tap populations")
            .expect("the overview ends with them")];
    let lines: Vec<&str> = kinds.lines().filter(|l| l.starts_with("  • ")).collect();
    assert_eq!(
        lines.len(),
        3,
        "two member-bearing kinds and one memberless line: {out}"
    );
    assert!(lines[0].starts_with("  • `alpha` — 1 member;"), "{out}");
    assert!(lines[1].starts_with("  • `zeta` — 2 members;"), "{out}");
    assert!(
        lines[2].contains("with no members"),
        "the memberless line is last: {out}"
    );
}

#[test]
fn the_overview_collapses_memberless_kinds_into_one_line_naming_each_kind_target() {
    let out = mixed_kinds_overview();
    let memberless: Vec<&str> = out
        .lines()
        .filter(|line| line.contains("with no members"))
        .collect();
    assert_eq!(
        memberless,
        vec![
            "  • 2 kinds with no members — ask `temper explain` with any of `kind:beta`, `kind:mid`"
        ],
        "{out}"
    );
    assert!(
        !out.contains("0 members"),
        "no memberless kind keeps a line of its own: {out}"
    );
}

#[test]
fn the_overview_ends_with_each_tap_population_s_last_record_age() {
    // A real harness, its log holding one record a session in the primary checkout
    // just wrote: `explain` with no target reads the log before answering the overview,
    // and ends with each population — the primary's age, the linked worktrees' absence.
    let (harness, into) = common::wire_sdk_harness("explain-overview-tap", SPLIT_MODULE_PROGRAM);
    std::fs::create_dir_all(into.join("rules")).unwrap();
    std::fs::write(
        into.join("rules").join("toolchain.ts"),
        TOOLCHAIN_RULE_MODULE,
    )
    .unwrap();
    drift::emit_program(&into, drift::EmitOptions::default()).unwrap();
    let record = common::tap_record(TAP_RECORD_VERSION, TapEvent::ToolUse, "Read");
    tap::append(&harness.join(".temper"), &record).unwrap();

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_temper"))
        .current_dir(&harness)
        .arg("explain")
        .output()
        .unwrap();
    let narration = String::from_utf8_lossy(&out.stdout).into_owned();
    let tail: Vec<&str> = narration.lines().rev().take(3).collect();
    assert_eq!(
        tail,
        vec![
            "  • linked worktrees — no records",
            "  • primary checkout — last record under a minute ago (1 record)",
            "Tap populations, each by its last record's age:",
        ],
        "the overview ends with each population's last-record age:\n{narration}"
    );
}

#[test]
fn a_silent_linked_worktree_population_is_stated_with_its_last_record_age_while_the_primary_checkout_s_records_grow()
 {
    // One log, two populations: the primary checkout keeps appending while the linked
    // worktrees went silent long ago. A per-log age would read fresh; the field strand
    // states each population's own last record, so the silence shows.
    let skills = [feature("deploy", &[])];
    let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
    let roster: BTreeMap<String, Requirement> = BTreeMap::new();
    let placed = |population, ts: &str| TapRecord {
        population: Some(population),
        ts: ts.to_string(),
        ..common::tap_record(TAP_RECORD_VERSION, TapEvent::SkillInvoked, "deploy")
    };
    let records = [
        placed(
            tap::Population::LinkedWorktree,
            "2020-01-01T00:00:00.000000Z",
        ),
        placed(tap::Population::Primary, "2026-11-28T00:00:00.000000Z"),
        placed(tap::Population::Primary, "2026-11-29T00:00:00.000000Z"),
        placed(tap::Population::Primary, "2026-11-30T00:00:00.000000Z"),
        common::tap_record(TAP_RECORD_VERSION - 1, TapEvent::SkillInvoked, "deploy"),
    ];

    let out = common::Explain {
        by_kind: &by_kind,
        roster: &roster,
        tap_records: &records,
        tap_older_version: 1,
        ..Default::default()
    }
    .run("deploy");
    let line = |label: &str| {
        out.lines()
            .find(|line| line.starts_with(&format!("  • {label} — ")))
            .unwrap_or_else(|| panic!("the strand states the {label} population: {out}"))
    };
    let linked = line("linked worktrees");
    assert!(
        linked.contains("last record") && linked.ends_with("days ago (1 record)"),
        "the silent population is stated with its own age: {out}"
    );
    let primary = line("primary checkout");
    assert!(
        primary.contains("last record") && primary.ends_with("ago (3 records)"),
        "the growing population is stated apart: {out}"
    );
    assert!(
        out.contains("1 record carry no population (an older tap wrote it) — counted"),
        "a record lacking the discriminant is counted out loud: {out}"
    );
}

#[test]
fn explain_on_a_member_opens_with_the_source_path_that_declares_it() {
    let (harness, into) = common::wire_sdk_harness("explain-member-opens", SPLIT_MODULE_PROGRAM);
    std::fs::create_dir_all(into.join("rules")).unwrap();
    std::fs::write(
        into.join("rules").join("toolchain.ts"),
        TOOLCHAIN_RULE_MODULE,
    )
    .unwrap();
    drift::emit_program(&into, drift::EmitOptions::default()).unwrap();

    let narration = common::explain_in(&harness, "toolchain");
    assert!(
        narration.starts_with("Declared in `.temper/rules/toolchain.ts`"),
        "the member narration opens with its source, got:\n{narration}"
    );
}

/// A pattern row with `id`, producing one member — enough for the overview to narrate.
fn one_member_pattern(id: &str) -> drift::PatternRow {
    drift::PatternRow {
        id: id.to_string(),
        title: format!("the `{id}` pattern"),
        area: Vec::new(),
        members: vec![drift::PatternMemberRow {
            member: format!("skill:{id}"),
            surface: "the skill".to_string(),
        }],
    }
}

/// The overview reads no assembly edge, so an edge row only a targeted strand consumes —
/// here one missing its `to` column — never refuses it.
#[test]
fn the_explain_overview_narrates_over_a_lock_whose_assembly_edge_row_omits_its_to_column() {
    let harness = common::tmpdir("explain-overview-edge-row");
    common::write_lock(
        &harness,
        drift::Declarations {
            kinds: vec![common::kind_facts("spec", "docs/specs", "*.md")],
            assembly: vec![drift::AssemblyFactRow {
                fact: "edge".to_string(),
                value: None,
                from: Some("spec".to_string()),
                field: Some("source".to_string()),
                to: None,
                provided: None,
                member: None,
            }],
            ..Default::default()
        },
        Vec::new(),
    );
    let out = explain_overview_joining(&harness, &[]);
    assert!(
        out.contains("`kind:spec`"),
        "the overview narrates the declared kind: {out}"
    );
}

/// The project harness the joined-scope cases read: one skill, two requirements (one the
/// user level also declares), and one pattern.
fn joined_scope_host(slug: &str) -> std::path::PathBuf {
    let harness = common::tmpdir(slug);
    common::write_skill(&harness, "packing", &common::clean_skill("packing"));
    common::write_lock(
        &harness,
        drift::Declarations {
            requirements: vec![
                common::requirement("dev-standards", false, None),
                common::requirement("host-only", false, None),
            ],
            patterns: vec![one_member_pattern("host-pattern")],
            ..Default::default()
        },
        Vec::new(),
    );
    harness
}

/// A user-level corpus whose emitted lock declares two requirements, one pattern, and a
/// skill and a rule as members. Returns its lock file — the path `--layer` names.
fn joined_scope_user(slug: &str) -> std::path::PathBuf {
    let root = common::tmpdir(slug);
    let member = |kind: &str, name: &str| drift::PayloadMember {
        kind: kind.to_string(),
        name: name.to_string(),
        host: None,
        location: None,
        fields: vec![
            ("name".to_string(), serde_json::json!(name)),
            (
                "description".to_string(),
                serde_json::json!(format!("Use when {name} is the task at hand.")),
            ),
        ],
        body: format!("# {name}\n\nBody.\n"),
        source_path: None,
    };
    common::write_lock(
        &root,
        drift::Declarations {
            kinds: vec![
                common::builtin_kind_row("rule"),
                common::builtin_kind_row("skill"),
            ],
            requirements: vec![
                common::requirement("dev-standards", true, None),
                common::requirement("user-only", false, None),
            ],
            patterns: vec![one_member_pattern("user-pattern")],
            ..Default::default()
        },
        vec![member("skill", "journaling"), member("rule", "posture")],
    );
    root.join(".temper").join("lock.toml")
}

/// Run `explain` with no target over `harness`, joining each of `layers`.
fn explain_overview_joining(harness: &std::path::Path, layers: &[&std::path::Path]) -> String {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_temper"));
    command.current_dir(harness).arg("explain");
    for layer in layers {
        command.arg("--layer").arg(layer);
    }
    let out = command.output().unwrap();
    let narration = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "explain is a read and exits zero: {narration}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    narration
}

/// The overview's lines under `heading`, up to the next blank line.
fn overview_section<'a>(out: &'a str, heading: &str) -> Vec<&'a str> {
    out.lines()
        .skip_while(|line| !line.starts_with(heading))
        .skip(1)
        .take_while(|line| !line.is_empty())
        .collect()
}

#[test]
fn explain_with_a_joined_layer_marks_each_requirement_by_scope() {
    let harness = joined_scope_host("explain-layer-req");
    let layer = joined_scope_user("explain-layer-req-user");
    let mark = format!("[layer `{}`]", layer.display());

    let out = explain_overview_joining(&harness, &[&layer]);

    let requirements = overview_section(&out, "Requirements (");
    assert_eq!(
        requirements.len(),
        4,
        "both scopes' requirements, the shared one once per scope: {out}"
    );
    for line in &requirements {
        assert!(
            line.starts_with("  • [host] ") || line.starts_with(&format!("  • {mark} ")),
            "every requirement line is marked by its scope: {line:?}\n{out}"
        );
    }
    let host_line = requirements
        .iter()
        .position(|line| line.starts_with("  • [host] `dev-standards`"))
        .unwrap_or_else(|| panic!("the host's dev-standards: {out}"));
    assert!(
        requirements[host_line + 1].starts_with(&format!("  • {mark} `dev-standards` — required")),
        "the layer's dev-standards sits beside the host's, at its own posture: {out}"
    );
    assert!(
        requirements
            .iter()
            .any(|line| line.starts_with(&format!("  • {mark} `user-only`"))),
        "the layer's own requirement is listed: {out}"
    );
    assert!(
        requirements
            .iter()
            .any(|line| line.starts_with("  • [host] `host-only`")),
        "the host's own requirement is listed: {out}"
    );
}

#[test]
fn explain_with_a_joined_layer_lists_the_layer_s_patterns_and_context_members_beside_the_host_s() {
    let harness = joined_scope_host("explain-layer-members");
    let layer = joined_scope_user("explain-layer-members-user");
    let mark = format!("[layer `{}`]", layer.display());

    let out = explain_overview_joining(&harness, &[&layer]);

    let patterns = overview_section(&out, "Patterns (");
    assert!(
        patterns
            .iter()
            .any(|line| line.starts_with("  • [host] `host-pattern`")),
        "the host's pattern: {out}"
    );
    assert!(
        patterns
            .iter()
            .any(|line| line.starts_with(&format!("  • {mark} `user-pattern`"))),
        "the layer's pattern beside it: {out}"
    );
    let members = overview_section(&out, "Context members (");
    for expected in [
        "  • [host] skill `packing`".to_string(),
        format!("  • {mark} skill `journaling`"),
        format!("  • {mark} rule `posture`"),
    ] {
        assert!(
            members.iter().any(|line| line.starts_with(&expected)),
            "the context members carry {expected:?}: {out}"
        );
    }
}

#[test]
fn explain_without_a_layer_narrates_the_host_alone() {
    let harness = joined_scope_host("explain-no-layer");

    let out = explain_overview_joining(&harness, &[]);

    assert!(
        !out.contains("[host]") && !out.contains("[layer"),
        "no scope marks without a joined scope: {out}"
    );
    assert!(
        !out.contains("Context members"),
        "and no side-by-side members section: {out}"
    );
    assert_eq!(
        overview_section(&out, "Requirements ("),
        vec![
            "  • `dev-standards` — advisory, and unfilled — never a gate; ask `temper explain requirement:dev-standards`",
            "  • `host-only` — advisory, and unfilled — never a gate; ask `temper explain requirement:host-only`",
        ],
        "the host's requirements alone, unmarked: {out}"
    );
}

/// The embedded-edge fixture beside a skill `filler` opting into `tenet` by `satisfies`.
fn embedded_edge_with_a_satisfier(slug: &str) -> std::path::PathBuf {
    let root = common::scaffold(slug);
    crate::coverage::embedded_edge::write(&root);
    common::write_skill(&root, "filler", &common::clean_skill("filler"));
    common::author_satisfies(&root, "skills", "filler", &["tenet"]);
    crate::coverage::embedded_edge::assert_principle_serves_tenet(&root);
    root
}

#[test]
fn impact_reports_a_requirement_unfilled_when_the_removed_member_is_its_sole_satisfier() {
    let root = embedded_edge_with_a_satisfier("impact-satisfiers-sole");

    let out = common::explain_in(&root, "filler");
    assert!(
        out.contains("`tenet` — required, so removing `filler` leaves it unfilled"),
        "the guide's edge does not count toward the fill, so `filler` is the sole \
         satisfier, got:\n{out}"
    );
}

#[test]
fn explain_calls_a_required_requirements_sole_satisfier_load_bearing() {
    let root = embedded_edge_with_a_satisfier("detail-satisfiers-sole");

    let out = common::explain_in(&root, "tenet");
    assert!(
        out.contains(
            "`tenet` is required and rests on a single satisfier — removing `filler` (skill) \
             would leave it unfilled, failing the gate."
        ),
        "the guide's edge does not count toward the fill, so `filler` is load-bearing, \
         got:\n{out}"
    );
}
