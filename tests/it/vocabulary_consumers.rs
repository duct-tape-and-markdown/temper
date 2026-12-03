//! The block vocabulary written by its consumers, with no local wrapper: Cascade's standards
//! and one of its spec invariants, flume's platform facts and its title-led engineering
//! summary. Each fixture passes `emit`
//! and `check` as written, then breaks one edge or slot and shows what refuses or reports.
//! Cascade's "Modules are deep" rests on two tenets, so its `serves` is a list: each
//! element one edge that resolves, refuses when it dangles, and counts toward degree.

use crate::common;

/// Cascade's architecture and gaps standards, through the playbook: the invariants in a
/// standard topic, the rule carrying their summary, an invariant's holder an edge to the
/// tool that executes it, and its fix an edge to the procedure that restores it.
const CASCADE_STANDARDS: &str = r#"
import { clause, degree, harness, input, requirement, tool } from "@dtmd/temper";
import {
  admission, direct, doc, invariant, invariantOf, orient, playbook, procedure, procedureAddress,
  sectionOf, standard, summaryOf, vocabularyContracts,
} from "@dtmd/temper/patterns";

const structure = tool({ file: "tools/structure.mjs" });
const knip = tool({ file: "tools/knip.mjs" });
const lint = tool({ file: "tools/lint.mjs" });

const deep = invariantOf({
  key: "modules-are-deep",
  title: "Modules are deep",
  rule: "A package has few exports, and each export hides the decision it owns.",
  why: "A caller passes what it knows and gets back what it needs; a function that only forwards its arguments is removed, and a package boundary exists only where a dependency direction must hold.",
  tell: "an export that forwards to another, or a caller that must know how an answer is reached",
  held: { check: knip, in: input(import.meta.url, "../tools/knip.mjs"), says: "deps (knip) for unused exports; the read for the rest" },
  serves: ["root/requirement/tenet-13", "root/requirement/tenet-14"],
});
const comments = invariantOf({
  key: "comments-say-only-what-types-cant",
  title: "Comments say only what types can't",
  rule: "Types carry shape; a comment says only what the types cannot.",
  why: "TSDoc goes only on exports, for units, invariants the types don't encode, what the interface hides and what a failure means. An inline comment says why a line is non-obvious, in one line. History goes in the commit body.",
  tell: "a comment that restates a type, or names what changed",
  held: { review: "the read" },
  serves: "root/requirement/tenet-15",
});
// "Tiers depend only downward" is a principle held through the standards beneath it: the
// structure check, and the two lint rules that keep every edge visible to it.
const tierEdges = invariantOf({
  key: "structure-refuses-an-upward-edge",
  title: "Structure refuses an upward edge",
  rule: "Every package's dependencies point only at tiers below it, or at another domain from a domain.",
  tell: "structure refuses an edge",
  held: { check: structure, in: input(import.meta.url, "../tools/structure.mjs"), says: "structure" },
});
const noRequire = invariantOf({
  key: "no-require",
  title: "No require()",
  rule: "Code imports with a static import declaration, never require().",
  why: "A require() call is an edge structure cannot see.",
  tell: "lint reports `require() is refused`",
  held: { check: lint, in: input(import.meta.url, "../tools/lint/no-require.grit"), says: "lint (no-require)" },
});
const literalImport = invariantOf({
  key: "literal-dynamic-import",
  title: "A dynamic import names a literal",
  rule: "import() takes a string literal specifier only.",
  why: "A computed specifier is an edge structure cannot see.",
  tell: "lint reports `import() takes a string literal specifier only`",
  held: { check: lint, in: input(import.meta.url, "../tools/lint/literal-dynamic-import.grit"), says: "lint (literal-dynamic-import)" },
});
const tiers = invariantOf({
  key: "tiers-depend-only-downward",
  title: "Tiers depend only downward",
  rule: "A package depends only on tiers below it: db, platform, domain, then app.",
  why: "A domain may also depend on another domain, and nothing depends on tools. New code goes in the lowest tier that holds everything it reads.",
  tell: "structure refuses an edge",
  held: { standards: [tierEdges, noRequire, literalImport] },
  fix: procedureAddress("architecture", "restore-a-tier-edge"),
  serves: "root/requirement/tenet-6",
});
const io = invariantOf({
  key: "domains-do-no-io",
  title: "Domains do no I/O",
  rule: "Domain code reads no clock, randomness, file, network or environment.",
  why: "What it reads arrives as an argument from a higher tier, so a domain stays pure and its tests need no mocks.",
  tell: "a domain package reaching for a node built-in, the time or a random number",
  held: { check: structure, in: input(import.meta.url, "../tools/structure.mjs"), says: "structure (no @types/node in a domain, and the dependency allowlist); lint (no-clock-or-random)" },
  serves: "root/requirement/tenet-13",
});
const architectureInvariants = [deep, comments, tiers, io] as const;

const architecture = playbook({
  name: "architecture",
  description: "Use when changing a package boundary, a tier edge, an export or a comment under packages/ or apps/.",
  trigger: { paths: ["packages/**", "apps/**"] },
  satisfies: { rule: ["structural-fix"] },
  facts: doc(
    sectionOf(
      "Architecture",
      orient("area", "Area: code. Owner: the harness design."),
      summaryOf("contract", architectureInvariants),
      direct("new-case", "A case no invariant here covers is a gap: record it as the gaps standard says, with this standard as its home."),
    ),
  ),
  topics: [
    {
      name: "invariants",
      when: "a change touches a package boundary, a tier edge, an export or a comment",
      prose: standard({ title: "Architecture", invariants: architectureInvariants }),
    },
    {
      name: "restore-a-tier-edge",
      when: "structure refuses an edge",
      prose: procedure({
        title: "Restore a refused tier edge",
        outcome: "structure accepts every edge, by a move that keeps this standard's invariants.",
        steps: [
          "Name the edge structure refused, and the tier each end sits in.",
          { do: "Where a lower tier needs to know each domain, invert the registry: the lower tier declares its shape and each domain adds its entry.", why: "the dependency then points downward." },
          "Where an engine reads from a higher tier, take what it reads as an argument, passed in by the caller.",
          "Where two packages share code neither tier can reach, move it down to the lowest tier both depend on.",
          { do: "Any other move keeps this invariant and these standards; record one not listed here as a gap.", why: "a move the standard does not list is a case it does not cover." },
        ],
        check: "`structure` passes.",
      }),
    },
  ],
});

const refusalRestored = invariantOf({
  key: "a-refusal-is-restored",
  title: "A refusal is restored, never bypassed",
  rule: "When a check refuses a change, restore what it protects in your own change.",
  why: "Never edit a structure or harness file to make a check pass.",
  tell: "a fix that touches tools/, .temper/, .moon/ or a check's config",
  held: { review: "settings ask before structure and harness edits" },
});
const parkAtAWall = invariantOf({
  key: "park-only-at-a-wall",
  title: "Park only at a wall",
  rule: "Park only when no move keeps the invariant, and name the command that proved it.",
  tell: "a park that names no command, or one a listed move would have resolved",
  held: "none",
});

const gaps = playbook({
  name: "gaps",
  description: "Use when a choice you are making has no standard behind it, or you resolved a refusal with a move no standard lists.",
  facts: doc(sectionOf("Gaps", orient("area", "Area: harness. Owner: the harness design."), summaryOf("contract", [refusalRestored, parkAtAWall]))),
  topics: [
    { name: "invariants", when: "a check refused a change, or you are about to park", prose: standard({ title: "Gaps", invariants: [refusalRestored, parkAtAWall] }) },
    {
      name: "writing-a-gap-record",
      when: "a choice you are making has no standard behind it",
      prose: procedure({
        title: "Writing a gap record",
        outcome: "one record the next plan tick drains, naming the missing sentence, its standard and its case.",
        steps: [
          { do: "Pick the file: a build tick writes its own note; any other session creates an inbox record.", why: "a build tick may touch only the note its own tag names." },
          { do: "Open with `# <the missing rule>`, worded as it would read in the standard.", why: "the plan tick turns the title into the amendment." },
          "Below it, name the standard it belongs in, the case, and whether it blocked the work.",
          { do: "Keep the record under 2,000 bytes.", why: "that is flume's record cap." },
        ],
        check: "the record names a standard and a case, and is under 2,000 bytes.",
      }),
    },
  ],
});

