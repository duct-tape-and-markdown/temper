//! The `json-document` format — a file member whose whole artifact is one JSON object.
//!
//! The format's own faces, held apart from any roster: the read and write functions are
//! driven over a kind value built here, so what they prove is the format rather than the
//! kind that happens to declare it. `plugin-manifest` ships at this format and locus now
//! (`tests/it/plugin_manifest_kind.rs` drives that kind), so the fixture is the real
//! artifact, and the lock row the gate test writes restates the built-in's own facts.
//!
//! Its top-level keys are the member's own fields (no collection address, so nothing is
//! opaque residue), its identity is read from the declared key, and the write face renders
//! the member back byte-identically — the read↔write round trip and the double-emit
//! determinism the pipeline's "Emit" requires of every face.
//!
//! The dispatch is what makes the declared format load-bearing: a `.json` artifact read
//! through the frontmatter adapter would carry no fields at all, so a `required` clause
//! over a field the document plainly holds is the falsifier for the format being decorative.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;

use crate::common::{workspace, write_plugin_json};
use serde_json::json;
use temper::drift::{
    ClauseRow, Declarations, EmitOptions, EmitOutcome, IncludeRow, KindFactRow, Payload,
    PayloadMember, TemplateRow,
};
use temper::json_manifest::{DocumentMember, write_document};
use temper::kind::{CustomKind, Extraction, Governs, UnitShape};

/// A plugin manifest in the real Claude Code shape and at its real locus — the artifact
/// the format was harvested for (code.claude.com/docs/en/plugins-reference, retrieved
/// 2026-07-16). Canonical 2-space-pretty with sorted keys and a trailing LF: the byte shape
/// the write face emits, so a round trip is byte-checkable.
const PLUGIN_JSON: &str = r#"{
  "author": {
    "name": "Ada Lovelace"
  },
  "description": "Formats the tree on demand",
  "name": "formatter",
  "version": "1.2.0"
}
"#;

/// The include slot byte the SDK plants per include (`U+0001`) — the marker `emit` splices
/// a resolved target's bytes into, and the reason a composed body is non-empty.
const INCLUDE_SLOT: char = '\u{1}';

/// The peer-branch fixtures' bodies: a `yaml-frontmatter` rule and a formatless memory
/// file, the two shapes the JSON face must leave untouched.
const RULE_BODY: &str = "# Rust conventions\n\nErrors via miette/thiserror.\n";
const MEMORY_BODY: &str = "# Project\n\nMemory body.\n";

/// The fixture kind: a `json-document` file kind governing the plugin manifest locus, its
/// identity read from the document's top-level `name`.
fn plugin_kind() -> CustomKind {
    let mut kind = CustomKind::new(
        "plugin-manifest",
        Governs {
            root: ".claude-plugin".to_string(),
            globs: vec!["plugin.json".to_string()],
        },
        Extraction::new(Vec::new()),
    );
    kind.format = Some(temper::kind::Format::JsonDocument);
    kind.unit_shape = Some(UnitShape::NamedField {
        field: "name".to_string(),
    });
    kind
}

/// The fold base a `governs` walk hands the read face: `drift::fold_base` over the kind's
/// own locus under `root`, so the ids below are the ids discovery derives rather than ones a
/// fixture chose.
fn fold_base(root: &Path, kind: &CustomKind) -> PathBuf {
    let governs = kind.governs.as_ref().unwrap();
    temper::drift::fold_base(&root.join(&governs.root), &governs.globs[0])
}

/// The fixture kind's lock row — the same declaration the SDK emits, carrying the format
/// and identity labels through their closed vocabularies.
fn plugin_kind_row() -> KindFactRow {
    KindFactRow {
        format: Some("json-document".to_string()),
        unit_shape: Some("named-field(name)".to_string()),
        ..common::kind_facts("plugin-manifest", ".claude-plugin", "plugin.json")
    }
}

