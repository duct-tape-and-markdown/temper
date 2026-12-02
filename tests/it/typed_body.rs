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

/// Two invariants in one rule body: one held by a test file the rule fingerprints, one held
/// by nothing, with the vocabulary's opt-in contract bound.
const INVARIANTS_WITH_HOLDERS: &str = r#"
import { harness, input, tool } from "@dtmd/temper";
import { rule, skill, supportingDoc } from "@dtmd/temper/claude-code";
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
const posture = skill({ name: "posture", description: "Use when changing code.", prose: doc() });

export default harness({
  members: [
    cargo,
    rule({ name: "posture", paths: ["src/**"], prose: doc() }),
    posture,
    supportingDoc({ name: "posture", host: posture, inputs: [...pinned.inputs], prose: doc(pinned, loose) }),
  ],
  admit: admission(),
  expect: [...vocabularyContracts],
});
"#;

#[test]
fn an_unheld_invariant_is_a_finding_once_the_contract_is_bound() {
    let (harness, into) = common::wire_sdk_harness("invariant-holders", INVARIANTS_WITH_HOLDERS);
    common::write_sibling(&harness, "tests/pin.rs", "#[test] fn pin() {}\n");
    temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect("a held invariant's test file exists, so emit fingerprints it");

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
        unheld[0].contains("skill:posture/supporting-doc/posture/invariant/loose"),
        "{}",
        unheld[0]
    );
}

#[test]
fn deleting_a_test_holder_refuses_emit() {
    let (_harness, into) =
        common::wire_sdk_harness("invariant-holder-deleted", INVARIANTS_WITH_HOLDERS);
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("the holder's test file is a declared input, and it is absent");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("pin.rs"),
        "the refusal names the missing holder: {rendered}"
    );
}