export default harness({
  require: {
    "structural-fix": { prose: "a change that meets a structural refusal finds the standard naming the sanctioned moves" },
    "tenet-6": requirement({ prose: "Every fact has exactly one home.", required: false }),
    "tenet-13": requirement({ prose: "Modules are deep.", required: false }),
    "tenet-14": requirement({ prose: "Information is hidden behind the interface that owns it.", required: false }),
    "tenet-15": requirement({ prose: "Every change leaves the system looking designed that way.", required: false }),
  },
  members: [structure, knip, lint, ...architecture.members, ...gaps.members],
  admit: admission(),
  expect: [
    ...vocabularyContracts,
    // An invariant rests on two tenets or more: each `serves` element is one outgoing edge.
    { kind: invariant, clauses: [clause(degree({ outgoing: { min: 2 }, fields: ["serves"] }), { severity: "advisory" })] },
  ],
});
"#;

fn cascade_standards(label: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let (harness, into) = common::wire_sdk_harness(label, CASCADE_STANDARDS);
    common::write_sibling(&harness, "tools/structure.mjs", "export {};\n");
    common::write_sibling(&harness, "tools/knip.mjs", "export {};\n");
    write_lint_rules(&harness);
    (harness, into)
}

/// The lint runner and the two Grit rules (Cascade `tools/lint/`) its standards are held by.
fn write_lint_rules(harness: &std::path::Path) {
    common::write_sibling(harness, "tools/lint.mjs", "export {};\n");
    common::write_sibling(
        harness,
        "tools/lint/no-require.grit",
        "`require($arg)` where {\n  register_diagnostic(span=$arg, message=\"require() is refused: use a static import declaration. (architecture: Tiers depend only downward)\", severity=\"error\")\n}\n",
    );
    common::write_sibling(
        harness,
        "tools/lint/literal-dynamic-import.grit",
        "`import($spec)` where {\n  not $spec <: string(),\n  register_diagnostic(span=$spec, message=\"import() takes a string literal specifier only. (architecture: Tiers depend only downward)\", severity=\"error\")\n}\n",
    );
}

/// The `[[declaration.nested_member]]` row the lock carries for `key` in `host`.
fn nested_row(lock: &str, host: &str, key: &str) -> String {
    lock.split("[[declaration.nested_member]]")
        .find(|row| {
            row.contains(&format!("host = \"{host}\"")) && row.contains(&format!("key = \"{key}\""))
        })
        .unwrap_or_else(|| panic!("the lock carries `{host}` `{key}`: {lock}"))
        .to_string()
}

const CASCADE_TOPIC: &str = "skill:architecture/supporting-doc/invariants";

#[test]
fn the_cascade_tiers_invariant_emits_with_its_three_standards_beneath_it_and_three_through_edges_on_its_lock_row()
 {
    let (harness, into) = cascade_standards("cascade-tiers-ladder");
    emitted(&into);
    let topic = read(&harness, ".claude/skills/architecture/invariants.md");
    let principle = topic
        .find("## Tiers depend only downward")
        .expect("the principle heads its ladder");
    for standard in [
        "### Structure refuses an upward edge",
        "### No require()",
        "### A dynamic import names a literal",
    ] {
        let at = topic
            .find(standard)
            .unwrap_or_else(|| panic!("`{standard}` sits a heading deeper: {topic}"));
        assert!(
            at > principle,
            "`{standard}` follows its principle: {topic}"
        );
    }
    assert!(
        topic.contains("**Held by:** the 3 standards beneath it."),
        "the principle names what holds it: {topic}"
    );

    let lock = read(&harness, ".temper/lock.toml");
    let row = nested_row(&lock, CASCADE_TOPIC, "tiers-depend-only-downward");
    let through = format!(
        "through = [\"{CASCADE_TOPIC}/invariant/structure-refuses-an-upward-edge\", \
         \"{CASCADE_TOPIC}/invariant/no-require\", \"{CASCADE_TOPIC}/invariant/literal-dynamic-import\"]"
    );
    assert!(
        row.contains(&through),
        "three through edges by address: {row}"
    );
    assert!(row.contains("held = \"standards\""), "{row}");

    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "every through edge resolves at check: {findings:?}");
}

#[test]
fn deleting_a_lint_rule_file_a_cascade_standard_is_held_by_refuses_emit() {
    let (harness, into) = cascade_standards("cascade-tiers-rule-gone");
    std::fs::remove_file(harness.join("tools/lint/no-require.grit")).unwrap();
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("the standard's holder names a file that is gone");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("no-require.grit"),
        "the refusal names the rule file: {rendered}"
    );
}

#[test]
fn a_standard_held_by_none_reports_on_the_standard_never_on_the_principle() {
    let (harness, into) = cascade_standards_edited(
        "cascade-tiers-standard-unheld",
        r#"held: { check: lint, in: input(import.meta.url, "../tools/lint/no-require.grit"), says: "lint (no-require)" },"#,
        r#"held: "none","#,
    );
    emitted(&into);
    let (findings, _) = common::check_harness(&harness);
    let unheld: Vec<_> = findings
        .iter()
        .filter(|line| line.contains("invariant.deny.held"))
        .collect();
    assert!(
        unheld
            .iter()
            .any(|line| line.contains("invariant/no-require")),
        "the unheld standard reports where it stands: {findings:?}"
    );
    assert!(
        !unheld
            .iter()
            .any(|line| line.contains("tiers-depend-only-downward")),
        "never on the principle above it: {findings:?}"
    );
}

#[test]
fn a_standard_whose_edge_leads_back_to_its_principle_refuses_emit() {
    let (_harness, into) = cascade_standards_edited(
        "cascade-tiers-cycle",
        r#"held: { check: structure, in: input(import.meta.url, "../tools/structure.mjs"), says: "structure" },"#,
        r#"held: { standards: ["skill:architecture/supporting-doc/invariants/invariant/tiers-depend-only-downward"] },"#,
    );
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("nothing would hold the cycle");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("lead back to it") && rendered.contains("tiers-depend-only-downward"),
        "the refusal names the cycle: {rendered}"
    );
}

fn emitted(into: &std::path::Path) {
    temper::drift::emit_program(into, temper::drift::EmitOptions::default())
        .expect("the consumer's program emits");
}

fn read(harness: &std::path::Path, path: &str) -> String {
    std::fs::read_to_string(harness.join(path)).unwrap_or_else(|err| panic!("{path}: {err}"))
}

