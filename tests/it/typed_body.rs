//! A composed body typed into embedded blocks, over each built-in host that carries prose,
//! driven through a real SDK program: emit and `check` both accept it, and admission is
//! the whole of a typed body.

use crate::common;

/// One embedded kind admitted over every built-in prose host, each composing one value.
const ADMITTED_OVER_EVERY_PROSE_HOST: &str = r#"
import { blocks, embeddedMemberValue, harness, kind, text } from "@dtmd/temper";
import { memory, rule, skill, supportingDoc } from "@dtmd/temper/claude-code";

const directive = kind<object>(
  { name: "directive", locus: { kind: "embedded" }, unitShape: "file" },
  { render: (value) => value.leaves.says ?? "" },
);
const said = (key: string, prose: string) =>
  embeddedMemberValue({ kind: directive, key, leaves: { says: prose } });

const area = skill({
  name: "area",
  description: "Use when working in the area.",
  prose: blocks(said("route", "Open the one topic the step needs.")),
});

export default harness({
  members: [
    memory({ name: "CLAUDE", prose: blocks(said("ask", "Ask before committing.")) }),
    rule({ name: "area", paths: ["src/**"], prose: blocks(said("thin", "Keep handlers thin.")) }),
    area,
    supportingDoc({ name: "topic", host: area, prose: blocks(said("step", "Run the gate.")) }),
  ],
  admit: [
    { host: memory, admits: [directive] },
    { host: rule, admits: [directive] },
    { host: skill, admits: [directive] },
    { host: supportingDoc, admits: [directive] },
  ],
});
"#;

#[test]
fn every_built_in_prose_host_admits_an_embedded_block_through_emit_and_check() {
    let (harness, into) =
        common::wire_sdk_harness("typed-body-hosts", ADMITTED_OVER_EVERY_PROSE_HOST);
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect("each built-in prose host admits the embedded block its program composes");

    for (path, words) in [
        ("CLAUDE.md", "Ask before committing."),
        (".claude/rules/area.md", "Keep handlers thin."),
        (
            ".claude/skills/area/SKILL.md",
            "Open the one topic the step needs.",
        ),
        (".claude/skills/area/topic.md", "Run the gate."),
    ] {
        let projected = std::fs::read_to_string(harness.join(path))
            .unwrap_or_else(|err| panic!("{path} projects: {err}"));
        assert!(
            projected.contains(words),
            "{path} renders its block: {projected}"
        );
    }

    let (findings, ok) = common::check_harness(&harness);
    assert!(
        ok,
        "check accepts the typed bodies it reads back from the lock: {findings:?}"
    );
}

/// Two invariants in one rule body: one held by a test file the rule claims by path, one held
/// by nothing, with the vocabulary's opt-in contract bound.
const INVARIANTS_WITH_HOLDERS: &str = r#"
import { harness, input, tool } from "@dtmd/temper";
import { rule } from "@dtmd/temper/claude-code";
import { admission, doc, invariantOf, vocabularyContracts } from "@dtmd/temper/patterns";

const cargo = tool({ system: "cargo" });
const pinned = invariantOf({
  key: "pinned",
  title: "A fix ships its test",
  rule: "A fix ships the test that would have caught it.",
  tell: "a fix whose tests pass on the pre-fix tree.",
  held: { check: cargo, in: input(import.meta.url, "../tests/pin.rs"), says: "the pin." },
});
const loose = invariantOf({
  key: "loose",
  title: "The tree stays flat",
  rule: "The tree stays flat.",
  tell: "a nested module.",
  held: "none",
});

export default harness({
  members: [cargo, rule({ name: "posture", paths: ["src/**"], pathClaims: [...pinned.pathClaims], prose: doc(pinned, loose) })],
  admit: admission(),
  expect: [...vocabularyContracts],
});
"#;

#[test]
fn an_unheld_invariant_is_a_finding_once_the_contract_is_bound() {
    let (harness, into) = common::wire_sdk_harness("invariant-holders", INVARIANTS_WITH_HOLDERS);
    common::write_sibling(&harness, "tests/pin.rs", "#[test] fn pin() {}\n");
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect("a held invariant's test file exists, so emit claims its path");

    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "an unheld invariant is advisory: {findings:?}");
    let unheld: Vec<_> = findings
        .iter()
        .filter(|line| line.contains("invariant.deny.held"))
        .collect();
    assert_eq!(
        unheld.len(),
        1,
        "exactly the unheld invariant reports: {findings:?}"
    );
    assert!(
        unheld[0].contains("rule:posture/invariant/loose"),
        "{}",
        unheld[0]
    );
}

/// The same check holder composed by the playbook, which carries the claim onto the area's
/// rule itself, so the program reads the same whichever way the tree routes the file.
const PLAYBOOK_HOLDER: &str = r#"
import { harness, input, tool } from "@dtmd/temper";
import { admission, doc, invariantOf, orient, playbook, standard } from "@dtmd/temper/patterns";

const cargo = tool({ system: "cargo" });
const pinned = invariantOf({
  key: "pinned",
  title: "A fix ships its test",
  rule: "A fix ships the test that would have caught it.",
  tell: "a fix whose tests pass on the pre-fix tree.",
  held: { check: cargo, in: input(import.meta.url, "../tests/pin.rs"), says: "the pin." },
});
const book = playbook({
  name: "posture",
  description: "Use in the area.",
  facts: doc(orient("about", "The area.")),
  topics: [{ name: "pinned", when: "fixing a bug", prose: standard({ invariants: [pinned] }) }],
});