#[test]
fn a_json_document_reads_its_top_level_keys_as_the_members_fields() {
    let dir = common::tmpdir("json-document-fields");
    write_plugin_json(&dir, PLUGIN_JSON);

    let kind = plugin_kind();
    let member = DocumentMember::read(
        &kind,
        &dir.join(".claude-plugin/plugin.json"),
        &fold_base(&dir, &kind),
    )
    .unwrap();

    // Every top-level key is the member's own field — a document member claims the whole
    // document, so unlike a manifest read nothing is opaque residue.
    let fields: Vec<&str> = member.fields.keys().map(String::as_str).collect();
    assert_eq!(fields, vec!["author", "description", "name", "version"]);
    assert_eq!(
        member.fields.get("description"),
        Some(&serde_json::Value::from("Formats the tree on demand"))
    );
    // Raw, unprojected: a nested object stays whole for the shared read-time fold to type.
    assert!(
        member
            .fields
            .get("author")
            .is_some_and(serde_json::Value::is_object)
    );
}

#[test]
fn identity_is_read_from_the_declared_field_never_the_filename_stem() {
    let dir = common::tmpdir("json-document-identity");
    write_plugin_json(&dir, PLUGIN_JSON);

    let kind = plugin_kind();
    let member = DocumentMember::read(
        &kind,
        &dir.join(".claude-plugin/plugin.json"),
        &fold_base(&dir, &kind),
    )
    .unwrap();

    // The stem is `plugin` for every plugin manifest ever written; the declared key is what
    // distinguishes one member from the next.
    assert_eq!(member.id, "formatter");
    assert_eq!(member.to_unit().id, "formatter");
    // The unit's frontmatter is the document's fields, so a clause ranges over a JSON
    // document exactly as it ranges over a frontmatter member.
    assert_eq!(member.to_unit().frontmatter, member.fields);
    assert!(member.to_unit().body.is_empty());
}

#[test]
fn a_document_missing_its_declared_identity_key_refuses_loud() {
    let dir = common::tmpdir("json-document-no-identity");
    write_plugin_json(&dir, "{\n  \"description\": \"Nameless\"\n}\n");

    let kind = plugin_kind();
    let err = DocumentMember::read(
        &kind,
        &dir.join(".claude-plugin/plugin.json"),
        &fold_base(&dir, &kind),
    )
    .unwrap_err();

    // Loud or nothing: a nameless document is never degraded to a member named by its stem.
    assert!(
        err.to_string().contains("no `name` key to name it"),
        "{err}"
    );
}

#[test]
fn a_file_shaped_json_document_names_itself_by_its_stem() {
    let dir = common::tmpdir("json-document-file-shape");
    write_plugin_json(&dir, PLUGIN_JSON);

    // A `file`-shaped json-document is a singleton at a fixed path (a `settings.local.json`),
    // so its identity is the file stem — read straight off the path, never a declared key.
    let mut kind = plugin_kind();
    kind.unit_shape = Some(UnitShape::File);
    let member = DocumentMember::read(
        &kind,
        &dir.join(".claude-plugin/plugin.json"),
        &fold_base(&dir, &kind),
    )
    .unwrap();
    assert_eq!(member.id, "plugin");
    // The document's top-level keys are still the member's fields, exactly as the named-field
    // read yields — only the identity source differs.
    assert!(member.fields.contains_key("name"));
}

/// A `json-document` kind at a path-shaped locus: `docs/<area>/area.json`, the shape
/// `unitShape` varies over. One fixture serves both path-shaped reads — the two shapes
/// differ in what owns the directory, never in the fact they read.
fn area_kind(shape: UnitShape) -> CustomKind {
    let mut kind = CustomKind::new(
        "area",
        Governs {
            root: "docs".to_string(),
            globs: vec!["*/area.json".to_string()],
        },
        Extraction::new(Vec::new()),
    );
    kind.format = Some(temper::kind::Format::JsonDocument);
    kind.unit_shape = Some(shape);
    kind
}

/// The frontmatter kind over the same locus, differing in format alone — the face the
/// JSON read is held against below.
fn area_markdown_kind(shape: UnitShape) -> CustomKind {
    let mut kind = area_kind(shape);
    kind.format = Some(temper::kind::Format::YamlFrontmatter);
    kind
}