#[test]
fn cascade_standards_are_written_in_the_vocabulary_and_check_clean_but_for_the_unheld_one() {
    let (harness, into) = cascade_standards("cascade-standards");
    emitted(&into);

    let rule = read(&harness, ".claude/rules/architecture.md");
    assert!(
        rule.contains("# Architecture\n\nArea: code. Owner: the harness design.\n\n- A package has few exports"),
        "the rule carries the summary derived from the invariants: {rule}"
    );
    let topic = read(&harness, ".claude/skills/architecture/invariants.md");
    assert!(
        topic.contains("## Tiers depend only downward")
            && topic.contains("**Fix:** [restore-a-tier-edge](restore-a-tier-edge.md)."),
        "an invariant nests under its standard's title and links its fix: {topic}"
    );
    let procedure = read(&harness, ".claude/skills/gaps/writing-a-gap-record.md");
    assert!(
        procedure
            .contains("4. Keep the record under 2,000 bytes.\n   Why: that is flume's record cap."),
        "a step is numbered by position and carries its why: {procedure}"
    );

    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "every edge resolves at check: {findings:?}");
    let unheld: Vec<_> = findings
        .iter()
        .filter(|line| line.contains("invariant.deny.held"))
        .collect();
    assert_eq!(
        unheld.len(),
        1,
        "only the unheld invariant reports: {findings:?}"
    );
    assert!(unheld[0].contains("park-only-at-a-wall"), "{}", unheld[0]);
    assert!(
        !findings.iter().any(|line| line.contains("tool.degree")),
        "each check tool is reached by the holder edges naming it: {findings:?}"
    );

    // The two tenets "Modules are deep" rests on travel as one list leaf, in authored
    // order, and each element is an edge: it meets a two-edge degree bound only because
    // both elements count, while every invariant serving one tenet or none reports.
    let lock = read(&harness, ".temper/lock.toml");
    assert!(
        lock.contains(r#"serves = ["root/requirement/tenet-13", "root/requirement/tenet-14"]"#),
        "the list rides the lock as a list, never a delimited string: {lock}"
    );
    let thin: Vec<_> = findings
        .iter()
        .filter(|line| line.contains("invariant.degree"))
        .collect();
    assert!(
        !thin.iter().any(|line| line.contains("modules-are-deep")),
        "both elements count toward degree: {findings:?}"
    );
    assert!(
        thin.iter()
            .any(|line| line.contains("tiers-depend-only-downward")),
        "the degree clause is live: an invariant serving one tenet reports: {findings:?}"
    );
}

/// The standards with one edit to the program text.
fn cascade_standards_edited(
    label: &str,
    from: &str,
    to: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    cascade_standards_with(label, &[(from, to)])
}

/// The standards with each edit applied to the program text in turn.
fn cascade_standards_with(
    label: &str,
    edits: &[(&str, &str)],
) -> (std::path::PathBuf, std::path::PathBuf) {
    let mut program = CASCADE_STANDARDS.to_string();
    for (from, to) in edits {
        assert!(program.contains(from), "the fixture spells `{from}`");
        program = program.replace(from, to);
    }
    let (harness, into) = common::wire_sdk_harness(label, &program);
    common::write_sibling(&harness, "tools/structure.mjs", "export {};\n");
    common::write_sibling(&harness, "tools/knip.mjs", "export {};\n");
    write_lint_rules(&harness);
    (harness, into)
}

#[test]
fn a_playbook_whose_only_topic_is_a_standard_points_to_a_standard_not_a_procedure() {
    // The gaps playbook with its procedure topic dropped: an invariants topic alone, as
    // Cascade's own architecture skill routes to.
    let (harness, into) = cascade_standards_edited(
        "cascade-standard-only-pointer",
        "  ],\n});\n\nexport default harness",
        "  ].slice(0, 1),\n});\n\nexport default harness",
    );
    emitted(&into);
    let gaps = read(&harness, ".claude/rules/gaps.md");
    assert!(
        gaps.ends_with(
            "For a standard in this area, use the `gaps` skill: it routes to one topic per standard.\n"
        ),
        "the pointer names the one form its topics take: {gaps}"
    );
    assert!(!gaps.contains("procedure"), "{gaps}");
    let architecture = read(&harness, ".claude/rules/architecture.md");
    assert!(
        architecture.contains(
            "For a procedure or standard in this area, use the `architecture` skill: it routes to one topic per procedure or standard."
        ),
        "a standard beside a procedure names both: {architecture}"
    );
    let topic = read(&harness, ".claude/skills/gaps/invariants.md");
    assert!(
        topic.contains("**Tell:** a park that names no command, or one a listed move would have resolved\n\n**Held by:**"),
        "the tell and the holder are separate paragraphs: {topic}"
    );
}

/// Cascade's area and owner as its own embedded kind, declared and admitted on the rule
/// beside the vocabulary's `admission()`: the vocabulary carries no field temper never
/// acts on, so the consumer's classification of its areas is a consumer kind its own
/// `enumOf` clause judges. Each edit replaces the prose orientation that spelled them.
fn cascade_scoped(
    label: &str,
    architecture_area: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let declare = r#"import { clause, degree, enumOf, harness, input, kind, embeddedMemberValue, requirement, tool } from "@dtmd/temper";
import { rule } from "@dtmd/temper/claude-code";

const scope = kind<{ area: string; owner: string }>(
  { name: "scope", locus: { kind: "embedded" }, unitShape: "file", leaves: { area: true, owner: true } },
  { render: (value) => `Area: ${value.leaves.area ?? ""}. Owner: ${value.leaves.owner ?? ""}.` },
);
const scoped = (area: string, owner: string) =>
  embeddedMemberValue({ kind: scope, key: "scope", leaves: { area, owner } });"#;
    let architecture = format!("scoped(\"{architecture_area}\", \"the harness design\")");
    cascade_standards_with(
        label,
        &[
            (
                r#"import { clause, degree, harness, input, requirement, tool } from "@dtmd/temper";"#,
                declare,
            ),
            (
                r#"orient("area", "Area: code. Owner: the harness design.")"#,
                &architecture,
            ),
            (
                r#"orient("area", "Area: harness. Owner: the harness design.")"#,
                r#"scoped("harness", "the harness design")"#,
            ),
            (
                "admit: admission(),",
                "admit: [...admission(), { host: rule, admits: [scope] }],",
            ),
            (
                "  expect: [\n    ...vocabularyContracts,",
                "  expect: [\n    ...vocabularyContracts,\n    { kind: scope, clauses: [clause(enumOf(\"area\", [\"harness\", \"code\", \"product\"]), { severity: \"required\" })] },",
            ),
        ],
    )
}

/// The `scope` findings `check` reports on the harness.
fn scope_findings(harness: &std::path::Path) -> Vec<String> {
    let (findings, _) = common::check_harness(harness);
    findings
        .into_iter()
        .filter(|line| line.contains("title=scope."))
        .collect()
}

#[test]
fn a_consumer_scope_kind_beside_the_vocabulary_renders_its_line_in_a_playbooks_facts() {
    let (harness, into) = cascade_scoped("cascade-scope-renders", "code");
    emitted(&into);
    let architecture = read(&harness, ".claude/rules/architecture.md");
    assert!(
        architecture.contains("Area: code. Owner: the harness design."),
        "the consumer's node renders its line in the rule: {architecture}"
    );
    let gaps = read(&harness, ".claude/rules/gaps.md");
    assert!(
        gaps.contains("Area: harness. Owner: the harness design."),
        "{gaps}"
    );
    let lock = read(&harness, ".temper/lock.toml");
    let row = nested_row(&lock, "rule:architecture", "scope");
    assert!(
        row.contains("area = \"code\"") && row.contains("owner = \"the harness design\""),
        "the lock row carries area and owner as leaves: {row}"
    );
    let findings = scope_findings(&harness);
    assert!(
        findings.is_empty(),
        "an area inside the set draws nothing: {findings:?}"
    );
}

#[test]
fn an_enum_clause_reports_a_consumer_scope_whose_area_is_outside_the_set() {
    let (harness, into) = cascade_scoped("cascade-scope-enum", "infra");
    emitted(&into);
    let findings = scope_findings(&harness);
    assert!(
        findings
            .iter()
            .any(|line| line.contains("architecture") && line.contains("infra")),
        "the clause reports the architecture scope by its area: {findings:?}"
    );
    assert!(
        !findings.iter().any(|line| line.contains("rule:gaps")),
        "the in-set scope draws nothing: {findings:?}"
    );
}