export default harness({ members: [cargo, ...book.members], admit: admission() });
"#;

#[test]
fn a_check_holder_whose_file_is_absent_refuses_at_emit() {
    let (_harness, into) = common::wire_sdk_harness("invariant-holder-deleted", PLAYBOOK_HOLDER);
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("the holder's test file is absent");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("pin.rs"),
        "the refusal names the missing holder: {rendered}"
    );
}

/// The holder program emitted over a present `tests/pin.rs`, with its harness and lock.
fn emit_holder(label: &str, program: &str) -> (std::path::PathBuf, String) {
    let (harness, into) = common::wire_sdk_harness(label, program);
    common::write_sibling(&harness, "tests/pin.rs", "#[test] fn pin() {}\n");
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect("the holder's file exists");
    let lock = std::fs::read_to_string(into.join("lock.toml")).unwrap();
    (harness, lock)
}

#[test]
fn a_check_holder_s_file_carries_no_input_row_in_the_lock() {
    let (_harness, lock) = emit_holder("holder-no-input", INVARIANTS_WITH_HOLDERS);
    let doc: toml_edit::DocumentMut = lock.parse().unwrap();
    let claims = temper::drift::path_claims_from_doc(&doc).unwrap();
    assert_eq!(
        claims
            .iter()
            .filter(|claim| &*claim.source_path == "tests/pin.rs" && claim.member == "rule:posture")
            .count(),
        1,
        "the rule claims the holder's file once: {lock}"
    );
    assert!(
        temper::drift::inputs_from_doc(&doc)
            .unwrap()
            .iter()
            .all(|input| &*input.source_path != "tests/pin.rs"),
        "the holder's file is fingerprinted as no input: {lock}"
    );
}

#[test]
fn an_edit_to_a_check_holder_s_file_leaves_check_without_a_stale_finding() {
    let (harness, _lock) = emit_holder("holder-edited", INVARIANTS_WITH_HOLDERS);
    let clean = common::check_in(&harness, &["."], Some("github"));
    assert!(
        common::findings_for(&clean.findings(), "root.fresh").is_empty(),
        "the freshly emitted harness is fresh: {}",
        clean.output
    );
    common::write_sibling(
        &harness,
        "tests/pin.rs",
        "#[test] fn pin() { assert!(true) }\n",
    );

    let run = common::check_in(&harness, &["."], Some("github"));
    assert!(
        common::findings_for(&run.findings(), "root.fresh").is_empty(),
        "an edit to the holder's file moves no fingerprint: {}",
        run.output
    );
}

#[test]
fn check_reports_a_check_holder_s_file_that_has_gone() {
    let (harness, _lock) = emit_holder("holder-gone", INVARIANTS_WITH_HOLDERS);
    std::fs::remove_file(harness.join("tests/pin.rs")).unwrap();

    let run = common::check_in(&harness, &["."], Some("github"));
    let findings = run.findings();
    let fresh = common::findings_for(&findings, "root.fresh");
    assert_eq!(
        fresh.len(),
        1,
        "exactly the gone holder file reports: {}",
        run.output
    );
    assert!(
        fresh[0].contains("tests/pin.rs")
            && fresh[0].contains("rule:posture")
            && fresh[0].contains("is gone"),
        "the finding names the file and its claimant: {}",
        run.output
    );
}

/// The holder's file declared as the rule's input too: its content is the claim.
const HOLDER_ALSO_AN_INPUT: &str = r#"
import { harness, input, tool } from "@dtmd/temper";
import { rule } from "@dtmd/temper/claude-code";
import { admission, doc, invariantOf } from "@dtmd/temper/patterns";

const cargo = tool({ system: "cargo" });
const pin = input(import.meta.url, "../tests/pin.rs");
const pinned = invariantOf({
  key: "pinned",
  title: "A fix ships its test",
  rule: "A fix ships the test that would have caught it.",
  tell: "a fix whose tests pass on the pre-fix tree.",
  held: { check: cargo, in: pin, says: "the pin." },
});

export default harness({
  members: [cargo, rule({ name: "posture", paths: ["src/**"], inputs: [pin], pathClaims: [...pinned.pathClaims], prose: doc(pinned) })],
  admit: admission(),
});
"#;

#[test]
fn a_check_holder_s_file_the_member_also_declares_as_an_input_keeps_its_fingerprint() {
    let (harness, lock) = emit_holder("holder-also-input", HOLDER_ALSO_AN_INPUT);
    let doc: toml_edit::DocumentMut = lock.parse().unwrap();
    assert!(
        temper::drift::inputs_from_doc(&doc)
            .unwrap()
            .iter()
            .any(|input| &*input.source_path == "tests/pin.rs"),
        "the declared input is fingerprinted: {lock}"
    );
    assert!(
        temper::drift::path_claims_from_doc(&doc)
            .unwrap()
            .iter()
            .all(|claim| &*claim.source_path != "tests/pin.rs"),
        "the input already holds the file, so no claim row repeats it: {lock}"
    );

    common::write_sibling(
        &harness,
        "tests/pin.rs",
        "#[test] fn pin() { assert!(true) }\n",
    );
    let run = common::check_in(&harness, &["."], Some("github"));
    assert!(
        common::findings_for(&run.findings(), "root.fresh")
            .iter()
            .any(|line| line.contains("tests/pin.rs")),
        "an edit that moves the input's bytes reports: {}",
        run.output
    );
}
