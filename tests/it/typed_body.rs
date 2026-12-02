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