#[test]
fn a_list_element_naming_no_tenet_refuses_emit_by_its_own_address() {
    let (_harness, into) = cascade_standards_edited(
        "cascade-rests-dangling",
        r#""root/requirement/tenet-14"]"#,
        r#""root/requirement/tenet-99"]"#,
    );
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("one dangling element is one dangling edge");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("edge field `serves` names `root/requirement/tenet-99`")
            && rendered.contains("resolves to no composed member"),
        "the refusal names the element, not the list: {rendered}"
    );
}

#[test]
fn dropping_a_list_element_drops_one_edge_from_its_degree() {
    let (harness, into) = cascade_standards_edited(
        "cascade-rests-dropped",
        r#"serves: ["root/requirement/tenet-13", "root/requirement/tenet-14"],"#,
        r#"serves: ["root/requirement/tenet-13"],"#,
    );
    emitted(&into);
    let (findings, _) = common::check_harness(&harness);
    assert!(
        findings
            .iter()
            .any(|line| line.contains("invariant.degree") && line.contains("modules-are-deep")),
        "one element left is one edge, under the bound: {findings:?}"
    );
}

#[test]
fn a_lock_whose_list_names_no_tenet_fails_check_on_that_element() {
    let (harness, into) = cascade_standards("cascade-rests-lock-dangling");
    emitted(&into);
    let lock = harness.join(".temper/lock.toml");
    let committed = std::fs::read_to_string(&lock).unwrap();
    let listed = r#"serves = ["root/requirement/tenet-13", "root/requirement/tenet-14"]"#;
    assert!(committed.contains(listed), "the lock carries the list");
    std::fs::write(
        &lock,
        committed.replace(
            listed,
            r#"serves = ["root/requirement/tenet-13", "root/requirement/tenet-99"]"#,
        ),
    )
    .unwrap();
    let (findings, ok) = common::check_harness(&harness);
    assert!(!ok, "the engine resolves each element: {findings:?}");
    assert!(
        findings.iter().any(|line| line.contains("tenet-99")),
        "the finding names the dangling element: {findings:?}"
    );
}

/// Cascade's standards with its tenets as a kind it declares, composed in its memory: no
/// requirement stands for a tenet, and each invariant cites the tenets it rests on by a
/// mention in its `why` rather than a `serves` edge.
fn cascade_tenets(label: &str, composed: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let declare = r#"import { blocks, embeddedMemberValue, harness, input, kind, mentionOf, text, tool, type Mentionable } from "@dtmd/temper";
import { memory } from "@dtmd/temper/claude-code";

const tenet = kind<{ number: string; words: string }>(
  { name: "tenet", locus: { kind: "embedded" }, unitShape: "file", leaves: { number: true, words: true } },
  { render: (value) => `${value.leaves.number ?? ""}. ${value.leaves.words ?? ""}` },
);
const tenets = [
  ["6", "Every fact has exactly one home."],
  ["13", "Modules are deep."],
  ["14", "Information is hidden behind the interface that owns it."],
  ["15", "Every change leaves the system looking designed that way."],
].map(([number, words]) => embeddedMemberValue({ kind: tenet, key: `tenet-${number}`, leaves: { number, words } }));
const claude = memory({ name: "CLAUDE", prose: blocks(text`# Tenets`, ...COMPOSED) });
const cite = (number: string): Mentionable => ({
  ...mentionOf(claude, tenets.find((value) => value.leaves.number === number)!),
  display: `tenet ${number}`,
});"#
        .replace("COMPOSED", composed);
    cascade_standards_with(
        label,
        &[
            (
                r#"import { clause, degree, harness, input, requirement, tool } from "@dtmd/temper";"#,
                &declare,
            ),
            (
                r#"a package boundary exists only where a dependency direction must hold.","#,
                r#"a package boundary exists only where a dependency direction must hold. Rests on ${cite("13")} and ${cite("14")}.`,"#,
            ),
            (r#"why: "A caller passes"#, "why: text`A caller passes"),
            (
                "  serves: [\"root/requirement/tenet-13\", \"root/requirement/tenet-14\"],\n",
                "",
            ),
            (
                r#"History goes in the commit body.","#,
                r#"History goes in the commit body. Rests on ${cite("15")}.`,"#,
            ),
            (r#"why: "TSDoc goes"#, "why: text`TSDoc goes"),
            ("  serves: \"root/requirement/tenet-15\",\n", ""),
            (
                r#"why: "A domain may also depend on another domain, and nothing depends on tools. New code goes in the lowest tier that holds everything it reads.","#,
                r#"why: text`A domain may also depend on another domain, and nothing depends on tools. New code goes in the lowest tier that holds everything it reads. Rests on ${cite("6")}.`,"#,
            ),
            (
                "  fix: procedureAddress(\"architecture\", \"restore-a-tier-edge\"),\n  serves: \"root/requirement/tenet-6\",",
                "  fix: procedureAddress(\"architecture\", \"restore-a-tier-edge\"),",
            ),
            (
                r#"why: "What it reads arrives as an argument from a higher tier, so a domain stays pure and its tests need no mocks.","#,
                r#"why: text`What it reads arrives as an argument from a higher tier, so a domain stays pure and its tests need no mocks. Rests on ${cite("13")}.`,"#,
            ),
            ("  serves: \"root/requirement/tenet-13\",\n", ""),
            (
                r#"    "tenet-6": requirement({ prose: "Every fact has exactly one home.", required: false }),
    "tenet-13": requirement({ prose: "Modules are deep.", required: false }),
    "tenet-14": requirement({ prose: "Information is hidden behind the interface that owns it.", required: false }),
    "tenet-15": requirement({ prose: "Every change leaves the system looking designed that way.", required: false }),
"#,
                "",
            ),
            (
                "members: [structure, knip, lint,",
                "members: [claude, structure, knip, lint,",
            ),
            (
                "admit: admission(),",
                "admit: [...admission(), { host: memory, admits: [tenet], prose: true }],",
            ),
            (
                r#"    // An invariant rests on two tenets or more: each `serves` element is one outgoing edge.
    { kind: invariant, clauses: [clause(degree({ outgoing: { min: 2 }, fields: ["serves"] }), { severity: "advisory" })] },
"#,
                "",
            ),
        ],
    )
}

#[test]
fn a_cascade_invariant_citing_a_composed_tenet_by_mention_emits_and_the_topic_renders_the_citation_from_the_tenet()
 {
    let (harness, into) = cascade_tenets("cascade-tenets-cited", "tenets");
    emitted(&into);
    let topic = read(&harness, ".claude/skills/architecture/invariants.md");
    for citation in [
        "dependency direction must hold. Rests on tenet 13 and tenet 14.",
        "History goes in the commit body. Rests on tenet 15.",
        "holds everything it reads. Rests on tenet 6.",
        "its tests need no mocks. Rests on tenet 13.",
    ] {
        assert!(
            topic.contains(citation),
            "`{citation}` renders from its tenet: {topic}"
        );
    }
    assert!(
        !topic.contains("memory:CLAUDE"),
        "a citation renders its display, never its address: {topic}"
    );
    let memory = read(&harness, "CLAUDE.md");
    assert!(
        memory.contains("6. Every fact has exactly one home."),
        "the tenet renders in the host that composes it: {memory}"
    );
    let lock = read(&harness, ".temper/lock.toml");
    assert!(
        lock.contains(&format!(
            "[[declaration.mention]]\nmember = \"{CASCADE_TOPIC}/invariant/tiers-depend-only-downward/why\"\ntarget = \"memory:CLAUDE/tenet/tenet-6\""
        )),
        "the lock carries the citation as the edge it is: {lock}"
    );
    assert!(
        !lock.contains("root/requirement/tenet"),
        "no invariant serves a tenet: {lock}"
    );
}

#[test]
fn cascade_standards_with_tenets_as_a_cited_kind_report_no_requirement_count_finding_for_any_tenet()
{
    let (harness, into) = cascade_tenets("cascade-tenets-no-fill", "tenets");
    emitted(&into);
    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "every citation resolves at check: {findings:?}");
    assert!(
        !findings
            .iter()
            .any(|line| line.contains("requirement.count")),
        "a tenet is no requirement, so nothing reports it unfilled: {findings:?}"
    );
}

#[test]
fn an_invariant_citing_a_tenet_that_is_not_composed_refuses_emit_naming_the_dangling_mention() {
    let (_harness, into) = cascade_tenets(
        "cascade-tenets-dangling",
        "tenets.filter((value) => value.key !== \"tenet-15\")",
    );
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("a citation of a tenet no host composes dangles");
    let rendered = format!("{err:?}");
    assert!(
        rendered
            .contains("mention of `memory:CLAUDE/tenet/tenet-15` resolves to no declared value"),
        "the refusal names the dangling mention: {rendered}"
    );
}

/// Cascade's manifesto, read in place: a preamble, then two sections of tenets.
const CASCADE_MANIFESTO: &str = "# The Cascade manifesto\n\nWhat the code is for, and how it stays that way.\n\n## Tenets of design\n\n### 1. Every fact has exactly one home\n\nA second copy is a fact waiting to disagree.\n\n### 5. Fix the class, not the instance\n\nA defect fixed once recurs in its siblings.\n\n## Tenets of practice\n\n### 13. Modules are deep\n\nFew exports, each hiding a decision.\n";

/// Cascade's standards beside an `at`-locus `manifesto` layout kind over `MANIFESTO.md`,
/// its tenets each a member of a collection, and "Modules are deep" citing
/// `manifesto:MANIFESTO/<below>` in its `why`.
fn cascade_manifesto(label: &str, below: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let declare = r#"import { clause, degree, harness, input, kind, requirement, text, tool } from "@dtmd/temper";

const tenet = kind({ name: "tenet", locus: { kind: "embedded" }, unitShape: "file" });
const manifesto = kind({
  name: "manifesto",
  locus: { kind: "at", root: ".", glob: "MANIFESTO.md" },
  unitShape: "file",
  registration: [],
  content: {
    regions: [
      { region: "prose" },
      { region: "collection", memberKind: "tenet" },
      { region: "collection", memberKind: "tenet" },
    ],
  },
});"#;
    let cite = format!(
        r#"why: text`A caller passes what it knows and gets back what it needs; a function that only forwards its arguments is removed, and a package boundary exists only where a dependency direction must hold. Rests on ${{{{ address: "manifesto:MANIFESTO/{below}", display: "tenet 5" }}}}.`,"#
    );
    let (harness, into) = cascade_standards_with(
        label,
        &[
            (
                r#"import { clause, degree, harness, input, requirement, tool } from "@dtmd/temper";"#,
                declare,
            ),
            (
                r#"why: "A caller passes what it knows and gets back what it needs; a function that only forwards its arguments is removed, and a package boundary exists only where a dependency direction must hold.","#,
                &cite,
            ),
            (
                "members: [structure, knip, lint,",
                "members: [manifesto({ name: \"MANIFESTO\" }), structure, knip, lint,",
            ),
            (
                "admit: admission(),",
                "admit: [...admission(), { host: manifesto, admits: [tenet] }],",
            ),
        ],
    );
    common::write_sibling(&harness, "MANIFESTO.md", CASCADE_MANIFESTO);
    (harness, into)
}

#[test]
fn an_invariant_citing_a_tenet_of_a_manifesto_read_in_place_emits_renders_the_citation_and_checks_clean()
 {
    let (harness, into) = cascade_manifesto(
        "cascade-manifesto-cited",
        "tenet/5-fix-the-class-not-the-instance",
    );
    emitted(&into);
    let topic = read(&harness, ".claude/skills/architecture/invariants.md");
    assert!(
        topic.contains("a dependency direction must hold. Rests on tenet 5."),
        "the citation renders its display: {topic}"
    );
    assert!(
        !topic.contains("manifesto:MANIFESTO"),
        "a citation renders its display, never its address: {topic}"
    );
    let lock = read(&harness, ".temper/lock.toml");
    assert!(
        lock.contains(&format!(
            "[[declaration.mention]]\nmember = \"{CASCADE_TOPIC}/invariant/modules-are-deep/why\"\ntarget = \"manifesto:MANIFESTO/tenet/5-fix-the-class-not-the-instance\""
        )),
        "the citation rides the lock as the edge it is: {lock}"
    );
    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "the in-place tenet resolves at check: {findings:?}");
    assert!(
        !findings.iter().any(|line| line.contains("manifesto:")),
        "nothing reports the citation: {findings:?}"
    );
}