#[test]
fn a_json_document_reads_the_path_id_its_frontmatter_peer_reads() {
    let dir = common::tmpdir("json-document-path-identity");
    common::write_sibling(&dir, "docs/handbook/area.json", PLUGIN_JSON);
    common::write_sibling(&dir, "docs/handbook/area.md", "---\ntitle: Handbook\n---\n");

    // An id taken off the path is a fact about where the artifact sits, so the document's own
    // grammar has no say in it: the two path shapes key the member by the directory it sits
    // in, and the `name` the document plainly carries is not consulted. The `file` row is the
    // same agreement over a different id source — nested below the fold base, a file-shaped
    // document folds that placement in (`handbook:area`) rather than keeping the bare
    // `area` stem every depth under the glob would collapse onto.
    for (shape, expected) in [
        (UnitShape::Directory, "handbook"),
        (UnitShape::StarredSegment, "handbook"),
        (UnitShape::File, "handbook:area"),
    ] {
        let kind = area_kind(shape.clone());
        let base = fold_base(&dir, &kind);
        let member =
            DocumentMember::read(&kind, &dir.join("docs/handbook/area.json"), &base).unwrap();
        assert_eq!(member.id, expected);
        assert_eq!(member.to_unit().id, expected);
        assert_eq!(
            member.fields.get("name"),
            Some(&serde_json::Value::from("formatter")),
            "the declared key stays an ordinary field when identity comes off the path"
        );

        // And the two faces agree: the frontmatter peer over the sibling document in the
        // same directory reads the very same id, so a corpus cannot get one answer by
        // declaring `json-document` and another by declaring `yaml-frontmatter`.
        let peer = temper::frontmatter::Member::from_source_rooted(
            &area_markdown_kind(shape),
            &dir.join("docs/handbook/area.md"),
            &base,
        )
        .unwrap();
        assert_eq!(peer.id, member.id);
    }
}

#[test]
fn a_member_re_emits_byte_identically_and_a_double_emit_is_stable() {
    let dir = common::tmpdir("json-document-round-trip");
    write_plugin_json(&dir, PLUGIN_JSON);

    let kind = plugin_kind();
    let member = DocumentMember::read(
        &kind,
        &dir.join(".claude-plugin/plugin.json"),
        &fold_base(&dir, &kind),
    )
    .unwrap();

    // Read↔write: the whole artifact re-renders from the member's fields alone, byte for
    // byte — the format carries no residue outside the member.
    let emitted = write_document(&member.fields);
    assert_eq!(emitted, PLUGIN_JSON);

    // A double-emit is byte-identical: the write face is a pure function of its input.
    assert_eq!(write_document(&member.fields), emitted);

    // And the round trip closes: re-reading the emitted bytes yields the same member.
    let reemitted = DocumentMember::parse(
        &kind,
        &dir.join(".claude-plugin/plugin.json"),
        &fold_base(&dir, &kind),
        &emitted,
    )
    .unwrap();
    assert_eq!(reemitted, member);
}

#[test]
fn an_empty_document_emits_the_empty_object() {
    // The write face's floor, LF-terminated like every other artifact it renders.
    assert_eq!(write_document(&BTreeMap::new()), "{}\n");
}

