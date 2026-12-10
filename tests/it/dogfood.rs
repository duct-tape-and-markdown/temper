//! The dogfood program's output, asserted by name. This repo's `.temper/` is emitted
//! into a temp dir with the checkout's engine and SDK, and each case reads one fact of
//! what that emit wrote. The afterMerge `emit .temper --dry-run` gate proves only that
//! the program runs; these cases prove what it says. An entry whose acceptance names
//! the dogfood adds its fact here.
//!
//! The emit runs from a copy so it never writes the checkout's `.claude/` or
//! `.temper/lock.toml`: the committed projections move only by a human re-emit. The
//! copy carries no lock, so the emit is a fresh one and every projection it reports is
//! the program's current output, not a residue of the committed lock.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use temper::drift::{self, EmitOptions};

use crate::common;

/// The checkout's harness root — where the dogfood's `.temper/` sits.
fn checkout() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The bytes a run must leave alone: the checkout's lock and every file under its
/// `.claude/`.
fn checkout_state() -> (Option<Vec<u8>>, BTreeMap<PathBuf, Vec<u8>>) {
    let lock = fs::read(checkout().join(".temper").join("lock.toml")).ok();
    (lock, common::tree_bytes(&checkout().join(".claude")))
}

/// The harness root of the one temp emit every case reads, emitted once per run.
fn emitted() -> &'static Path {
    static HARNESS: OnceLock<PathBuf> = OnceLock::new();
    HARNESS.get_or_init(|| {
        let before = checkout_state();

        let harness = common::tmpdir("dogfood-emit");
        let into = harness.join(".temper");
        common::copy_tree(&checkout().join(".temper"), &into);
        // The program's declared inputs and claimed holder files reach past `.temper/` (an
        // invariant's holder is a test or source file in the checkout), so the copy carries
        // each one the committed lock records, or emit refuses them as dangling.
        let lock: toml_edit::DocumentMut = fs::read_to_string(checkout().join(".temper/lock.toml"))
            .unwrap()
            .parse()
            .unwrap();
        let files: Vec<&str> = ["input", "claim"]
            .into_iter()
            .filter_map(|table| lock["declaration"].get(table)?.as_array_of_tables())
            .flat_map(|rows| rows.iter())
            .map(|row| row["source_path"].as_str().unwrap())
            .collect();
        assert!(
            !files.is_empty(),
            "the dogfood declares holder files to carry"
        );
        for path in files {
            let to = harness.join(path);
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(checkout().join(path), &to).unwrap();
        }
        fs::remove_file(into.join("lock.toml"))
            .expect("the dogfood commits its lock, and the copy carries it");
        common::vendor_program_workspace(&into);

        let report = drift::emit_program(&into, EmitOptions::default())
            .expect("the dogfood program must link, run, and compile");
        assert!(
            !report.entries.is_empty(),
            "the dogfood projects artifacts; an empty report means the walk found none"
        );
        for entry in &report.entries {
            assert!(
                entry.source_path.starts_with(&harness),
                "the dogfood emit runs from the copy: {} {} targeted {}, outside {}",
                entry.kind,
                entry.name,
                entry.source_path.display(),
                harness.display()
            );
        }
        assert!(
            into.join("lock.toml").is_file(),
            "the emit writes the copy's lock"
        );
        assert!(
            before == checkout_state(),
            "the dogfood emit wrote into the checkout's .claude/ or .temper/lock.toml"
        );
        harness
    })
}

#[test]
fn the_dogfood_emit_carries_the_rule_kind_with_its_built_in_clauses() {
    let declarations =
        drift::read_declarations(&emitted().join(".temper")).expect("the emitted lock reads back");

    let rule = declarations
        .kinds
        .iter()
        .find(|row| row.name == "rule")
        .expect("the dogfood declares the rule kind, so its emitted lock carries the row");
    assert_eq!(
        rule.locus_glob,
        ["**/.claude/rules/**/*.md"],
        "the dogfood's relocated rule keeps the built-in kind's locus"
    );

    let floor = common::builtin_floor("rule");
    assert!(
        !floor.clauses.is_empty(),
        "the rule built-in ships clauses; an empty floor makes the compare below vacuous"
    );
    let in_force = temper::compose::builtin_contract(
        &declarations.clauses,
        &declarations.kinds,
        &declarations.assembly,
        "rule",
    )
    .expect("the emitted lock resolves the rule kind's contract");
    assert_eq!(
        in_force.clauses, floor.clauses,
        "the dogfood's relocated rule kind keeps every built-in clause, as shipped"
    );
}

#[test]
fn the_dogfood_emit_ships_the_temper_skill_as_static_product_text() {
    let skills = emitted().join(".claude").join("skills");
    let projected = fs::read_to_string(
        skills
            .join(temper::bundle::REFERENCE_SKILL_NAME)
            .join("SKILL.md"),
    )
    .expect("the dogfood declares reference(), so emit projects the temper skill");
    assert_eq!(
        projected,
        temper::bundle::BUNDLED_REFERENCE,
        "the dogfood's temper skill is the product text the plugin bundles, byte for byte"
    );

    let reference_dir = skills.join(temper::bundle::REFERENCE_SKILL_NAME);
    let files: Vec<PathBuf> = common::tree_bytes(&reference_dir).into_keys().collect();
    assert_eq!(
        files,
        [PathBuf::from("SKILL.md")],
        "the reference is one static skill: no generated topic file rides beside it"
    );
    assert!(
        !skills.join("harness-map").exists(),
        "the retired generated map no longer emits"
    );
}

#[test]
fn the_dogfood_lock_records_the_reference_skill_as_the_gate_guide() {
    let lock: toml_edit::DocumentMut = fs::read_to_string(emitted().join(".temper/lock.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let guide = temper::check::declared_temper_skill(&lock)
        .expect("the SDK's reference marks its skill, so the emitted lock records the role");
    assert_eq!(
        (guide.name.as_str(), guide.path.as_str()),
        (
            temper::bundle::REFERENCE_SKILL_NAME,
            ".claude/skills/temper/SKILL.md"
        ),
        "check finds the reference skill by the role its row records"
    );
}

#[test]
fn the_dogfood_emit_names_the_temper_bin_in_its_routing_rule_and_explain_allow() {
    let command = "./.temper/node_modules/.bin/temper";
    let rule = fs::read_to_string(emitted().join(".claude/rules/temper.md"))
        .expect("the dogfood declares reference(), so emit projects its routing rule");
    assert!(
        rule.contains(&format!("Run temper here as `{command}`"))
            && rule.contains(&format!("`{command} explain` answers")),
        "the dogfood's gate hooks run the temper package's bin, so the rule names it:\n{rule}"
    );
    let settings: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(emitted().join(".claude/settings.json")).unwrap())
            .unwrap();
    let allow = settings["permissions"]["allow"]
        .as_array()
        .expect("the dogfood's settings carry a permissions.allow list");
    assert!(
        allow
            .iter()
            .any(|rule| *rule == format!("Bash({command} explain *)")),
        "the explain allow names the same command: {allow:?}"
    );
}