#[test]
fn an_invariant_citing_a_tenet_the_in_place_manifesto_does_not_carry_emits_and_check_reports_a_dangling_mention()
 {
    let (harness, into) = cascade_manifesto(
        "cascade-manifesto-dangling",
        "tenet/7-a-tenet-never-written",
    );
    emitted(&into);
    let (findings, ok) = common::check_harness(&harness);
    assert!(!ok, "a dangling mention is an error: {findings:?}");
    assert!(
        findings.iter().any(|line| line.starts_with("::error")
            && line.contains(
                "mentions `manifesto:MANIFESTO/tenet/7-a-tenet-never-written`, which resolves to no member"
            )),
        "check names the dangling mention: {findings:?}"
    );
}

#[test]
fn an_invariant_citing_an_in_place_manifesto_address_with_an_undeclared_kind_refuses_at_emit() {
    let (_harness, into) = cascade_manifesto(
        "cascade-manifesto-misspelled",
        "tenat/5-fix-the-class-not-the-instance",
    );
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("a kind the program never declares is the program's own error");
    // The report wraps its lines, so the words are read rejoined.
    let rendered = format!("{err:?}")
        .split_whitespace()
        .filter(|word| *word != "│")
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        rendered.contains(
            "mention of `manifesto:MANIFESTO/tenat/5-fix-the-class-not-the-instance` resolves to no declared value"
        ),
        "the refusal names the misspelled address: {rendered}"
    );
}

#[test]
fn deleting_the_tool_that_holds_an_invariant_refuses_emit() {
    let (harness, into) = cascade_standards("cascade-standards-holder-gone");
    std::fs::remove_file(harness.join("tools/structure.mjs")).unwrap();
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("the holder's tool names a file that is gone");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("structure.mjs"),
        "the refusal names the holder: {rendered}"
    );
}

#[test]
fn a_fix_edge_naming_no_procedure_refuses_emit() {
    let program = CASCADE_STANDARDS.replace(
        r#"procedureAddress("architecture", "restore-a-tier-edge")"#,
        r#"procedureAddress("architecture", "invariants")"#,
    );
    let (harness, into) = common::wire_sdk_harness("cascade-standards-fix-dangles", &program);
    common::write_sibling(&harness, "tools/structure.mjs", "export {};\n");
    common::write_sibling(&harness, "tools/knip.mjs", "export {};\n");
    write_lint_rules(&harness);
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("the invariants topic holds no procedure for the fix edge to reach");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("edge field `fix`")
            && rendered.contains("resolves to no composed member"),
        "the refusal names the fix edge: {rendered}"
    );
}