#[test]
fn the_declared_format_decides_which_adapter_reads_the_artifact() {
    // The gate-path proof: a `required` clause over a key the document plainly carries.
    // Routed to the frontmatter adapter, a `.json` artifact yields no fields at all and the
    // clause fires — so a clean run is exactly the evidence that the declared format, not
    // the file locus, chose the reader.
    let dir = common::tmpdir("json-document-dispatch");
    write_plugin_json(&dir, PLUGIN_JSON);
    common::write_lock(
        &dir,
        Declarations {
            kinds: vec![plugin_kind_row()],
            clauses: vec![ClauseRow {
                unit: None,
                id: None,
                kind: Some("plugin-manifest".to_string()),
                field: Some("description".to_string()),
                ..common::clause("required", "required")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_harness_in(&dir, Some("github"));
    let findings = run.findings();
    assert!(
        common::findings_for(&findings, "coverage.checked")
            .iter()
            .any(|line| line.contains("plugin-manifest (1")),
        "the manifest is checked as a member before its silence counts: {}",
        run.output
    );
    assert!(
        run.ok,
        "a conforming plugin manifest gates clean: {}",
        run.output
    );
    // Pinned to the `required` clause's own rule id, never to whole stdout: the lock
    // declares this kind and no member of it, so the root `locus-declared` clause names the
    // manifest too — a second rule over the same artifact, and not this claim's business.
    assert!(
        common::findings_for(&findings, "plugin-manifest.required.description").is_empty(),
        "no finding over a field the document carries: {}",
        run.output
    );
}

#[test]
fn the_dispatch_still_judges_a_json_document_that_omits_a_required_field() {
    // The other half of the falsifier: the same kind over a document genuinely missing the
    // key must fail — the format routes the read, it does not exempt the member from its
    // contract.
    let dir = common::tmpdir("json-document-dispatch-fires");
    write_plugin_json(
        &dir,
        "{\n  \"name\": \"formatter\",\n  \"version\": \"1.2.0\"\n}\n",
    );
    common::write_lock(
        &dir,
        Declarations {
            kinds: vec![plugin_kind_row()],
            clauses: vec![ClauseRow {
                unit: None,
                id: None,
                kind: Some("plugin-manifest".to_string()),
                field: Some("description".to_string()),
                ..common::clause("required", "required")
            }],
            ..Declarations::default()
        },
        Vec::new(),
    );

    let run = common::check_harness_in(&dir, Some("github"));
    assert!(
        !run.ok,
        "a missing required field fails the gate: {}",
        run.output
    );
    assert!(run.output.contains("description"), "{}", run.output);
}

/// The fixture kind's member as the seam carries it — the same four fields the read face
/// surfaces off [`PLUGIN_JSON`], handed to `emit` in a deliberately unsorted order the
/// write face's canonical key order must impose.
fn plugin_member() -> PayloadMember {
    PayloadMember {
        kind: "plugin-manifest".to_string(),
        name: "formatter".to_string(),
        host: None,
        location: None,
        fields: vec![
            ("version".to_string(), json!("1.2.0")),
            ("name".to_string(), json!("formatter")),
            (
                "description".to_string(),
                json!("Formats the tree on demand"),
            ),
            ("author".to_string(), json!({ "name": "Ada Lovelace" })),
        ],
        body: String::new(),
        source_path: None,
    }
}

#[test]
fn emit_projects_a_json_document_member_through_the_canonical_write_face() {
    // The write half of the dispatch: undispatched, `emit` renders a `---`-fenced
    // frontmatter block over every file member — at a `.json` path, bytes no reader
    // (Claude Code's or temper's own) can load. Revert the dispatch and this case fails on
    // the very first assert.
    let (harness, into) = workspace("json-document-emit");
    let payload = Payload {
        version: temper::drift::SEAM_VERSION,
        declarations: Declarations {
            kinds: vec![plugin_kind_row()],
            ..Declarations::default()
        },
        members: vec![plugin_member()],
    };

    let report = temper::drift::emit(&payload, &into, EmitOptions::default()).unwrap();
    assert_eq!(report.entries.len(), 1);
    assert_eq!(report.entries[0].outcome, EmitOutcome::Emitted);

    let projected = harness.join(".claude-plugin").join("plugin.json");
    let emitted = fs::read_to_string(&projected).unwrap();
    assert_eq!(emitted, PLUGIN_JSON);
    assert!(
        !emitted.starts_with("---"),
        "a JSON document never carries a frontmatter block: {emitted}"
    );

    // The projection closes the loop: the read face loads the emitted bytes back as the
    // same member the payload carried, so `emit` writes what `check` reads.
    let kind = plugin_kind();
    let reread = DocumentMember::read(&kind, &projected, &fold_base(&harness, &kind)).unwrap();
    assert_eq!(reread.id, "formatter");
    assert_eq!(
        reread.fields.keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["author", "description", "name", "version"]
    );

    // A re-emit is byte-identical and reports the idempotent no-op — the determinism pair
    // routes through the one dispatch, so the JSON face is held to it too.
    let second = temper::drift::emit(&payload, &into, EmitOptions::default()).unwrap();
    assert_eq!(second.entries[0].outcome, EmitOutcome::Unchanged);
    assert_eq!(fs::read_to_string(&projected).unwrap(), PLUGIN_JSON);
}

#[test]
fn a_json_document_member_carrying_a_body_refuses_before_any_byte_is_written() {
    // The format renders its fields alone, so an authored body has no slot to land in. The
    // honest act is a refusal, never a render: dropping the words to emit the fields anyway
    // would break "temper never drops authored words" silently, at the one arm no reader
    // would think to check (`specs/intent.md`, invariants 3 and 6).
    let (harness, into) = workspace("json-document-emit-body");
    let payload = Payload {
        version: temper::drift::SEAM_VERSION,
        declarations: Declarations {
            kinds: vec![plugin_kind_row()],
            ..Declarations::default()
        },
        members: vec![PayloadMember {
            body: "# Formatter\n\nAuthored prose with nowhere to go.\n".to_string(),
            ..plugin_member()
        }],
    };

    let err = temper::drift::emit(&payload, &into, EmitOptions::default()).unwrap_err();

    // The refusal addresses the member and names the format, so the author knows which
    // words to move and why they cannot stay.
    let message = err.to_string();
    assert!(message.contains("plugin-manifest:formatter"), "{message}");
    assert!(message.contains("json-document"), "{message}");

    // Loud or nothing: the refusal precedes output, so the artifact was never written —
    // not written-then-blamed, and never a fields-only file standing in for the authored
    // document (`specs/model/pipeline.md`, "Emit").
    assert!(
        !harness.join(".claude-plugin/plugin.json").exists(),
        "a refused emit writes no bytes"
    );

    // The falsifier's other half: the same member with no body emits its canonical document
    // as it always has. The refusal cannot be satisfied by breaking the shipped path.
    let clean = Payload {
        members: vec![plugin_member()],
        ..payload
    };
    temper::drift::emit(&clean, &into, EmitOptions::default()).unwrap();
    assert_eq!(
        fs::read_to_string(harness.join(".claude-plugin/plugin.json")).unwrap(),
        PLUGIN_JSON
    );
}

#[test]
fn an_include_into_a_json_document_refuses_rather_than_fingerprinting_dropped_bytes() {
    // The vivid case: an include resolves, the lock fingerprints the dependency, and then
    // the spliced bytes reach no artifact — temper would track a target whose content it
    // silently discarded, and a later edit to that target would report drift against bytes
    // that were never projected. The body is homeless whether or not it splices, so the
    // refusal fires ahead of the resolution.
    let (harness, into) = workspace("json-document-emit-include");
    fs::write(harness.join("fragment.md"), "shared prose.\n").unwrap();

    let payload = Payload {
        version: temper::drift::SEAM_VERSION,
        declarations: Declarations {
            kinds: vec![plugin_kind_row()],
            includes: vec![IncludeRow {
                member: "plugin-manifest:formatter".to_string(),
                source_path: harness.join("fragment.md").to_string_lossy().into_owned(),
            }],
            ..Declarations::default()
        },
        members: vec![PayloadMember {
            body: format!("Intro.\n{INCLUDE_SLOT}"),
            ..plugin_member()
        }],
    };

    let err = temper::drift::emit(&payload, &into, EmitOptions::default()).unwrap_err();
    assert!(
        err.to_string().contains("plugin-manifest:formatter"),
        "{err}"
    );
    assert!(
        !harness.join(".claude-plugin/plugin.json").exists(),
        "a refused emit writes no bytes"
    );
}

#[test]
fn the_write_dispatch_leaves_a_frontmatter_member_and_a_formatless_one_exactly_as_they_were() {
    // The dispatch's other branches, pinned: `yaml-frontmatter` and a kind declaring no
    // format keep today's bytes — a frontmatter block headed by the managed-by note, and
    // a body headed by the managed-projection banner, the two forms emit places by
    // whether the artifact renders frontmatter. The format decides the face; it does not
    // perturb the faces it did not select.
    let (harness, into) = workspace("json-document-emit-peers");
    let payload = Payload {
        version: temper::drift::SEAM_VERSION,
        declarations: Declarations {
            kinds: vec![
                common::rule_kind_facts(None, &[]),
                common::kind_facts("memory", ".", "CLAUDE.md"),
            ],
            ..Declarations::default()
        },
        members: vec![
            common::rule_member("rust", Some(&["src/**/*.rs"]), RULE_BODY),
            common::payload_member("memory", "CLAUDE", None, MEMORY_BODY),
        ],
    };

    temper::drift::emit(&payload, &into, EmitOptions::default()).unwrap();

    assert_eq!(
        fs::read_to_string(harness.join(".claude/rules/rust.md")).unwrap(),
        format!(
            "---\n{}\npaths: [\"src/**/*.rs\"]\n---\n{RULE_BODY}",
            temper::placement::NOTE_COMMENT
        )
    );
    assert_eq!(
        fs::read_to_string(harness.join("CLAUDE.md")).unwrap(),
        format!("{}\n\n{MEMORY_BODY}", temper::placement::BANNER)
    );
}

#[test]
fn an_unknown_format_label_is_a_load_error_never_a_skip() {
    // The closed vocabulary the SDK's `Format` union holds at the keystroke, held again at
    // load: a label outside it is corruption, refused rather than degraded to no format
    // (which would silently route the member to the wrong adapter).
    let row = KindFactRow {
        format: Some("toml-frontmatter".to_string()),
        ..plugin_kind_row()
    };
    let err = CustomKind::from_kind_fact_row(&row).unwrap_err();
    assert!(err.to_string().contains("toml-frontmatter"), "{err}");
}

/// The seam's kind pair: an `area` owning a directory unit under `docs/`, its whole
/// artifact one JSON document, templating a `page` child one layer in — a starred-segment
/// unit, so the two path-shaped reads both ride the seam.
fn area_kind_row() -> KindFactRow {
    KindFactRow {
        format: Some("json-document".to_string()),
        unit_shape: Some("directory".to_string()),
        templates: vec![TemplateRow {
            kind: "page".to_string(),
            path: Some("*/page.json".to_string()),
        }],
        ..common::kind_facts("area", "docs", "*/area.json")
    }
}

fn page_kind_row() -> KindFactRow {
    KindFactRow {
        locus_root: None,
        locus_glob: Vec::new(),
        format: Some("json-document".to_string()),
        unit_shape: Some("starred-segment".to_string()),
        ..common::kind_facts("page", "", "")
    }
}

/// A document member of `kind` named `name`, carrying the one field its document spells.
fn titled_member(kind: &str, name: &str, host: Option<&str>) -> PayloadMember {
    let mut member = common::payload_member(kind, name, host, "");
    member.fields.push(("title".to_string(), json!(name)));
    member
}

#[test]
fn a_path_shaped_json_corpus_emits_to_its_derived_paths_and_loads_back_at_check() {
    // The two halves closing on one corpus. `emit` places a member by its unit shape alone
    // — the format has no say in where an artifact lands — so a path-shaped
    // `json-document` kind projects a tree the read face must be able to walk back in.
    let (harness, into) = workspace("json-document-path-shaped-seam");
    let payload = Payload {
        version: temper::drift::SEAM_VERSION,
        declarations: Declarations {
            kinds: vec![area_kind_row(), page_kind_row()],
            ..Declarations::default()
        },
        members: vec![
            titled_member("area", "handbook", None),
            titled_member("page", "intro", Some("area:handbook")),
        ],
    };

    temper::drift::emit(&payload, &into, EmitOptions::default()).unwrap();

    // The host's directory unit, and the child's starred segment inside it.
    let area_json = harness.join("docs/handbook/area.json");
    let page_json = harness.join("docs/handbook/intro/page.json");
    assert_eq!(
        fs::read_to_string(&area_json).unwrap(),
        "{\n  \"title\": \"handbook\"\n}\n"
    );
    assert_eq!(
        fs::read_to_string(&page_json).unwrap(),
        "{\n  \"title\": \"intro\"\n}\n"
    );

    let run = common::check_harness_in(&harness, Some("github"));
    assert!(
        !run.output.contains("identity shape it cannot serve"),
        "no shape emit places is a shape the read refuses: {}",
        run.output
    );
    // The positive half: both members are checked, each under the id its path shape named
    // — a silent load failure would count zero and assert nothing.
    let findings = run.findings();
    let checked = common::findings_for(&findings, "coverage.checked");
    assert!(
        checked
            .iter()
            .any(|line| line.contains("area (1)") && line.contains("page (1)")),
        "both path-shaped documents load as members: {}",
        run.output
    );
}