#[test]
fn an_invariant_placed_in_the_always_on_rule_refuses_emit() {
    let program = CASCADE_STANDARDS.replace(
        r#"summaryOf("contract", architectureInvariants),"#,
        r#"io,"#,
    );
    let (harness, into) = common::wire_sdk_harness("cascade-standards-misplaced", &program);
    common::write_sibling(&harness, "tools/structure.mjs", "export {};\n");
    common::write_sibling(&harness, "tools/knip.mjs", "export {};\n");
    write_lint_rules(&harness);
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("the admission keeps depth out of the rule");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("`invariant`") && rendered.contains("`rule`"),
        "the refusal names the node and the host: {rendered}"
    );
}

/// One of Cascade's spec invariants, read off its domain document: the same invariant node
/// type a standard composes, its holder an edge slot naming the test runner's tool.
const CASCADE_SPEC: &str = r#"
import { clause, harness, kind, required, tool } from "@dtmd/temper";
import { invariant, vocabularyContracts } from "@dtmd/temper/patterns";

const vitest = tool({ file: "tools/vitest.mjs", name: "vitest" });

export const domain = kind<{ intent?: string; fence?: string }>({
  name: "domain",
  locus: { kind: "at", root: "spec", glob: "domains/*.md" },
  format: "yaml-frontmatter",
  unitShape: "file",
  registration: [],
  content: {
    regions: [
      { region: "field", slot: "intent" },
      { region: "field", slot: "fence" },
      { region: "collection", memberKind: "invariant" },
    ],
  },
  leaves: { intent: true, fence: true },
});

export default harness({
  members: [vitest, domain({ name: "example" })],
  admit: [{ host: domain, admits: [invariant] }],
  // A product invariant names the check that holds it: the spec's own floor.
  expect: [...vocabularyContracts, { kind: invariant, clauses: [clause(required("check"), { severity: "required" })] }],
});
"#;

const CLAMP_SPEC: &str = "---\npackage: \"@cascade/example\"\n---\n\n## Intent\n\nThe example domain proves the tier structure accepts a domain package.\n\n## Fence\n\nNo behaviour beyond clamp; no product meaning.\n\n## Invariants\n\n### Clamp stays within its bounds\n\n#### Rule\n\n`clamp(value, low, high)` returns a number no lower than `low` and no higher than `high`.\n\n#### Holder\n\n`packages/domains/example/tests/clamp.test.ts`, \"clamp stays within its bounds\".\n\n#### Check\n\nroot/tool/vitest\n";

fn cascade_spec(label: &str, spec: &str) -> std::path::PathBuf {
    let (harness, into) = common::wire_sdk_harness(label, CASCADE_SPEC);
    common::write_sibling(&harness, "tools/vitest.mjs", "export {};\n");
    common::write_sibling(&harness, "spec/domains/example.md", spec);
    emitted(&into);
    harness
}

#[test]
fn a_cascade_spec_invariant_is_the_same_node_read_off_its_document_with_its_test_runner_edge() {
    let harness = cascade_spec("cascade-spec", CLAMP_SPEC);
    let (findings, ok) = common::check_harness(&harness);
    assert!(
        ok,
        "the spec invariant's holder edge resolves: {findings:?}"
    );
    assert!(
        !findings.iter().any(|line| line.contains("tool.degree")),
        "the spec invariant's edge reaches the test runner: {findings:?}"
    );
}

#[test]
fn a_spec_invariant_naming_no_runner_or_none_at_all_fails_check() {
    let dangling = cascade_spec(
        "cascade-spec-dangling",
        &CLAMP_SPEC.replace("root/tool/vitest", "root/tool/jest"),
    );
    let (findings, ok) = common::check_harness(&dangling);
    assert!(!ok, "a holder edge naming no tool fails: {findings:?}");
    assert!(
        findings.iter().any(|line| line.contains("root/tool/jest")),
        "the finding names the dangling holder: {findings:?}"
    );

    let unheld = cascade_spec(
        "cascade-spec-unheld",
        CLAMP_SPEC.split("\n#### Check").next().unwrap(),
    );
    let (findings, ok) = common::check_harness(&unheld);
    assert!(!ok, "the spec's floor demands a holder: {findings:?}");
    assert!(
        findings
            .iter()
            .any(|line| line.contains("invariant.required.check")),
        "{findings:?}"
    );
}

/// flume's platform facts: each an external fact with its source, a topic of its own, and
/// the rule carrying their claims as a summary.
const FLUME_FACTS: &str = r#"
import { harness } from "@dtmd/temper";
import { admission, doc, factOf, orient, playbook, sectionOf, summaryOf, vocabularyContracts } from "@dtmd/temper/patterns";

const facts = [
  factOf({
    key: "git-pathspecs",
    claim: "Git pathspecs over-match, and the literal spelling depends on position",
    detail: "A pathspec is matched literally first and then as a glob, so a name carrying a metacharacter matches itself and every glob sibling. Compose git's pathspecs at one spelling and pin the over-match case, not the matched one.",
    source: "git-scm.com/docs/gitglossary, \"pathspec\"; `ls-tree --literal-pathspecs` exits 129, observed on git 2.43.",
  }),
  factOf({
    key: "name-max",
    claim: "Filesystem `NAME_MAX` is 255, and scaffolding eats into it",
    detail: "Any identifier that becomes a filename leaves room for whatever wraps it. Size the bound off the tightest consumer, compute it at that writer, and pin it with the longest input the schema accepts.",
    source: "UNVERIFIED: shared across ext4, APFS and NTFS by their documented limits.",
  }),
  factOf({
    key: "chai-truncation",
    claim: "chai truncates an inspected value in an assertion message at 40 characters",
    detail: "A verdict whose detail must name several sites passes its rendering twice: as the compared value and as the message.",
    source: "Measured on vitest 2.1.9.",
  }),
] as const;

const platformFacts = playbook({
  name: "platform-facts",
  description: "Facts about the toolchain and host OS this repository has paid to learn, one per topic. Use before writing code that spawns a process, composes a path or reads a tool's output.",
  trigger: { paths: ["src/**", "tests/**"] },
  satisfies: { rule: ["platform-knowledge"], skill: ["platform-knowledge"] },
  facts: doc(
    sectionOf(
      "Platform facts",
      orient("about", "Facts about the toolchain and the host OS that this repo has already paid to learn. Each is external, so no test can pin it."),
      summaryOf("facts", facts),
    ),
  ),
  topics: facts.map((fact) => ({ name: fact.value.key, when: `the work meets ${fact.value.key}`, prose: doc(fact) })),
});

export default harness({
  require: { "platform-knowledge": { prose: "a session writing code that meets the platform finds the facts this repository has paid to learn" } },
  members: [...platformFacts.members],
  admit: admission(),
  expect: [...vocabularyContracts],
});
"#;

#[test]
fn flume_platform_facts_are_cited_nodes_one_topic_each_with_their_claims_summarized() {
    let (harness, into) = common::wire_sdk_harness("flume-facts", FLUME_FACTS);
    emitted(&into);
    let rule = read(&harness, ".claude/rules/platform-facts.md");
    assert!(
        rule.contains(
            "- chai truncates an inspected value in an assertion message at 40 characters"
        ),
        "the rule summarizes each claim: {rule}"
    );
    let topic = read(&harness, ".claude/skills/platform-facts/chai-truncation.md");
    assert!(
        topic.contains("# chai truncates")
            && topic.ends_with("**Source:** Measured on vitest 2.1.9.\n"),
        "a fact renders its claim as its heading and closes on its source: {topic}"
    );
    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "{findings:?}");
}

/// The `fact.deny.sourced` findings `check` reports on the harness `program` emits.
fn unverified_findings(label: &str, program: &str) -> Vec<String> {
    let (harness, into) = common::wire_sdk_harness(label, program);
    emitted(&into);
    let (findings, ok) = common::check_harness(&harness);
    assert!(
        ok,
        "an unverified fact is advisory, never a failure: {findings:?}"
    );
    findings
        .into_iter()
        .filter(|line| line.contains("fact.deny.sourced"))
        .collect()
}

#[test]
fn a_fact_whose_source_is_typed_unverified_is_an_advisory_finding_under_the_shipped_vocabulary_contracts()
 {
    let program = FLUME_FACTS.replace(
        r#"source: "Measured on vitest 2.1.9.","#,
        r#"source: { unverified: "the vitest version it was measured on" },"#,
    );
    let unverified = unverified_findings("flume-facts-unverified", &program);
    assert_eq!(unverified.len(), 1, "{unverified:?}");
    assert!(
        unverified[0].contains("chai-truncation"),
        "{}",
        unverified[0]
    );
}

#[test]
fn a_cited_fact_draws_no_unverified_finding_under_the_shipped_vocabulary_contracts() {
    let cited = FLUME_FACTS.replace(
        r#"source: "UNVERIFIED: shared across ext4, APFS and NTFS by their documented limits.","#,
        r#"source: "ext4, APFS and NTFS documentation, retrieved 2026-12-02.","#,
    );
    let unverified = unverified_findings("flume-facts-cited", &cited);
    assert!(unverified.is_empty(), "{unverified:?}");
}

#[test]
fn a_fact_source_whose_words_begin_with_the_unverified_prefix_reads_as_cited() {
    assert!(FLUME_FACTS.contains(r#"source: "UNVERIFIED: "#));
    let unverified = unverified_findings("flume-facts-prefix", FLUME_FACTS);
    assert!(unverified.is_empty(), "{unverified:?}");
}

#[test]
fn an_uncited_fact_or_one_placed_in_the_rule_refuses_emit() {
    let uncited = FLUME_FACTS.replace(
        r#"source: "Measured on vitest 2.1.9.","#,
        r#"source: "  ","#,
    );
    let (_harness, into) = common::wire_sdk_harness("flume-facts-uncited", &uncited);
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("an external fact carries its source");
    assert!(format!("{err:?}").contains("chai-truncation"), "{err:?}");

    let misplaced = FLUME_FACTS.replace(r#"summaryOf("facts", facts),"#, r#"facts[0],"#);
    let (_harness, into) = common::wire_sdk_harness("flume-facts-misplaced", &misplaced);
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("the admission keeps facts in the topics");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("`fact`") && rendered.contains("`rule`"),
        "{rendered}"
    );
}

/// flume's engineering playbook: it cites its standard by section title, so the rule's
/// summary leads each line with the invariant's bold title, written from the nodes
/// `invariantOf` returns with no wrapper carrying the title beside them.
const FLUME_ENGINEERING: &str = r#"
import { harness } from "@dtmd/temper";
import { admission, doc, invariantOf, orient, playbook, sectionOf, standard, summaryOf } from "@dtmd/temper/patterns";

const invariants = [
  invariantOf({
    key: "one-job-one-home",
    title: "One job, one home",
    rule: "Extend the existing surface before adding one.",
    tell: "a second function answering a question an existing one answers",
    held: { review: "the read" },
  }),
  invariantOf({
    key: "a-fix-ships-its-test",
    title: "A fix ships the test that would have caught it",
    rule: "A bug fix lands with the test that fails without it.",
    tell: "a fix commit touching no test",
    held: { review: "the read" },
  }),
] as const;

const engineering = playbook({
  name: "engineering",
  description: "Use before adding a function, module or test under src/ or tests/.",
  trigger: { paths: ["src/**", "tests/**"] },
  facts: doc(
    sectionOf(
      "Engineering posture",
      orient("about", "How code enters this repository."),
      summaryOf("posture", invariants, (i) => `**${i.title}.** ${i.rule}`),
    ),
  ),
  topics: [{ name: "invariants", when: "a change adds code", prose: standard({ title: "Engineering posture", invariants }) }],
});

export default harness({ members: [...engineering.members], admit: admission() });
"#;

#[test]
fn flume_engineering_invariants_summarize_title_led_from_their_own_nodes() {
    let (harness, into) = common::wire_sdk_harness("flume-engineering", FLUME_ENGINEERING);
    emitted(&into);
    let rule = read(&harness, ".claude/rules/engineering.md");
    assert!(
        rule.contains(
            "- **One job, one home.** Extend the existing surface before adding one.\n\
             - **A fix ships the test that would have caught it.** A bug fix lands with the test that fails without it.\n"
        ),
        "each line leads with its node's bold title, then its rule: {rule}"
    );
    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "{findings:?}");
}

/// flume's engineering playbook content (origin/main 4132be2c), abridged to three of its
/// topics, written with `direct` and `orient` as they come: no local helper restates the
/// requirement the playbook satisfies, and the intent trace is bound.
const FLUME_ENGINEERING_TRACED: &str = r#"
import { harness } from "@dtmd/temper";
import { admission, direct, doc, intentTrace, invariantOf, orient, playbook, sectionOf, standard, summaryOf } from "@dtmd/temper/patterns";

const derivedState = invariantOf({
  key: "derived-state",
  title: "Derived state is computed, never restated beside its source",
  rule: "A value computable from existing state enters the tree as a computation, never a second stored copy kept in sync by discipline.",
  why: "These files are re-injected verbatim into every tick, so a restated fact is both a per-tick token tax and a second thing that can go stale against the source it paraphrases.",
  tell: "two fields updated together; a tick-written file listing what another on-disk artifact already holds; a sync step.",
  held: { review: "the sweep's read." },
});
const engineReports = invariantOf({
  key: "engine-reports",
  title: "A fact the engine holds is reported, never rediscovered",
  rule: "Any value the engine computes or decodes that changes what it does next is on a surface a chain reads.",
  why: "A rebuilt copy reads as mechanism, so nothing re-litigates it, and it fails silently the moment the engine changes shape.",
  tell: "a chain re-parsing, copying or inferring a fact the engine holds; dispatch state on no reporting surface.",
  held: { review: "the sweep's consumer-restatement lens." },
});
const loudOrNothing = invariantOf({
  key: "loud-or-nothing",
  title: "Loud or nothing",
  rule: "No path silently degrades, reconciles, or **proceeds over an unresolved input**.",
  why: "A degraded input produces a confident wrong answer, which costs more than the failure it was avoiding.",
  tell: "a placeholder for content that failed to resolve that nothing downstream refuses; a degraded path with no cited bound.",
  held: { review: "the sweep's read." },
});
const invariants = [derivedState, engineReports, loudOrNothing] as const;

const engineering = playbook({
  name: "engineering",
  description: "The engineering shape of this repository: each rule code here must hold, one section per rule. Use before adding or changing code under src/ or tests/.",
  satisfies: { rule: ["engineering-posture"], skill: ["engineering-posture"] },
  trigger: { paths: ["src/**", "tests/**"] },
  facts: doc(
    sectionOf(
      "Engineering shape",
      direct("about", "How code enters this repository: the form standard plan derives against and build ships to."),
      orient("index", "Each line below is one rule. Its full section is a topic of the engineering skill, and a per cites that topic."),
      summaryOf("rules", invariants, (i) => `**${i.title}.** ${i.rule}`),
    ),
  ),
  topics: [
    {
      name: "derived-state",
      when: "storing or restating a value another value already determines",
      prose: standard({
        invariants: [derivedState],
        after: [
          direct("1", "Two copies of one truth is a bug class no compiler checks."),
          direct("2", "- In code: a field derivable from other fields is a getter, not storage."),
        ],
      }),
    },
    {
      name: "engine-reports",
      when: "a consumer or hook would re-derive a fact the engine already holds",
      prose: standard({
        invariants: [engineReports],
        after: [direct("1", "The bar above does not stop at the package boundary.")],
      }),
    },
    {
      name: "loud-or-nothing",
      when: "a path could degrade, reconcile or proceed over an unresolved input",
      prose: standard({
        invariants: [loudOrNothing],
        after: [direct("1", "A failure the harness can detect is an error at the point of detection.")],
      }),
    },
  ],
});

export default harness({
  require: {
    "engineering-posture": {
      prose: "the shape code in this repository must take: each rule stated in one line, with its full reasoning reachable on demand",
      required: true,
    },
  },
  members: [...engineering.members],
  admit: admission(),
  expect: [...intentTrace],
});
"#;

#[test]
fn flume_engineering_playbook_content_with_the_intent_trace_bound_reports_no_directive_degree_serves()
 {
    let (harness, into) =
        common::wire_sdk_harness("flume-engineering-traced", FLUME_ENGINEERING_TRACED);
    emitted(&into);
    let lock = read(&harness, ".temper/lock.toml");
    let pointer = nested_row(&lock, "rule:engineering", "pointer");
    assert!(
        pointer.contains(r#"serves = ["root/requirement/engineering-posture"]"#),
        "the pointer serves what its rule satisfies, on its own lock row: {pointer}"
    );
    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "{findings:?}");
    let untraced: Vec<_> = findings
        .iter()
        .filter(|line| line.contains("degree"))
        .collect();
    assert!(
        untraced.is_empty(),
        "every node serves what its enclosing member satisfies: {untraced:?}"
    );
}

/// flume's `narration` invariant (engineering.ts @4132be2c), held through its three
/// citation pins with the sweep's read as the remainder, beside a review-only invariant.
const FLUME_NARRATION: &str = r#"
import { harness, input, tool } from "@dtmd/temper";
import { admission, doc, invariantOf, playbook, reviewRemainder, sectionOf, standard, summaryOf, vocabularyContracts } from "@dtmd/temper/patterns";

const vitest = tool({ file: "tools/vitest.mjs", name: "vitest" });

const pin = (key: string, title: string, rule: string, file: string) =>
  invariantOf({
    key,
    title,
    rule,
    tell: `\`${file}\` fails.`,
    held: { check: vitest, in: input(import.meta.url, `../tests/${file}`), says: `the \`${key}\` pin.` },
  });
const commentCitations = pin("comment-citations", "A comment's citation resolves", "Every citation a comment makes names a section that exists.", "commentCitations.test.ts");
const docComments = pin("doc-comments", "A doc comment's reference resolves", "Every reference a doc comment makes names a symbol that exists.", "docComments.test.ts");
const pageAnchors = pin("page-anchors", "A page anchor resolves", "Every anchor a page links names a heading that exists.", "pageAnchors.test.ts");

const narration = invariantOf({
  key: "narration",
  title: "Narration is the ladder's bottom rung",
  rule: "Every check lives at the most deterministic layer that can express it — a **type**, then a **test or pin**, then a **gate**, and only at the bottom, **prose** (a doc comment, a rule, a prompt paragraph, a PROTOCOL line).",
  why: "A defence that lives only in prose is one forgetful tick from being no defence at all; leaving it there when a rung above is available is a choice to keep it fragile.",
  tell: "prose asserting what a type, pin or gate already holds; a directive restated in a prompt and a rule; an expiry with no actor named to retire it.",
  held: { standards: [commentCitations, docComments, pageAnchors], review: "the sweep's read for the rest." },
});
const derivedState = invariantOf({
  key: "derived-state",
  title: "Derived state is computed, never restated beside its source",
  rule: "A value computable from existing state enters the tree as a computation, never a second stored copy kept in sync by discipline.",
  tell: "two fields updated together; a sync step.",
  held: { review: "the sweep's read." },
});

const engineering = playbook({
  name: "engineering",
  description: "Use before adding a function, module or test under src/ or tests/.",
  trigger: { paths: ["src/**", "tests/**"] },
  facts: doc(sectionOf("Engineering shape", summaryOf("rules", [narration, derivedState], (i) => `**${i.title}.** ${i.rule}`))),
  topics: [
    { name: "narration", when: "writing a comment, a doc header, a rule or other prose", prose: standard({ title: "Narration", invariants: [narration] }) },
    { name: "derived-state", when: "storing a value another already determines", prose: standard({ invariants: [derivedState] }) },
  ],
});

export default harness({
  members: [vitest, ...engineering.members],
  admit: admission(),
  expect: [...vocabularyContracts, ...reviewRemainder],
});
"#;

const FLUME_PINS: [&str; 3] = [
    "tests/commentCitations.test.ts",
    "tests/docComments.test.ts",
    "tests/pageAnchors.test.ts",
];

fn flume_narration(label: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let (harness, into) = common::wire_sdk_harness(label, FLUME_NARRATION);
    common::write_sibling(&harness, "tools/vitest.mjs", "export {};\n");
    for pin in FLUME_PINS {
        common::write_sibling(&harness, pin, "export {};\n");
    }
    (harness, into)
}

const NARRATION_TOPIC: &str = "skill:engineering/supporting-doc/narration";

#[test]
fn the_flume_narration_principle_emits_with_its_three_citation_pins_a_heading_deeper_and_its_lock_row_carries_three_through_edges_and_the_remainder()
 {
    let (harness, into) = flume_narration("flume-narration-ladder");
    emitted(&into);
    let topic = read(&harness, ".claude/skills/engineering/narration.md");
    assert!(
        topic.contains("## Narration is the ladder's bottom rung"),
        "{topic}"
    );
    for pin in [
        "### A comment's citation resolves",
        "### A doc comment's reference resolves",
        "### A page anchor resolves",
    ] {
        assert!(
            topic.contains(pin),
            "`{pin}` sits a heading deeper: {topic}"
        );
    }
    assert!(
        topic.contains("**Held by:** the 3 standards beneath it; the sweep's read for the rest."),
        "the remainder follows the standards: {topic}"
    );

    let lock = read(&harness, ".temper/lock.toml");
    let row = nested_row(&lock, NARRATION_TOPIC, "narration");
    let through = format!(
        "through = [\"{NARRATION_TOPIC}/invariant/comment-citations\", \
         \"{NARRATION_TOPIC}/invariant/doc-comments\", \"{NARRATION_TOPIC}/invariant/page-anchors\"]"
    );
    assert!(row.contains(&through), "three through edges: {row}");
    assert!(
        row.contains("remainder = \"the sweep's read for the rest.\""),
        "the remainder rides the row: {row}"
    );
    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "{findings:?}");
}

#[test]
fn deleting_one_citation_pin_test_file_refuses_emit() {
    let (harness, into) = flume_narration("flume-narration-pin-gone");
    std::fs::remove_file(harness.join("tests/docComments.test.ts")).unwrap();
    let err = temper::drift::emit_program(&into, temper::drift::EmitOptions::default())
        .expect_err("a pin the principle is held through is gone");
    let rendered = format!("{err:?}");
    assert!(
        rendered.contains("docComments.test.ts"),
        "the refusal names the pin: {rendered}"
    );
}

#[test]
fn with_the_review_remainder_contract_bound_a_principle_held_through_standards_does_not_report_and_a_review_only_invariant_does()
 {
    let (harness, into) = flume_narration("flume-narration-remainder");
    emitted(&into);
    let (findings, ok) = common::check_harness(&harness);
    assert!(ok, "the remainder is advisory: {findings:?}");
    let remainder: Vec<_> = findings
        .iter()
        .filter(|line| line.contains("invariant.enum.held"))
        .collect();
    assert!(
        remainder.iter().any(|line| line.contains("derived-state")),
        "a review-only invariant reports: {findings:?}"
    );
    assert!(
        !remainder.iter().any(|line| line.contains("narration")),
        "a principle held through standards does not: {findings:?}"
    );
}
