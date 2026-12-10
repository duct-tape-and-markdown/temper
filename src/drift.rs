//! `emit` — the drift engine.
//!
//! Drift detection (a direct edit to emitted
//! output is drift routed to the authored source, never merged back).
//!
//! [`emit_program`] runs the SDK program (`node <workspace>/harness.ts`) and hands its
//! JSON payload to [`emit`], the sole compiler of every projection and the whole lock —
//! no harness re-supply, the payload IS the source. Each projection is re-emitted
//! **whole** and byte-deterministically — verified by a double-emit comparison, so
//! nondeterministic authoring is a loud failure, never a silent churn. A hand-edited
//! projection is overwritten: it is drift routed to the source, surfaced by the root
//! `fresh` clause/the guard, not a merge. [`place`] is the whole-file placement merge for
//! artifacts temper *places* rather than emits; it keeps its own three-state conflict
//! detection until `install` rides emit's projection.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use serde_json::Value as JsonValue;
use toml_edit::{
    Array, ArrayOfTables, DocumentMut, InlineTable, Item, Table, TableLike, Value, value,
};

use crate::compose;
use crate::contract;
use crate::graph;
use crate::hash::{canonicalize_eol, canonicalize_eol_str, sha256_hex};
use crate::kind::{
    CollectionAddress, Commitment, Content, CustomKind, Format, UnitShape,
    collection_address_from_row, commitment_from_row, content_from_row, format_from_row,
};
use crate::layout::{Layout, LayoutReading, LayoutRegion};
use crate::member_address::{
    host_address, is_one_segment, nested_address, parse_host_address, parse_nested_address,
};
use crate::path::HarnessRelativePath;
use std::cell::Cell;

thread_local! {
    /// Per-thread count of lock.toml file reads. Incremented each time the lock file
    /// is actually read from disk, pinning that whole-input work hoists lock parsing
    /// (one per run) rather than repeating it per call site.
    static LOCK_READS: Cell<usize> = const { Cell::new(0) };
    /// Per-thread count of lock.toml parse operations. Incremented each time the lock
    /// text is parsed into a TOML document, pinning that parsing is shared across
    /// emit's multiple phases rather than recomputed per phase.
    static LOCK_PARSES: Cell<usize> = const { Cell::new(0) };
    /// Per-thread count of represented manifest file reads. Incremented each time a
    /// manifest file is read from disk for drift detection, pinning that the read is
    /// done once per manifest per emit() run and shared with the write-decision phase.
    static MANIFEST_READS: Cell<usize> = const { Cell::new(0) };
    /// Per-thread count of layout document file reads. Incremented by the one counted
    /// door onto a layout document's bytes ([`read_layout_document_member`]), pinning that
    /// each document is read once per pass — a member's already-read text lowers through
    /// [`lower_layout_reading`] rather than going back to disk.
    static LAYOUT_DOCUMENT_READS: Cell<usize> = const { Cell::new(0) };
    /// Per-thread count of layout document parses. Incremented by
    /// [`Layout::read`](crate::layout::Layout::read), the one door every parse comes
    /// through, pinning that a document's heading tree is read into a
    /// [`LayoutReading`] once per pass — the two consumers of that reading, a member's
    /// unit fields and its declaration rows, share the one parse the way
    /// `LOCK_READS`/`LOCK_PARSES` already pair a read with its parse.
    static LAYOUT_DOCUMENT_PARSES: Cell<usize> = const { Cell::new(0) };
}

/// This thread's cumulative count of lock.toml file reads. Read before and after an
/// emit run to pin that the lock is read exactly once per run.
#[must_use]
pub fn lock_read_count() -> usize {
    LOCK_READS.with(Cell::get)
}

/// This thread's cumulative count of lock.toml parse operations. Read before and after
/// an emit run to pin that parsing is done exactly once per run.
#[must_use]
pub fn lock_parse_count() -> usize {
    LOCK_PARSES.with(Cell::get)
}

/// This thread's cumulative count of represented manifest file reads. Read before and
/// after an emit run to pin that each manifest is read exactly once per run.
#[must_use]
pub fn manifest_read_count() -> usize {
    MANIFEST_READS.with(Cell::get)
}

/// This thread's cumulative count of layout document file reads. Read before and after a
/// pass to pin that each layout member's document is read exactly once.
#[must_use]
pub fn layout_document_read_count() -> usize {
    LAYOUT_DOCUMENT_READS.with(Cell::get)
}

/// This thread's cumulative count of layout document parses. Read before and after a
/// pass to pin that each layout member's document is parsed exactly once.
#[must_use]
pub fn layout_document_parse_count() -> usize {
    LAYOUT_DOCUMENT_PARSES.with(Cell::get)
}

fn increment_lock_reads() {
    LOCK_READS.with(|c| c.set(c.get() + 1));
}

fn increment_lock_parses() {
    LOCK_PARSES.with(|c| c.set(c.get() + 1));
}

fn increment_manifest_reads() {
    MANIFEST_READS.with(|c| c.set(c.get() + 1));
}

fn increment_layout_document_reads() {
    LAYOUT_DOCUMENT_READS.with(|c| c.set(c.get() + 1));
}

/// Count one layout document parse. Called by [`Layout::read`](crate::layout::Layout::read)
/// itself, so the count is the pass's true parse total whichever module holds the reader.
pub(crate) fn increment_layout_document_parses() {
    LAYOUT_DOCUMENT_PARSES.with(|c| c.set(c.get() + 1));
}

/// Errors raised by `emit`, `place`, and the lock-reading helpers in this module —
/// a source or lock that fails to read, write, parse, or reproduce deterministically.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum DriftError {
    /// A recorded source path could not be read — and not because it is absent
    /// (a missing source is the `removed` state, not an error).
    #[error("failed to read source {path}")]
    #[diagnostic(code(temper::drift::read))]
    Read {
        /// The source path whose read failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// A source read for its text — a layout document lowered into rows — is not valid
    /// UTF-8. Named for itself rather than arriving as an `InvalidData` I/O string under
    /// [`Read`](DriftError::Read), so the decode failure carries its own code.
    #[error("{path} is not valid UTF-8")]
    #[diagnostic(code(temper::drift::read_not_utf8))]
    ReadNotUtf8 {
        /// The offending file.
        path: PathBuf,
        /// The decode error.
        #[source]
        source: std::string::FromUtf8Error,
    },

    /// A re-emitted projection could not be written back to the harness during `emit`.
    #[error("failed to write source {path}")]
    #[diagnostic(code(temper::drift::write))]
    Write {
        /// The destination source path that failed to write.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// A reaped orphan projection — byte-identical to its lock fingerprint, its
    /// owning member gone — could not be deleted.
    #[error("failed to remove orphaned projection {path}")]
    #[diagnostic(code(temper::drift::remove))]
    Remove {
        /// The orphaned projection path that failed to delete.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// The reap wave would delete every live projection the lock owns while
    /// emitting nothing in their place — the workspace re-root of an adopted
    /// harness turns the whole projection tree ownerless at once. Refused at the
    /// cliff rather than mass-deleted silently; a genuine full
    /// teardown is the `--teardown` flag the author spells.
    #[error(
        "refusing to reap {count} live projections at once: this would delete every projection the lock owns while emitting nothing in their place (a workspace re-root strands the whole tree). Pass `--teardown` to tear the harness down on purpose."
    )]
    #[diagnostic(code(temper::drift::total_reap_wave))]
    TotalReapWave {
        /// How many byte-faithful projections the refused wave would have reaped.
        count: usize,
    },

    /// A re-read produced zero members for a whole layer the committed lock still
    /// declares — every embedded member of one host gone at once, the signature of a
    /// harness whose nested members vanish on re-emit. Refused at the cliff
    /// rather than dropped silently: the loss is loud because the
    /// prior lock still carries the layer, never because a projection's prose was
    /// mined. A genuine layer removal is the `--teardown` flag the author spells.
    #[error(
        "refusing to drop the whole `{host}` embedded-member layer: the committed lock declares {count} nested members under it and this re-emit derives none (a re-read mining no member where the lock still carries a layer). Pass `--teardown` to remove the layer on purpose."
    )]
    #[diagnostic(code(temper::drift::layer_dropped))]
    LayerDropped {
        /// The host member address (`kind:name`) whose embedded-member layer dropped.
        host: String,
        /// How many nested members the committed lock still declares under the host.
        count: usize,
    },

    /// A partial manifest rewrite would drop every discovered member of one collection
    /// while the payload declares none in its place — the whole live `hooks` (or
    /// `enabledPlugins`, `mcpServers`) block a settings.json rewrite would strand. Refused
    /// at the segment cliff, the whole-file [`TotalReapWave`](DriftError::TotalReapWave)
    /// doctrine carried down to a manifest's segments: a genuine segment
    /// teardown is the `--teardown` flag the author spells.
    #[error(
        "refusing to drop the whole `{collection}` collection of `{manifest}`: it carries {count} discovered member(s) on disk and this emit declares none in their place (a partial manifest rewrite would strand them silently). Pass `--teardown` to clear the collection on purpose."
    )]
    #[diagnostic(code(temper::drift::segment_reap_wave))]
    SegmentReapWave {
        /// The manifest whose collection would be emptied, harness-relative.
        manifest: String,
        /// The collection key (`hooks`, `enabledPlugins`, `mcpServers`) being emptied.
        collection: String,
        /// How many discovered members the collection carries on disk.
        count: usize,
    },

    /// A manifest no container member owns carries top-level keys the program does not
    /// declare. With no member to fingerprint the file, a hand-added key cannot be told
    /// from one temper wrote, so the whole-file rewrite would delete authored bytes no
    /// lock ever recorded; refused by name before a byte is written, `--teardown` or not.
    #[error(
        "refusing to delete {} from `{manifest}`: no member of this program owns that file, so these keys are ones no emit wrote. Declare a member that owns the file — re-running `temper install` hoists them into one — or delete them by hand.",
        crate::read::backticked(keys)
    )]
    #[diagnostic(code(temper::drift::ownerless_manifest_keys))]
    OwnerlessManifestKeys {
        /// The manifest carrying the undeclared keys, harness-relative.
        manifest: String,
        /// The undeclared top-level keys, sorted.
        keys: Vec<String>,
    },

    /// A manifest no container member owns carries registration entries (a hook group) that
    /// neither this emit renders nor any prior lock row records. The lock's registration rows
    /// are the only record of what an earlier emit wrote there, so an entry beyond them is
    /// hand-added; the whole-file rewrite would delete it, so emit refuses before a byte is
    /// written, `--teardown` or not.
    #[error(
        "refusing to delete registration entries under {} from `{manifest}`: no member of this program owns that file and no lock row records them, so no emit wrote them. Declare a member for each in the program, or delete them by hand.",
        crate::read::backticked(entries)
    )]
    #[diagnostic(code(temper::drift::ownerless_manifest_entries))]
    OwnerlessManifestEntries {
        /// The manifest carrying the unrecorded entries, harness-relative.
        manifest: String,
        /// Each entry's `<collection>.<key>` address, sorted.
        entries: Vec<String>,
    },

    /// A manifest no container member owns carries a registration entry whose bytes no
    /// longer hash to what the prior emit rendered there: a hand edit. The member that
    /// renders the entry owns it, so the edit belongs in its source; the whole-file rewrite
    /// would overwrite it, so emit refuses before a byte is written, `--teardown` or not.
    #[error(
        "refusing to overwrite hand-edited registration entries in `{manifest}`: {} drifted from what the last emit rendered. Move the edit into the owning member's source, or restore the entry by hand.",
        crate::read::backticked(members)
    )]
    #[diagnostic(code(temper::drift::ownerless_registration_drift))]
    OwnerlessRegistrationDrift {
        /// The manifest carrying the drifted entries, harness-relative.
        manifest: String,
        /// Each drifted entry's owning member address (`hook:PreToolUse:Bash`), sorted.
        members: Vec<String>,
    },

    /// The program or a projection did not reproduce byte-for-byte across a
    /// double-emit — two runs of the SDK program printed differing payloads, or one
    /// payload rendered a projection two ways: the authoring surface is
    /// nondeterministic (a timestamp, an unordered map surfacing into a field). Law 5
    /// makes this a loud failure rather than a silent churn the next `emit` would
    /// rewrite.
    #[error("emit is nondeterministic for {path} (a double-emit produced differing bytes)")]
    #[diagnostic(code(temper::drift::nondeterministic))]
    Nondeterministic {
        /// The path whose re-emit diverged: the program's entry when its two runs
        /// printed differing payloads, else the projection's source path.
        path: PathBuf,
    },

    /// The workspace lock could not be read for its last-applied fingerprints.
    #[error("failed to read lock {path}")]
    #[diagnostic(code(temper::drift::lock_read))]
    LockRead {
        /// The lock path whose read failed.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// The workspace lock is not valid TOML, so its fingerprints cannot be read
    /// or updated.
    #[error("failed to parse lock {path}")]
    #[diagnostic(code(temper::drift::lock_parse))]
    LockParse {
        /// The lock path that failed to parse.
        path: PathBuf,
        /// The TOML parse error.
        #[source]
        source: toml_edit::TomlError,
    },

    /// No SDK program exists at the harness workspace's entry point — the seam has
    /// nothing to compile from.
    #[error("no SDK program at {path} — the represented path requires one (install scaffolds it)")]
    #[diagnostic(code(temper::drift::no_sdk_program))]
    NoSdkProgram {
        /// The harness entry path that was expected but absent.
        path: PathBuf,
    },

    /// `node` could not be spawned to run the SDK program.
    #[error("failed to run the SDK program {path} (is `node` on PATH?)")]
    #[diagnostic(code(temper::drift::sdk_spawn))]
    SdkProgramSpawn {
        /// The harness entry path the process was invoked with.
        path: PathBuf,
        /// The underlying spawn error.
        #[source]
        source: std::io::Error,
    },

    /// The SDK program exited non-zero — a refusal
    /// or an authoring error; its stderr carries the reason.
    #[error("the SDK program {path} exited with a failure:\n{stderr}")]
    #[diagnostic(code(temper::drift::sdk_program_failed))]
    SdkProgramFailed {
        /// The harness entry path that failed.
        path: PathBuf,
        /// The program's captured stderr.
        stderr: String,
    },

    /// The program declares no typecheck — emit runs no program the consumer's own
    /// compiler has not checked, and never guesses which compiler that is.
    #[error("the SDK program {path} declares no typecheck")]
    #[diagnostic(
        code(temper::drift::typecheck_undeclared),
        help(
            "declare the compiler emit runs first: compose `const tsc = tool({{ package: \"typescript\", bin: \"tsc\" }})` in `members` and pass `typecheck: {{ tool: tsc, project: input(import.meta.url, \"./tsconfig.json\") }}` to `harness(...)`"
        )
    )]
    TypecheckUndeclared {
        /// The harness entry whose program declares none.
        path: PathBuf,
    },

    /// The typecheck the program declares names a tool the payload composes no member
    /// for, or a tool whose command has no runnable spelling — there is no compiler to run.
    #[error(
        "the program's typecheck names tool `{tool}`, which the harness does not compose as a `tool(...)` member with a `package`/`bin`, `file` or `system` command"
    )]
    #[diagnostic(code(temper::drift::typecheck_tool))]
    TypecheckTool {
        /// The tool address the typecheck declaration names.
        tool: String,
    },

    /// The typecheck's compiler could not be spawned — its command is not where the tool
    /// says it is (a `{ package, bin }` tool's anchored `.bin`, a `{ file }` tool's script,
    /// a `{ system }` tool on the PATH).
    #[error("failed to run the program's typecheck `{command}` (tool `{tool}`)")]
    #[diagnostic(
        code(temper::drift::typecheck_spawn),
        help(
            "install the compiler the typecheck's tool names (a `{{ package, bin }}` tool runs from its project's `node_modules/.bin`, the program's own when it names none), or point the typecheck at the tool that runs it"
        )
    )]
    TypecheckSpawn {
        /// The tool address the typecheck runs.
        tool: String,
        /// The command path emit tried to spawn.
        command: PathBuf,
        /// The underlying spawn error.
        #[source]
        source: std::io::Error,
    },

    /// The program's declared typecheck reported errors — the program is not the shape
    /// the SDK types it as, so emit runs none of it into the lock. The compiler's own
    /// diagnostics are the message.
    #[error(
        "the program's typecheck (`{tool}`, project {project}) reported errors:\n{diagnostics}"
    )]
    #[diagnostic(
        code(temper::drift::typecheck_failed),
        help("correct what the compiler reports, then re-run `emit`")
    )]
    TypecheckFailed {
        /// The tool address the typecheck ran.
        tool: String,
        /// The project file the compiler checked, harness-relative.
        project: String,
        /// The compiler's captured stdout and stderr.
        diagnostics: String,
    },

    /// The SDK program's stdout was not valid UTF-8 — the JSON pipe is text.
    #[error("the SDK program {path} printed non-UTF-8 output")]
    #[diagnostic(code(temper::drift::sdk_program_output))]
    SdkProgramOutput {
        /// The harness entry path whose output failed to decode.
        path: PathBuf,
        /// The underlying UTF-8 decode error.
        #[source]
        source: std::string::FromUtf8Error,
    },

    /// The SDK program's stdout did not parse as the seam's JSON payload.
    #[error("the SDK program {path} printed a payload that failed to parse")]
    #[diagnostic(code(temper::drift::payload_parse))]
    PayloadParse {
        /// The harness entry path whose payload failed to parse.
        path: PathBuf,
        /// The underlying JSON parse error.
        #[source]
        source: serde_json::Error,
    },

    /// The payload's pinned `version` does not match the engine's — the SDK and the
    /// engine have drifted out of the lockstep the seam requires.
    #[error(
        "the SDK program's payload declares seam version {got}; this engine reads version {SEAM_VERSION}"
    )]
    #[diagnostic(code(temper::drift::seam_version))]
    UnsupportedSeamVersion {
        /// The version the payload declared.
        got: u32,
    },

    /// A projected member's payload names a kind absent from the payload's own
    /// `declarations.kinds` family — the engine is kind-blind and has nowhere to read that kind's locus/format/unit-shape from.
    #[error(
        "member `{member}` names kind `{kind}`, which the payload's declarations carry no kind fact for"
    )]
    #[diagnostic(code(temper::drift::unknown_kind))]
    UnknownKind {
        /// The kind name the member declared.
        kind: String,
        /// The member that named it.
        member: String,
    },

    /// A tap handler's declared tool cannot be rendered into its command — it is neither
    /// `null` nor the address of a composed tool carrying a command.
    #[error("tap hook on `{event}`: {detail}")]
    #[diagnostic(
        code(temper::drift::tap_hook),
        help(
            "declare a telemetry verifier with `telemetry(events, {{ tool }})` from `@dtmd/temper`, naming a composed `tool(...)` member or none (the temper package's bin)"
        )
    )]
    TapHook {
        /// The lifecycle event the tap's registration keys under.
        event: String,
        /// What is wrong with the declared tool.
        detail: String,
    },

    /// Two telemetry declarations sharing one tap resolve to different commands — one tap
    /// runs one command, so neither is picked.
    #[error(
        "telemetry declarations `{first}` and `{second}` share the `{event}` tap but resolve to different commands (`{first_command}` and `{second_command}`)"
    )]
    #[diagnostic(
        code(temper::drift::tap_tool_disagreement),
        help(
            "point every telemetry declaration sharing a tap at one tool — one shared `tool(...)` member, or none on each (the temper package's bin)"
        )
    )]
    TapToolDisagreement {
        /// The lifecycle event the shared tap's registration keys under.
        event: String,
        /// The first declaration naming the tap.
        first: String,
        /// The command the first declaration's tool renders to.
        first_command: String,
        /// The declaration that disagrees with it.
        second: String,
        /// The command the second declaration's tool renders to.
        second_command: String,
    },

    /// A member's temper command cannot be rendered: its declared tool is no composed tool
    /// carrying a command.
    #[error("member `{member}`: its temper command does not render: {detail}")]
    #[diagnostic(
        code(temper::drift::temper_command),
        help(
            "the command is the tool the gate hooks run — name a composed `tool(...)` member in `gateHook(...)`, or none for the temper package's bin"
        )
    )]
    TemperCommand {
        /// The member spelling the command.
        member: String,
        /// Why the command could not be rendered.
        detail: String,
    },

    /// A gate hook's declared fact cannot be rendered into the registration it names: no
    /// `hook` registration sits at its event and matcher, its event is not one temper's
    /// gate rides, or its tool is no composed tool carrying a command.
    #[error("gate hook `{member}`: {detail}")]
    #[diagnostic(code(temper::drift::gate_hook))]
    GateHook {
        /// The gate hook's member name — its event, joined with its matcher.
        member: String,
        /// Why its command could not be rendered.
        detail: String,
        /// The remedy, naming the events the gate rides as install declares them.
        #[help]
        help: String,
    },

    /// A declared source dependency — a layout region's `import`, a composed-prose
    /// `include`, or a member's declared `input` — names a file that does not exist on
    /// disk. Refused before a byte is written: the author cannot produce output from a
    /// source that references content that is not there.
    #[error(
        "member `{member}` references `{import}`, resolving to `{path}`, which does not exist — a dangling reference"
    )]
    #[diagnostic(code(temper::drift::dangling_import))]
    DanglingImport {
        /// The referencing member's `kind:name` address.
        member: String,
        /// The reference the source declared, verbatim.
        import: String,
        /// The path the reference resolved to.
        path: PathBuf,
    },

    /// A declared source dependency — a composed-prose `include` or a member's declared
    /// `input` — resolves to a path with no relative spelling from the harness root: on
    /// Windows, a target on another drive, the one shape no run of `..` climbs to.
    /// Refused before a byte is written rather than recorded absolute: a lock row is
    /// committed, and an absolute one spells the checkout that emitted it and no other.
    #[error(
        "member `{member}` references `{import}`, which has no path relative to the harness root `{root}` — a lock row is committed and must resolve under the harness wherever it sits"
    )]
    #[diagnostic(code(temper::drift::unrooted_source_path))]
    UnrootedSourcePath {
        /// The referencing member's `kind:name` address.
        member: String,
        /// The reference the source declared, verbatim.
        import: String,
        /// The harness root the reference could not be spelled against.
        root: PathBuf,
    },

    /// A composed-prose include target's bytes are not valid UTF-8 — an include splices
    /// the target's text into the host projection, so a non-text target cannot be pulled
    /// in. Refused before a byte is written.
    #[error(
        "member `{member}` includes `{path}`, whose bytes are not valid UTF-8 — a composed-prose include pulls text, not binary"
    )]
    #[diagnostic(code(temper::drift::include_not_utf8))]
    IncludeNotUtf8 {
        /// The including member's `kind:name` address.
        member: String,
        /// The include target's path.
        path: String,
    },

    /// A composed-prose member's body carries a different number of include slots than
    /// the payload declares includes for it — a malformed seam (the SDK plants one slot
    /// per include). Refused before a byte is written.
    #[error(
        "member `{member}` declares {declared} include(s) but its body carries {slots} include slot(s) — a malformed seam"
    )]
    #[diagnostic(code(temper::drift::include_arity))]
    IncludeArity {
        /// The member's `kind:name` address.
        member: String,
        /// The number of includes the payload declares for the member.
        declared: usize,
        /// The number of include slots the member's body carries.
        slots: usize,
    },

    /// A member carries an authored body at a format that renders its fields alone — a
    /// `json-document` artifact is one JSON object, with no prose slot to render words
    /// into. Refused before a byte is written rather than projected without them: temper
    /// never drops authored words (invariant 3), and never silently degrades a projection
    /// it could refuse (invariant 6). The honest repair is the author's, not the engine's —
    /// there is no home to invent here.
    #[error(
        "member `{member}` carries an authored body, but its `{format}` format renders its fields alone — the words have no home in this format; move them to a body-bearing member or drop them at the source"
    )]
    #[diagnostic(code(temper::drift::body_has_no_home))]
    BodyHasNoHome {
        /// The member's `kind:name` address.
        member: String,
        /// The declared format label the member's kind carries.
        format: String,
    },

    /// A member's kind declares a **read face only** — `toml-document` has no write twin,
    /// and none is coming: emit's codomain is the committed tree, and a format joined for
    /// reading uncommitted documents has no projection to render. Refused loud rather than
    /// rendered through whichever encoder the write dispatch would otherwise fall through
    /// to, which would put a member's fields on disk in a format its author never declared
    /// (invariant 6: no path silently degrades).
    #[error(
        "member `{member}` declares format `{format}`, which is a read face only — it has no write face to project through"
    )]
    #[diagnostic(code(temper::drift::format_has_no_write_face))]
    FormatHasNoWriteFace {
        /// The member's `kind:name` address.
        member: String,
        /// The declared format label the member's kind carries.
        format: String,
    },

    /// A harness-level settings-residue key names a manifest no in-play kind declares — so
    /// there is no manifest to fold it into. Refused loud before a byte is written rather
    /// than shedding the authored key (invariant 6).
    #[error(
        "settings residue key `{key}` names manifest `{manifest}`, which no in-play kind declares — it has nowhere to land"
    )]
    #[diagnostic(code(temper::drift::unplaceable_settings))]
    UnplaceableSettings {
        /// The manifest the residue key named.
        manifest: String,
        /// The residue key that could not be placed.
        key: String,
    },

    /// A harness-level settings-residue key collides with a differing residue value already
    /// present in its manifest (a container member's field, or a duplicate settings row).
    /// Refused loud rather than silently shedding one of the two values (invariant 6).
    #[error(
        "settings residue key `{key}` collides with a differing value already in manifest `{manifest}`"
    )]
    #[diagnostic(code(temper::drift::settings_residue_collision))]
    SettingsResidueCollision {
        /// The manifest carrying the colliding key.
        manifest: String,
        /// The colliding residue key.
        key: String,
    },

    /// A pattern a member name cannot splice through: after a leading `**/` collapses to
    /// zero segments, what remains carries more than one `*`, or its one `*` sits outside
    /// the final segment. Either way name-splicing would leave a stray literal `*`
    /// (multi-star) or star a directory the name does not identify (a `*` above the
    /// leaf) in the derived path. Literal leading segments are *not* this fault — they
    /// are fixed placement, spliced verbatim — so the refusal is about where the one star
    /// may sit, never about depth. Refused loud before a byte is written (invariant 6)
    /// rather than emitting the nonsense path.
    #[error(
        "kind `{kind}` governs a flat file at glob `{glob}`, whose member name has no one path to splice onto — a name splices through exactly one `*`, confined to the glob's final segment (a leading `**/` collapses to nothing, and literal leading segments are fixed placement); this glob carries more than one `*`, or a `*` above the leaf"
    )]
    #[diagnostic(code(temper::drift::flat_glob_depth))]
    FlatGlobDepth {
        /// The kind whose glob cannot map its members to one projection path.
        kind: String,
        /// The offending glob, verbatim.
        glob: String,
    },

    /// A nested file member's path cannot be composed: its host's unit and the host
    /// template's pattern are the two halves it derives from, and one is missing. The
    /// child kind governs no glob of its own, so there is no second derivation to fall
    /// back on — refused loud before a byte is written (invariant 6) rather than guessing
    /// a locus.
    #[error(
        "nested file member `{member}` of kind `{kind}` has no path to compose: {detail} — a nested file child's path composes from its host's unit and the host template's pattern, and the pattern is the host kind's declared fact"
    )]
    #[diagnostic(code(temper::drift::nested_file_locus))]
    NestedFileLocus {
        /// The nested file kind whose member cannot be placed.
        kind: String,
        /// The member with no composable path, by its **whole address** — a nested child's
        /// `<host-address>/<kind>/<key>` when a host is named, its `<kind>:<name>` when
        /// none is — so two hosts' same-keyed children are refused under two addresses a
        /// reader can tell apart. A registration entry reaching here is a collection's,
        /// not a host's, and names its own key.
        member: String,
        /// Which half of the composition is missing.
        detail: String,
    },

    /// A member's name is one no template places whole and it declares no location. A
    /// `:`-joined identity spells the directories its placement spans, and that
    /// placement is a declared fact, never parsed back out of the name.
    #[error(
        "member `{member}` of kind `{kind}` declares no location and no template places its name whole (templates `{templates}`) — a `:`-prefixed identity's placement is declared as the member's `location`, relative to its locus root"
    )]
    #[diagnostic(code(temper::drift::unplaced_member))]
    UnplacedMember {
        /// The member's kind.
        kind: String,
        /// The member, by its whole address.
        member: String,
        /// The kind's templates, joined for display.
        templates: String,
    },

    /// A member's declared location cannot place it: not a plain relative path, or one
    /// the read side names as another identity.
    #[error("member `{member}` of kind `{kind}` declares location `{location}`: {detail}")]
    #[diagnostic(code(temper::drift::member_location))]
    MemberLocation {
        /// The member's kind.
        kind: String,
        /// The member, by its whole address.
        member: String,
        /// The declared location, verbatim.
        location: String,
        /// Why it cannot place the member.
        detail: String,
    },

    /// A member's name carries the `/` an address is cut at. A member's identity is a file
    /// stem or the one directory segment its glob stars — one address segment either way
    /// ([`crate::member_address::is_one_segment`]) — so a name carrying the separator
    /// shifts every address beneath the member by one segment, and splices a path the
    /// kind's own glob was never spelled to reach. Refused before either locus branch
    /// derives a path from it (invariant 6), never narrowed to the splice: a directory
    /// unit composes `<name>/<entry>` without splicing at all, so a splice-side guard
    /// would admit the slashed name for that one shape.
    #[error(
        "member name `{name}` of kind `{kind}` is not one address segment — a member's name is a file stem or the one directory segment its glob stars, so it is non-empty and carries no `/`, the separator an address is cut at and the one a projection path is placed with; a name carrying it addresses another member's leaf and places outside the kind's own glob"
    )]
    #[diagnostic(code(temper::drift::member_name_separator))]
    MemberNameSeparator {
        /// The kind the offending member declares.
        kind: String,
        /// The member name, verbatim.
        name: String,
    },

    /// Two members derive **one projection path**. Each would write the file and the
    /// one the emit loop reached last would silently win, its sibling's words lost with
    /// no finding to name them. Refused before a byte is written; the repair is the
    /// program's — rename or re-place one of the two.
    #[error(
        "members `{first}` and `{second}` both project to `{path}` — one path has one owner, so emitting both would let one silently overwrite the other"
    )]
    #[diagnostic(code(temper::drift::projection_path_collision))]
    ProjectionPathCollision {
        /// The harness-relative path both members derive.
        path: String,
        /// The first member (in program order) deriving the path, by whole address.
        first: String,
        /// The second member deriving the same path, by whole address.
        second: String,
    },

    /// A derived projection path the deriving kind's **own glob cannot find**. Placement
    /// and discovery are one round trip: emit splices a member's name through the glob
    /// `check` later walks, so a path outside that glob is written and locked yet
    /// ungoverned — the next `check` discovers nothing there, counts the kind `(0)`, and
    /// reports no finding to name the hole (invariant 6: no path silently degrades, and
    /// every declared fact reaches a row or a finding). Refused before a byte is written;
    /// the repair is the declaration's — a directory-unit kind lands its entry one segment
    /// deep, so its glob is `*/<entry>`, never the bare `<entry>`.
    #[error(
        "member `{member}` projects to `{path}`, which kind `{kind}`'s own glob `{glob}` cannot find — placement and discovery are one round trip, so this projection would be written and locked yet never discovered, leaving the kind counted `(0)` with no finding to name it"
    )]
    #[diagnostic(code(temper::drift::ungoverned_projection))]
    UngovernedProjection {
        /// The kind whose glob cannot find its own member's projection.
        kind: String,
        /// The member's **whole address** — a nested file child's
        /// `<host-address>/<kind>/<key>`, a top-level member's `<kind>:<name>`.
        member: String,
        /// The derived path, relative to the locus the glob is rooted at.
        path: String,
        /// The glob that cannot find it, verbatim.
        glob: String,
    },

    /// A derived projection path the deriving kind's glob finds but its file locus
    /// **excludes**. Membership is the template less the excluded paths, so discovery never
    /// walks an excluded path: a projection written there is locked yet never discovered,
    /// the same silent hole [`UngovernedProjection`](DriftError::UngovernedProjection)
    /// refuses. Refused before a byte is written; the repair is the declaration's — rename
    /// the member or drop the path from the kind's `exclude`.
    #[error(
        "member `{member}` projects to `{path}`, which kind `{kind}` excludes from its file locus — discovery never walks an excluded path, so this projection would be written and locked yet never discovered"
    )]
    #[diagnostic(code(temper::drift::excluded_projection))]
    ExcludedProjection {
        /// The kind whose locus excludes its own member's projection.
        kind: String,
        /// The member's **whole address**, as [`UngovernedProjection`](DriftError::UngovernedProjection)
        /// names it.
        member: String,
        /// The derived path, harness-relative — the spelling the kind's `exclude` lists.
        path: String,
    },

    /// A derived projection path the deriving kind's glob finds but one of its subkinds'
    /// loci governs. A document's kind is its position alone, so a base member written there
    /// would read back as the subkind's member — locked under one address, discovered under
    /// another. Refused before a byte is written; the repair is the declaration's — declare
    /// the member under the subkind, or rename it out of the subkind's locus.
    #[error(
        "member `{member}` projects to `{path}`, which lies in subkind `{subkind}`'s locus — kind `{kind}` cedes that locus to its subkind, so this projection would read back as a `{subkind}` member"
    )]
    #[diagnostic(code(temper::drift::subkind_projection))]
    SubkindProjection {
        /// The base kind whose member was placed in its subkind's locus.
        kind: String,
        /// The subkind whose locus governs the path.
        subkind: String,
        /// The member's **whole address**, as [`UngovernedProjection`](DriftError::UngovernedProjection)
        /// names it.
        member: String,
        /// The derived path, harness-relative.
        path: String,
    },

    /// A derived projection path the deriving kind's glob finds but a directory-unit host's
    /// member unit holds: the kind's any-depth reach cedes that subtree to the host's
    /// template, so a member written there would read back as the host's file. Refused
    /// before a byte is written; the repair is to place the member outside the host's unit.
    #[error(
        "member `{member}` projects to `{path}`, which lies inside a `{host}` member's unit — kind `{kind}` cedes that subtree to `{host}`'s template, so this projection would never read back as a `{kind}` member"
    )]
    #[diagnostic(code(temper::drift::host_unit_projection))]
    HostUnitProjection {
        /// The kind whose member was placed inside the host's unit.
        kind: String,
        /// The directory-unit host whose unit subtree holds the path.
        host: String,
        /// The member's **whole address**.
        member: String,
        /// The derived path, harness-relative.
        path: String,
    },

    /// A **cycle** in the declared kind graph's file-template edges: a kind whose nested
    /// file layer reaches, through its children's own layers, back to itself. A nested
    /// file child's unit composes under its host's, so a cycle declares a member whose
    /// locus is its own descendant's — a placement with no root to compose from, and a
    /// discovery walk with no base case to terminate at. Arbitrary **depth** is the model's
    /// (`specs/model/representation.md`, "nesting"); a kind containing itself is not depth
    /// but a declaration that names no path, so it is refused where it is declared rather
    /// than recursed into and silently truncated (invariant 6).
    #[error(
        "the declared kinds template a cycle of nested file layers: {cycle} — a nested file child's unit composes under its host's, so a kind reaching back to itself declares a locus with no root to compose from and a discovery walk with no base case; nesting reaches arbitrary depth through distinct declared layers, never through a kind containing itself"
    )]
    #[diagnostic(code(temper::drift::template_cycle))]
    TemplateCycle {
        /// The cycle, spelled host-to-child and closing on the kind it started at
        /// (`page -> page`, `area -> page -> area`).
        cycle: String,
    },

    /// An `at` locus member's root path falls under the workspace directory. The workspace
    /// is discovery's own reserved territory and never a projection target; a member rooted
    /// there would emit and lock but stay undiscoverable, a silent divergence between
    /// declaration and reachability.
    #[error(
        "member `{member}` of kind `{kind}` has an `at` locus rooted at `{root}`, which falls under the workspace directory `.temper/` — a member rooted under the workspace would emit and lock but never be discoverable by design"
    )]
    #[diagnostic(code(temper::drift::at_locus_under_workspace))]
    AtLocusUnderWorkspace {
        /// The member's `kind:name` address.
        member: String,
        /// The kind the member declares.
        kind: String,
        /// The `at` locus root the member declares.
        root: String,
    },

    /// A committed lock carries a present-but-malformed declaration row — a required
    /// column absent, a column the wrong type, a malformed nested element, or a label
    /// outside its closed vocabulary. Surfaced at load rather than silently dropped: a
    /// dropped row would narrow the gate's verdict against a corrupt lock.
    #[error(transparent)]
    #[diagnostic(transparent)]
    LockRow(#[from] LockRowError),
}

impl From<crate::hash::ReadUtf8Error> for DriftError {
    fn from(err: crate::hash::ReadUtf8Error) -> Self {
        match err {
            crate::hash::ReadUtf8Error::Io { path, source } => Self::Read { path, source },
            crate::hash::ReadUtf8Error::NotUtf8 { path, source } => {
                Self::ReadNotUtf8 { path, source }
            }
        }
    }
}

/// One row of the `lock.toml` roll-up index: an artifact's identity, its source
/// provenance, and its two freshness facts — disk-vs-lock drift's whole comparison.
/// Shared by every kind —
/// a `[[skill]]`, `[[rule]]`, and every custom `[[<kind>]]` row all carry the same
/// columns.
///
/// `pub(crate)` so `emit` can build the row for a freshly projected member and hand it
/// to [`write_rollup`] rather than re-deriving the fingerprints.
pub(crate) struct RollupEntry {
    /// Artifact name (and its `<kind>/<name>/` surface directory).
    pub(crate) name: String,
    /// The host member's **own whole address**, carried straight from the payload's own
    /// `host` column — present for a nested **file** child and absent at every other
    /// locus. It is what lets a lock-row reader spell the row's member address by the
    /// one grammar ([`member_address_under`]): a nested child's identity *is* its
    /// `<host-address>/<kind>/<key>` address, so `name` alone names two same-keyed
    /// children under different hosts the same way. Absent, `name` keeps meaning the
    /// member's own key and the address is its kind joined onto it, so every reader of
    /// `name` is unchanged.
    pub(crate) host: Option<String>,
    /// The member's declared location, carried from the payload — absent where the name
    /// placed whole, so such a row is byte-identical to one written before the column.
    pub(crate) location: Option<String>,
    /// Path to the original source file, as given relative to the harness arg.
    pub(crate) source_path: HarnessRelativePath,
    /// SHA-256 of the authored source bytes — the **source freshness fact**, the
    /// anchor source-drift detection compares against.
    pub(crate) source_hash: String,
    /// SHA-256 of the last emitted projection — the **emit freshness fact**, the
    /// baseline the root `fresh` clause's projection judge compares a committed output
    /// against. At import it provisionally equals `source_hash`: no `emit` has run
    /// yet, so the last thing projected onto the source is the source as imported
    /// (`emit` advances it once it lands).
    pub(crate) emit_hash: String,
}

/// Write the `<into>/lock.toml` roll-up: one `[[<kind>]]` table per emitted member,
/// key-sorted, each with `name`, the `host` a nested child carries, `source_path`,
/// `source_hash`, and the `emit_hash` fingerprint. `emit` is the sole caller: a kind
/// with no emitted member simply has no entry, matching the toml round-trip reality —
/// an empty `ArrayOfTables` emits nothing, so a written-then-vanished section would
/// break idempotence against a re-parse that never sees it.
///
/// The file opens with the engine stamp — [`ENGINE_KEY`] carrying [`crate::ENGINE_STAMP`], the
/// engine that wrote this lock. A root TOML key must precede every table, so the stamp is
/// the file's first line by necessity, not by taste; the read side lifts it through
/// [`read_engine`].
///
/// After the per-member sections come the program's **declaration rows** — kind facts,
/// clauses, requirements, assembly facts under an implicit `[declaration]` table; the
/// gate side derives them from its one parsed document through [`declarations_from_doc`],
/// and the other read verbs take [`read_declarations`]. The `nested_member` family
/// carries the program's own embedded-member facts *and* the rows emit derives from
/// layout sources in the same pass (`emit` merges them before this write), so a layout
/// document's members reach the lock as declaration rows without a projection of their
/// own. `source_deps` carries the fingerprinted content dependencies — the layout
/// sources' imports, the composed prose's includes, the declaring members' inputs — each
/// written into the same `[declaration]` table under its own family; `layout_prose` is
/// what those sources' *verbatim* prose
/// regions captured, the span an import region has no equivalent of; `layout_sources`
/// records that emit read each layout document at all, the one fact about a layout host
/// that does not depend on what its body had to give.
pub(crate) fn write_rollup(
    into: &Path,
    rollups: &BTreeMap<String, Vec<RollupEntry>>,
    declarations: &Declarations,
    source_deps: &SourceDeps<'_>,
    layout_prose: &[LayoutProseRow],
    layout_sources: &[LayoutSourceRow],
) -> Result<(), DriftError> {
    let mut doc = DocumentMut::new();
    doc[ENGINE_KEY] = value(crate::ENGINE_STAMP);
    for (kind, rows) in rollups {
        doc[kind.as_str()] = Item::ArrayOfTables(rollup_tables(rows));
    }
    declarations.write_into(&mut doc);
    write_source_deps(&mut doc, LAYOUT_IMPORT_FAMILY, source_deps.layout_imports);
    write_source_deps(&mut doc, INCLUDE_FAMILY, source_deps.includes);
    write_source_deps(&mut doc, INPUT_FAMILY, source_deps.inputs);
    write_source_deps(&mut doc, MODULE_FAMILY, source_deps.modules);
    write_path_claims(&mut doc, source_deps.claims);
    write_layout_prose(&mut doc, layout_prose);
    write_layout_sources(&mut doc, layout_sources);

    let path = into.join(crate::LOCK_FILENAME);
    crate::fs_util::write_creating_parents(&path, doc.to_string().as_bytes())
        .map_err(|source| DriftError::Write { path, source })
}

/// Build the `ArrayOfTables` for one kind's roll-up rows — the shared columns
/// (`name`, `host`, `source_path`, `source_hash`, `emit_hash`) in a fixed order, one
/// table per entry.
///
/// `host` is written only where the member has one — a nested **file** child
/// ([`RollupEntry::host`]). A top-level row is byte-identical to the one an engine
/// before the column wrote, so no committed lock moves on this column's account.
fn rollup_tables(rollup: &[RollupEntry]) -> ArrayOfTables {
    let mut tables = ArrayOfTables::new();
    for entry in rollup {
        let mut table = Table::new();
        table["name"] = value(entry.name.clone());
        if let Some(host) = &entry.host {
            table["host"] = value(host.clone());
        }
        if let Some(location) = &entry.location {
            table["location"] = value(location.clone());
        }
        table["source_path"] = value(String::from(entry.source_path.clone()));
        table["source_hash"] = value(entry.source_hash.clone());
        table["emit_hash"] = value(entry.emit_hash.clone());
        tables.push(table);
    }
    tables
}

/// A present declaration row the lock reader could not lift. The lock is tool-written
/// and never hand-patched, so a row the SDK could not have emitted is a corrupt lock
/// rejected loud at load, never a silently dropped row narrowing the gate's verdict. A
/// missing lock, an absent family, and an absent optional column stay legitimate
/// absence — only a *present* row that fails its lift is an error.
#[derive(Debug, Clone, thiserror::Error, miette::Diagnostic)]
#[diagnostic(code(temper::drift::lock_row))]
pub enum LockRowError {
    /// A present row omits a column its family requires.
    #[error("lock `{family}` declaration row is missing the required `{column}` column")]
    MissingColumn {
        /// The declaration family the row belongs to.
        family: String,
        /// The absent required column.
        column: String,
    },
    /// A present row's column is not the TOML type its family declares.
    #[error("lock `{family}` declaration row column `{column}` is not the expected {want}")]
    WrongType {
        /// The declaration family the row belongs to.
        family: String,
        /// The mis-typed column.
        column: String,
        /// The type the column was expected to hold.
        want: String,
    },
    /// A present family is not the array-of-tables shape the reader expects.
    #[error("lock `{family}` declaration family is not an array of tables")]
    FamilyShape {
        /// The mis-shaped declaration family.
        family: String,
    },
    /// A present single-row family (the typecheck) is not the one table the reader expects.
    #[error("lock `{family}` declaration row is not a table")]
    RowShape {
        /// The mis-shaped single-row family.
        family: String,
    },
    /// A present row carries a label outside its column's closed vocabulary.
    #[error(
        "lock `{family}` declaration row column `{column}` value `{value}` is outside the closed vocabulary"
    )]
    Vocabulary {
        /// The declaration family the row belongs to.
        family: String,
        /// The column carrying the out-of-vocabulary label.
        column: String,
        /// The unrecognized label.
        value: String,
    },
    /// A subkind row's `base` names no kind in play, or its locus does not lie within the
    /// base's.
    #[error("lock `kind` declaration row `{kind}` is a subkind of `{base}`, but {reason}")]
    Subkind {
        /// The subkind's bare name.
        kind: String,
        /// The base its row names.
        base: String,
        /// What the row gets wrong about its base.
        reason: String,
    },
}

/// A declaration-row column problem before the family that scopes it is known — the
/// per-column lifts raise this, and [`family`] attaches the family name to make a
/// [`LockRowError`].
#[derive(Debug)]
enum RowError {
    Missing { column: String },
    WrongType { column: String, want: &'static str },
    Vocabulary { column: String, value: String },
}

impl RowError {
    fn missing(column: &str) -> Self {
        Self::Missing {
            column: column.to_string(),
        }
    }

    fn wrong(column: &str, want: &'static str) -> Self {
        Self::WrongType {
            column: column.to_string(),
            want,
        }
    }

    fn vocabulary(column: &str, value: String) -> Self {
        Self::Vocabulary {
            column: column.to_string(),
            value,
        }
    }

    /// Scope this column problem to `family`, producing the surfaced [`LockRowError`].
    fn at(self, family: &str) -> LockRowError {
        match self {
            RowError::Missing { column } => LockRowError::MissingColumn {
                family: family.to_string(),
                column,
            },
            RowError::WrongType { column, want } => LockRowError::WrongType {
                family: family.to_string(),
                column,
                want: want.to_string(),
            },
            RowError::Vocabulary { column, value } => LockRowError::Vocabulary {
                family: family.to_string(),
                column,
                value,
            },
        }
    }
}

// ---------------------------------------------------------------------------
// emit — the write direction
// ---------------------------------------------------------------------------

/// The marker the SDK plants in a composed-prose body per include, in authored order —
/// `U+0001`, the include counterpart to the SDK's `U+0000` mention marker (`prose.ts`).
/// A rendered body carries no mention markers (those resolve to display text SDK-side),
/// so splitting a body on this byte recovers the literal chunks the include contents
/// interleave between.
const INCLUDE_SLOT: char = '\u{1}';

/// Options controlling an [`emit`] run.
#[derive(Debug, Clone, Copy, Default)]
pub struct EmitOptions {
    /// When set, compute every projection and report it but write nothing — neither
    /// the re-emitted harness sources nor the updated lock fingerprints.
    pub dry_run: bool,
    /// Refuse network access — the CI posture.
    /// `emit` performs no network I/O today (it compiles a materialized
    /// surface), so this changes nothing yet; accepted for CLI-surface / CI parity.
    pub frozen: bool,
    /// Spell a full teardown: let a reap wave that would delete every live
    /// projection through instead of refusing it. Off by default, so the cliff
    /// refusal guards a re-rooted workspace (or any wholesale ownerless sweep)
    /// unless the author names the teardown on purpose.
    pub teardown: bool,
}

/// One artifact's outcome from an [`emit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmitOutcome {
    /// The projection was re-emitted whole to match the surface (or, under
    /// `--dry-run`, would have been): its bytes differed from disk, or the source
    /// was absent. The source side moved — the bytes replaced were temper's own
    /// (they hashed to the prior lock's `emit_hash`), or no prior lock row
    /// fingerprinted them at all. Bytes that *did* differ from their fingerprint
    /// report [`Overwritten`](EmitOutcome::Overwritten) instead.
    Emitted,
    /// The projection was re-emitted whole over bytes that did not hash to the prior
    /// lock's recorded `emit_hash` — a hand edit, or some other out-of-band change.
    /// Regenerating is right (emit is total and write-only); the silence was not, so the
    /// replaced bytes are named here instead of riding the same line a plain source-side
    /// re-emit does. The owned-side sibling of [`OrphanDrift`](EmitOutcome::OrphanDrift),
    /// off the same fingerprint column: there the bytes are ownerless and survive, here a
    /// member owns them and they are replaced. Line-ending-blind, so a CRLF-filtered
    /// checkout is plain [`Emitted`](EmitOutcome::Emitted); absent a prior row —
    /// a first emit, adoption's included — so is overwriting bytes no lock ever
    /// fingerprinted.
    Overwritten,
    /// The re-emitted projection already sat on disk byte-for-byte; nothing to
    /// write. The idempotent no-op — a re-run of a clean emit lands here for every
    /// artifact.
    Unchanged,
    /// The prior lock named this projection but no current member owns it (its
    /// member was dropped from the program), and the on-disk bytes still hashed to
    /// the lock's recorded `emit_hash` — temper wrote every one of those bytes, so
    /// deleting it (or, under `--dry-run`, reporting that it would be deleted)
    /// loses nothing authored.
    Reaped,
    /// The prior lock named this projection but no current member owns it, and the
    /// on-disk bytes no longer hash to the lock's recorded `emit_hash` — a hand
    /// edit, or some other out-of-band change. Left on disk and only reported:
    /// deleting hand-authored bytes is never the safe default.
    OrphanDrift,
    /// A discovered manifest member — a hook, an installed plugin, an MCP server, or an
    /// opaque residue key — the on-disk manifest carried and the payload no longer
    /// declares. A represented manifest is regenerated whole, so an undeclared member would
    /// vanish with no finding; this names it in the reap ledger instead. The segment-level
    /// peer of [`Reaped`](EmitOutcome::Reaped): temper wrote the manifest, so dropping the
    /// member loses nothing authored, but the drop is surfaced, never silent.
    MemberReaped,
}

impl EmitOutcome {
    /// The lower-case label used in the rendered report and stable for tests.
    #[must_use]
    fn label(self) -> &'static str {
        match self {
            EmitOutcome::Emitted => "emitted",
            EmitOutcome::Overwritten => "overwritten",
            EmitOutcome::Unchanged => "unchanged",
            EmitOutcome::Reaped => "reaped",
            EmitOutcome::OrphanDrift => "orphan-drift",
            EmitOutcome::MemberReaped => "member-reaped",
        }
    }
}

/// One row of an [`EmitReport`]: which artifact, of which kind, located where, and
/// the outcome emit produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmitEntry {
    /// The artifact kind — the payload member's bare kind name (`"skill"`, `"rule"`, …).
    pub kind: String,
    /// The artifact name (its surface name).
    pub name: String,
    /// The on-disk source path the projection targeted.
    pub source_path: PathBuf,
    /// What `emit` did (or would do, under `--dry-run`) for this artifact.
    pub outcome: EmitOutcome,
}

/// The typed result of an [`emit`]: every current artifact's outcome, in the
/// payload's stable load order (kind-then-name), followed by an entry for every
/// lock-known projection the payload no longer owns (reaped or drifted-orphan).
/// Renders nothing itself — [`render_emit`] turns it into text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmitReport {
    /// Every projected artifact, across every kind the payload names, plus any
    /// ownerless projection the prior lock still named.
    pub entries: Vec<EmitEntry>,
    /// Every input row the prior lock fingerprinted that this emit writes no row for.
    pub dropped_inputs: Vec<DroppedInput>,
}

/// An input the prior lock fingerprinted and this emit no longer does: the member that
/// declared it, its path, and, when a path claim still names the path, the member whose
/// `input()` declaration would restore the fingerprint. Reported, never refused: a
/// claim taking over a file's fingerprint is a legitimate upgrade, so the drop is only
/// made visible on the emit that makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DroppedInput {
    /// The member the prior lock's input row named.
    pub member: String,
    /// The input's path, relative to the harness root.
    pub source_path: HarnessRelativePath,
    /// The member still claiming the path by path alone, whose `inputs` would restore
    /// the fingerprint; `None` when nothing in the program names the path any more.
    pub restored_by: Option<String>,
}

/// The prior lock's input rows this emit's `current` rows no longer carry, each keyed
/// by member and path, paired with the path claim that still names it (the dropping
/// member's own claim first, else any member's).
fn dropped_inputs(
    prior: &[LayoutImportRow],
    current: &[LayoutImportRow],
    claims: &[PathClaimRow],
) -> Vec<DroppedInput> {
    let kept: BTreeSet<(&str, &HarnessRelativePath)> = current
        .iter()
        .map(|row| (row.member.as_str(), &row.source_path))
        .collect();
    let mut dropped: Vec<DroppedInput> = Vec::new();
    for row in prior {
        if kept.contains(&(row.member.as_str(), &row.source_path)) {
            continue;
        }
        let naming = || claims.iter().filter(|c| c.source_path == row.source_path);
        let restored_by = naming()
            .find(|claim| claim.member == row.member)
            .or_else(|| naming().next())
            .map(|claim| claim.member.clone());
        let entry = DroppedInput {
            member: row.member.clone(),
            source_path: row.source_path.clone(),
            restored_by,
        };
        if !dropped.contains(&entry) {
            dropped.push(entry);
        }
    }
    dropped
}

/// The engine's pinned seam version — the JSON pipe rides it in lockstep with the
/// SDK's own `SEAM_VERSION`.
pub const SEAM_VERSION: u32 = 2;

/// One projected member's erased payload — the SDK's whole output surface for a
/// member that lives at a path locus (`sdk/src/generated/PayloadMember`). An
/// embedded member never appears here (it carries no standalone projection); its
/// facts ride the [`NestedMemberRow`] family instead.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct PayloadMember {
    /// The kind's bare name — joins this payload's own `declarations.kinds` family.
    pub kind: String,
    /// Identity within the kind.
    pub name: String,
    /// The host member's **own whole address** — the member this one's unit composes
    /// under. Carried by a **nested file** child, whose path is its host's unit joined
    /// with the host template's pattern; absent at every other locus.
    ///
    /// `<kind>:<name>` for a top-level host, and the host's own
    /// `<host-address>/<kind>/<key>` when the host is itself nested: deriving this
    /// member's path means deriving its host's unit, which means knowing the host's own
    /// host, so the column carries the whole chain rather than the nearest link
    /// (`specs/model/representation.md`, "nesting").
    #[serde(default)]
    pub host: Option<String>,
    /// Where the member's file sits, relative to its locus root — the kind's `locus`
    /// root, or its host's unit for a nested file child. Declared where no template can
    /// place the name whole (a `:`-prefixed identity such as `apps:web:CLAUDE`); absent,
    /// the name is placed whole through the first template that can.
    #[serde(default)]
    #[ts(optional)]
    pub location: Option<String>,
    /// The kind's typed fields, flat and ordered — the projected frontmatter. The
    /// value is arbitrary JSON, so the seam type is `unknown`, never a serde_json
    /// binding — the SDK reads the field values, never the engine over this pipe.
    #[ts(type = "Array<[string, unknown]>")]
    pub fields: Vec<(String, JsonValue)>,
    /// The resolved prose body, byte-faithful.
    pub body: String,
    /// The resolved `file()` asset's absolute path, when the member's prose is
    /// `file()` — absent for `text`/`blocks` prose or no prose.
    #[serde(default)]
    pub source_path: Option<String>,
}

/// The whole seam payload the SDK pipe prints to stdout: the declaration rows and
/// every projected member's erased payload. The engine is the sole compiler of every projection and the whole lock
/// from this one value — no harness re-supply, the payload IS the source.
///
/// Not `Eq`: its declarations may carry `f64` `range` bounds ([`RangeBoundRow`]).
#[derive(Debug, Clone, Deserialize, PartialEq, ts_rs::TS)]
pub struct Payload {
    /// The pinned seam version this payload was compiled against.
    pub version: u32,
    /// The program's declaration rows.
    pub declarations: Declarations,
    /// Every projected member.
    pub members: Vec<PayloadMember>,
}

/// The reserved key a gate hook's registration row carries the address of the tool it runs
/// under (`null` declaring none) — the SDK's `GATE_TOOL_KEY`. Colon-qualified so no typed
/// `Hook` field can spell it; [`gate_rendered_fields`] consumes it before a byte is
/// projected, so the bytes a gate hook runs have one home, the engine's.
const GATE_TOOL_KEY: &str = "temper:gate-tool";

/// The reserved key a delivery hook's row carries its tool address under — the SDK's
/// `DELIVER_TOOL_KEY`. Its own key because the delivery rides `PostToolUse` beside the
/// guard, so the event alone cannot name the verb.
const DELIVER_TOOL_KEY: &str = "temper:deliver-tool";

/// The reserved key a tap handler carries its telemetry declaration's tool address under
/// (`null` declaring none) — the SDK's `TAP_TOOL_KEY`. On the handler, not the row, because
/// a tap joins an authored group at its (event, matcher) as a further handler.
const TAP_TOOL_KEY: &str = "temper:tap-tool";

/// The reserved key a tap handler carries the name of its telemetry declaration under —
/// the SDK's `TAP_DECLARATION_KEY`. Read only to name both sides of a tool disagreement;
/// [`tap_rendered_handlers`] drops it before a byte is projected.
const TAP_DECLARATION_KEY: &str = "temper:tap-declaration";

/// The reserved key a member carries the address of the tool its temper command runs under
/// (`null` declaring none) — the SDK's `COMMAND_TOOL_KEY`. [`command_rendered`] consumes it
/// and writes the rendered program wherever the member spells [`COMMAND_SLOT`].
const COMMAND_TOOL_KEY: &str = "temper:command-tool";

/// Where a member carrying [`COMMAND_TOOL_KEY`] places its rendered temper command — the
/// SDK's `COMMAND_SLOT`.
const COMMAND_SLOT: &str = "{{temper:command}}";

/// `fields` and `body` with the temper command rendered: a member carrying
/// [`COMMAND_TOOL_KEY`] drops it, and every [`COMMAND_SLOT`] in its body and its field
/// strings becomes the program its declared tool renders to, spelled as a gate hook runs
/// it. A member carrying none comes back as is.
///
/// Refuses a tool that does not render — the SDK builds the fact, so it is a malformed
/// payload, never something to skip.
fn command_rendered(
    member: &PayloadMember,
    body: String,
    tools: &RunnerTools<'_>,
) -> Result<(Vec<(String, JsonValue)>, String), DriftError> {
    let Some(declared) = member
        .fields
        .iter()
        .find_map(|(name, value)| (name == COMMAND_TOOL_KEY).then_some(value))
    else {
        return Ok((member.fields.clone(), body));
    };
    let program = tools
        .program(declared)
        .map_err(|detail| DriftError::TemperCommand {
            member: payload_member_address(member),
            detail,
        })?;
    fn render(value: &mut JsonValue, program: &str) {
        match value {
            JsonValue::String(text) => *text = text.replace(COMMAND_SLOT, program),
            JsonValue::Array(items) => items.iter_mut().for_each(|item| render(item, program)),
            JsonValue::Object(map) => map.values_mut().for_each(|item| render(item, program)),
            _ => {}
        }
    }
    let fields = member
        .fields
        .iter()
        .filter(|(name, _)| name != COMMAND_TOOL_KEY)
        .map(|(name, value)| {
            let mut value = value.clone();
            render(&mut value, &program);
            (name.clone(), value)
        })
        .collect();
    Ok((fields, body.replace(COMMAND_SLOT, &program)))
}

/// The composed tools a gate hook or tap may name, and where the program's workspace sits
/// from the project root a rendered command is anchored at.
struct RunnerTools<'a> {
    nested_members: &'a [NestedMemberRow],
    /// The workspace dir as a project-root-relative shell path (`./.temper`).
    workspace: String,
}

impl<'a> RunnerTools<'a> {
    fn new(nested_members: &'a [NestedMemberRow], workspace_dir: &Path) -> Self {
        let name = crate::path::normalize_path(workspace_dir)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        let workspace = name.map_or_else(|| ".".to_string(), |name| format!("./{name}"));
        Self {
            nested_members,
            workspace,
        }
    }

    /// The program path a runner's declared tool renders to — the word a gate or tap
    /// command probes and runs, resolved at the project root. `null` is the temper
    /// package's bin, at the anchored `.bin` path the program's package manager lays out.
    fn program(&self, declared: &JsonValue) -> Result<String, String> {
        let address = match declared {
            JsonValue::Null => return Ok(self.package_bin(crate::install::DEFAULT_GATE_BINARY)),
            JsonValue::String(address) => address,
            _ => {
                return Err(format!(
                    "its tool must be `null` or a tool's address, got {declared}"
                ));
            }
        };
        let tool = self
            .nested_members
            .iter()
            .find(|row| {
                row.kind == TOOL_KIND
                    && row.host == contract::ROOT_OWNER
                    && crate::member_address::nested_address(&row.host, &row.kind, &row.key)
                        == *address
            })
            .ok_or_else(|| {
                format!("it names tool `{address}`, which the program does not compose")
            })?;
        let leaf = |name: &str| {
            tool.leaves
                .get(name)
                .and_then(crate::extract::Leaf::text)
                .filter(|value| !value.is_empty())
        };
        if let Some(bin) = leaf(TOOL_BIN_LEAF).filter(|_| leaf(TOOL_PACKAGE_LEAF).is_some()) {
            return Ok(match leaf(TOOL_PROJECT_LEAF) {
                Some(project) => project_bin(project, bin),
                None => self.package_bin(bin),
            });
        }
        if let Some(file) = leaf(TOOL_FILE_LEAF) {
            return Ok(
                if file.starts_with('/') || file.starts_with("./") || file.starts_with("../") {
                    file.to_string()
                } else {
                    format!("./{file}")
                },
            );
        }
        leaf(TOOL_SYSTEM_LEAF)
            .map(str::to_string)
            .ok_or_else(|| format!("its tool `{address}` carries no command"))
    }

    fn package_bin(&self, bin: &str) -> String {
        format!("{}/node_modules/.bin/{bin}", self.workspace)
    }
}

/// A project tool's anchored bin, as a project-root-relative shell path: the repository
/// root is the project root a rendered command enters.
fn project_bin(project: &str, bin: &str) -> String {
    match project.trim_start_matches("./").trim_end_matches('/') {
        "" | "." => format!("./node_modules/.bin/{bin}"),
        project => format!("./{project}/node_modules/.bin/{bin}"),
    }
}

/// Render every tap handler in `fields`' handler array in place: a handler carrying
/// [`TAP_TOOL_KEY`] drops it and gains the `command` rendered from its declared tool. Tap
/// handlers whose tools render alike are one tap, so every one after the first is dropped.
/// Returns whether a handler was rendered.
///
/// Refuses a tool that does not render — the SDK builds the fact, so it is a malformed
/// payload, never something to skip — and two tap handlers whose tools render differently,
/// naming both declarations, since one tap runs one command and neither is picked.
fn tap_rendered_handlers(
    registration_key: &str,
    fields: &mut [(String, JsonValue)],
    tools: &RunnerTools<'_>,
) -> Result<bool, DriftError> {
    let Some(handlers) = fields
        .iter_mut()
        .find(|(name, _)| name == crate::kind::HOOK_HANDLER_KEY)
        .and_then(|(_, handlers)| handlers.as_array_mut())
    else {
        return Ok(false);
    };
    // The first tap handler's rendered program and declaration; a later agreeing tap is
    // marked for removal by its index.
    let mut first: Option<(String, String)> = None;
    let mut merged = Vec::new();
    for (index, handler) in handlers.iter_mut().enumerate() {
        let Some(handler) = handler.as_object_mut() else {
            continue;
        };
        let Some(declared) = handler.remove(TAP_TOOL_KEY) else {
            continue;
        };
        let named = match handler.remove(TAP_DECLARATION_KEY) {
            Some(JsonValue::String(named)) => named,
            _ => String::new(),
        };
        let program = tools
            .program(&declared)
            .map_err(|detail| DriftError::TapHook {
                event: registration_key.to_string(),
                detail,
            })?;
        match &first {
            Some((resolved, _)) if *resolved == program => {
                merged.push(index);
                continue;
            }
            Some((resolved, prior)) => {
                return Err(DriftError::TapToolDisagreement {
                    event: registration_key.to_string(),
                    first: prior.clone(),
                    first_command: resolved.clone(),
                    second: named,
                    second_command: program,
                });
            }
            None => first = Some((program.clone(), named)),
        }
        handler.insert(
            crate::builtin_kind::HANDLER_COMMAND_KEY.to_string(),
            JsonValue::String(crate::install::tap_hook_command(&program)),
        );
    }
    for index in merged.into_iter().rev() {
        handlers.remove(index);
    }
    Ok(first.is_some())
}

/// `registration`'s fields as its manifest entry folds them, every tap handler's command
/// rendered first ([`tap_rendered_handlers`]). A gate hook's row — one carrying
/// [`GATE_TOOL_KEY`], or [`DELIVER_TOOL_KEY`] for the delivery — drops that key and has its first handler rendered from
/// the declared tool (its `command`, and a guard row's `onFailure`): the gate handler `gateHook(...)` builds, ahead of any tap handler the
/// SDK joined after it. Every other row folds its own fields as-is.
///
/// Refuses a gate hook whose tool does not render, whose event temper's gate does not
/// ride, or whose row carries no handler to render into — the SDK builds the fact and the
/// handler together, so any of these is a malformed payload, never something to skip.
fn gate_rendered_fields<'r>(
    registration: &'r RegistrationRow,
    tools: &RunnerTools<'_>,
) -> Result<std::borrow::Cow<'r, [(String, JsonValue)]>, DriftError> {
    let Some((key, declared)) = registration.fields.iter().find_map(|(name, value)| {
        [GATE_TOOL_KEY, DELIVER_TOOL_KEY]
            .into_iter()
            .find(|key| name == key)
            .map(|key| (key, value))
    }) else {
        let mut fields = registration.fields.clone();
        return Ok(
            if tap_rendered_handlers(&registration.key, &mut fields, tools)? {
                std::borrow::Cow::Owned(fields)
            } else {
                std::borrow::Cow::Borrowed(&registration.fields)
            },
        );
    };
    let mut fields: Vec<(String, JsonValue)> = registration
        .fields
        .iter()
        .filter(|(name, _)| name != key)
        .cloned()
        .collect();
    // The member's name, as the SDK joined it: the event, then the matcher after a `:`.
    let member = match fields
        .iter()
        .find(|(name, _)| name == crate::kind::HOOK_MATCHER_KEY)
        .and_then(|(_, value)| value.as_str())
    {
        Some(matcher) => format!("{}:{matcher}", registration.key),
        None => registration.key.clone(),
    };
    let refuse = |detail: String| DriftError::GateHook {
        member: member.clone(),
        detail,
        help: gate_hook_help(),
    };
    let program = tools.program(declared).map_err(refuse)?;
    let not_ridden = || {
        refuse(format!(
            "`{}` is not an event temper's gate rides ({})",
            registration.key,
            crate::install::gate_hook_events()
                .map(|event| format!("`{event}`"))
                .join(", ")
        ))
    };
    let gate_handler = fields
        .iter_mut()
        .find(|(name, _)| name == crate::kind::HOOK_HANDLER_KEY)
        .and_then(|(_, handlers)| handlers.as_array_mut())
        .and_then(|handlers| handlers.first_mut())
        .and_then(JsonValue::as_object_mut);
    let Some(gate_handler) = gate_handler else {
        return Err(refuse(
            "its registration carries no handler to render the command into".to_string(),
        ));
    };
    // The command and, on a guard row, `onFailure: "block"` — the guard fails closed on a
    // timeout, a start failure or unparseable output, which exit 2 cannot reach
    // (`code.claude.com/docs/en/hooks`, "Timeouts", retrieved 2026-11-30; Claude Code
    // v2.1.295+). Install owns which rows carry it ([`crate::install::render_gate_handler`]).
    // A delivery row names its verb by its key: it shares `PostToolUse` with the guard.
    if key == DELIVER_TOOL_KEY {
        crate::install::render_delivery_handler(&program, gate_handler);
    } else {
        crate::install::render_gate_handler(&registration.key, &program, gate_handler)
            .ok_or_else(not_ridden)?;
    }
    // A tap joined behind the gate handler renders as any tap does.
    tap_rendered_handlers(&registration.key, &mut fields, tools)?;
    Ok(std::borrow::Cow::Owned(fields))
}

/// The desired projection of one member: its identity, the harness-relative path it
/// projects to, and its fields/body.
struct Projection {
    kind: String,
    name: String,
    /// The host member's **own whole address**, carried from the payload's own `host`
    /// column so the refusals raised at the write face name the member by its whole
    /// address rather than by a `<kind>:<name>` no nested child wears. Absent at every
    /// locus but a nested **file** child's.
    host: Option<String>,
    /// The member's declared location, for its lock row.
    location: Option<String>,
    /// The path the artifact projects to — [`emit_one`] joins it onto the harness root
    /// to reach disk.
    source_path: HarnessRelativePath,
    /// The kind's declared projection format, selecting the canonical write face the
    /// member's bytes are rendered through. `None` for a kind declaring none.
    format: Option<Format>,
    /// The desired header fields in canonical order (known fields first, then the
    /// preserved unknown keys). The whole set is re-emitted into a fresh
    /// frontmatter block — the projection is regenerated, never patched.
    fields: Vec<(String, JsonValue)>,
    /// The desired body — the surface body, projected byte-faithfully.
    body: String,
}

/// The remedy a [`DriftError::GateHook`] refusal carries: the events listed from install's
/// own gate table, the last joined with `or`.
fn gate_hook_help() -> String {
    let events = crate::install::gate_hook_events().map(|event| format!("`{event}`"));
    let (last, rest) = events
        .split_last()
        .expect("temper's gate rides at least one event");
    let events = if rest.is_empty() {
        last.clone()
    } else {
        format!("{} or {last}", rest.join(", "))
    };
    format!(
        "build a gate hook with `gateHook(...)` from `@dtmd/temper/claude-code` on {events}, naming a composed `tool(...)` member or none (the temper package's bin)"
    )
}

/// The harness root a `.temper` workspace sits inside (`<harness>/.temper` → `<harness>`):
/// the base every lock row is spelled relative to, and the base a reader joins a row back
/// onto to reach disk.
///
/// `.` when the workspace names no parent segment. `./.temper` and `.temper` name one
/// surface, but their raw `parent()`s differ (`.` vs the empty path) — left alone that
/// forks a row's spelling between two emits of the same workspace, and an empty root
/// cannot be made absolute, leaving an absolute target with no spelling against it at all
/// ([`harness_relative`] refuses). Lexical normalization plus the `.` floor collapses both
/// to one root.
pub fn harness_root_of(workspace_dir: &Path) -> PathBuf {
    let normalized = crate::path::normalize_path(workspace_dir);
    match normalized.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

/// `relative` joined under a locus `root`, dropping the `.` a root-locus kind carries.
pub fn join_locus(root: &str, relative: &str) -> PathBuf {
    if root == "." {
        PathBuf::from(relative)
    } else {
        Path::new(root).join(relative)
    }
}

/// `name` spliced through `pattern`'s lone `*` — the one name-through-a-glob rule, and the
/// only one: every `at` glob and every host template's path pattern places through it.
///
/// Each `**` collapses to zero segments, because an any-depth span names where the glob
/// *matches*, never where a projection *lands*. What remains is placement: literal
/// segments verbatim, the name into the final segment's lone `*` (`**/CLAUDE.md` → the
/// fixed `CLAUDE.md`, `**/sub/*.json` → `sub/<name>.json`), and a `*`-free pattern wholly
/// fixed (a manifest container's `settings.json`).
///
/// `starred_segment` is the one admission on top: a `*/<file>` glob whose `*` stars a whole
/// leading directory segment, landing `<name>/<file>` — there the name identifies the
/// directory, not the leaf. Every other caller passes `false`.
///
/// [`fold_base`] is the inverse on the key side: the literal segments this splice
/// re-inserts verbatim are the ones a read's fold strips back off, so a member places and
/// reads under one name.
///
/// # Errors
/// Returns [`DriftError::FlatGlobDepth`] when what remains after the collapse carries more
/// than one `*`, or its one `*` sits above the final segment and is not the admitted
/// starred-segment case: the splice would leave a stray literal `*` behind, or star a
/// directory the member name does not identify.
fn splice_name(
    kind: &str,
    pattern: &str,
    name: &str,
    starred_segment: bool,
) -> Result<String, DriftError> {
    let placed: String = pattern
        .split('/')
        .filter(|segment| *segment != "**")
        .collect::<Vec<_>>()
        .join("/");
    let stars = placed.matches('*').count();
    let star_in_leaf = placed
        .rfind('*')
        .is_some_and(|star| placed[star..].find('/').is_none());
    let leading_segment = starred_segment && stars == 1 && placed.starts_with("*/");
    if stars > 0 && !leading_segment && (stars > 1 || !star_in_leaf) {
        return Err(DriftError::FlatGlobDepth {
            kind: kind.to_string(),
            glob: pattern.to_string(),
        });
    }
    Ok(placed.replacen('*', name, 1))
}

/// The locus a member's **key** is folded against: `locus` descended through the leading
/// literal segments `pattern` spells. The fold's half of the one placement rule, and
/// [`splice_name`]'s inverse — the splice re-inserts those very segments verbatim on the
/// way out, so a child discovered under them reads back under the key its author declared
/// rather than one its placement invented.
///
/// Identity is a declared fact (a file stem, a starred segment), and a literal pattern
/// segment is **locus, never identity**: `notes/*.md` spells `notes/` for every member it
/// places, so folding it in would key `notes/home.md` as `notes-home` — a name no author
/// wrote, and the one the splice would then place back at `notes/notes-home.md`. Folding
/// earns its keep only for the directories a wildcard spans, where depth genuinely
/// distinguishes same-named files (the `**/CLAUDE.md` nearest-wins nesting
/// [`crate::extract::fold_file_id`] names). Uniqueness is untouched: every member under
/// one pattern shares the literal prefix being stripped.
///
/// The leading run stops at the first segment carrying a `*` — `**` included, since an
/// any-depth span spells no directory at a known position — and the pattern's final
/// segment is its filename, never a directory to descend into. So `**/CLAUDE.md` descends
/// nowhere and its placement folds exactly as before, while `sub/**/*.md` descends through
/// `sub` and leaves the `**`-spanned depth folded.
#[must_use]
pub fn fold_base(locus: &Path, pattern: &str) -> PathBuf {
    let mut base = locus.to_path_buf();
    let mut segments = pattern.split('/').peekable();
    while let Some(segment) = segments.next() {
        if segments.peek().is_none() || segment.contains('*') {
            break;
        }
        base.push(segment);
    }
    base
}

/// The round trip placement owes discovery: `relative` — a derived projection path as
/// spelled beneath the very locus `glob` is rooted at — matched back through the glob that
/// has to find it, on the one glob engine every other membership test rides
/// ([`crate::glob::compile_glob`], `literal_separator` on, so `*` stays inside a segment
/// and `**` crosses exactly as `import`'s per-segment walk descends).
///
/// Emit splices a name through the same glob `check` later walks, so the two are one round
/// trip and a path outside it is a projection nobody governs. An uncompilable glob is no
/// match here — the polarity every segment-level caller takes, and a glob temper cannot
/// understand can find nothing.
///
/// `host` is the member's own host column, threaded from both callers so the refusal names
/// the member by the whole address it wears ([`member_address_under`]) — a nested file
/// child's `<host-address>/<kind>/<key>`, a top-level member's `<kind>:<name>`.
///
/// # Errors
/// Returns [`DriftError::UngovernedProjection`] when the glob does not match `relative`.
fn refuse_ungoverned(
    kind: &str,
    host: Option<&str>,
    member: &str,
    glob: &str,
    relative: &str,
) -> Result<(), DriftError> {
    if crate::glob::compile_glob(glob).is_some_and(|matcher| matcher.is_match(relative)) {
        return Ok(());
    }
    Err(DriftError::UngovernedProjection {
        kind: kind.to_string(),
        member: member_address_under(host, kind, member),
        path: relative.to_string(),
        glob: glob.to_string(),
    })
}

/// The grain a host address names, read through the one grammar's two public readers: the
/// host's kind, the identity its own kind keys it by, and — when the host is **itself** a
/// nested member — the address of the host *it* composes under.
///
/// The third half is what makes depth unbounded: composing a child's path needs its
/// host's unit, and deriving that unit needs the host's own host, however many layers up
/// the chain runs ([`nested_file_path`]). A top-level host ends the chain with [`None`].
fn host_grain(address: &str) -> Option<(&str, &str, Option<&str>)> {
    if let Some(nested) = parse_nested_address(address) {
        return Some((nested.kind, nested.key, Some(nested.host)));
    }
    parse_host_address(address).map(|(kind, name)| (kind, name, None))
}

/// The placement a member of `facts` named `name` takes **whole** inside the locus its
/// pattern is rooted at — the half an `at` kind and a nested file child derive
/// identically. A directory unit's name is its directory, seated where the pattern stars
/// it; every other shape places its name through the one splice rule ([`splice_name`]).
/// The name is never cut: a placement its identity's `:`-joined prefix spells is the
/// member's declared location instead ([`places_whole`]).
///
/// # Errors
/// Propagates [`DriftError::FlatGlobDepth`] from the splice.
fn placement_in_unit(facts: &KindFactRow, pattern: &str, name: &str) -> Result<String, DriftError> {
    if facts.unit_shape.as_deref() == Some("directory") {
        if let Some(under) = pattern.strip_prefix("**/") {
            return Ok(under.replacen('*', name, 1));
        }
        let entry = pattern.split_once('/').map_or(pattern, |(_, rest)| rest);
        return Ok(format!("{name}/{entry}"));
    }
    let starred_segment = facts.unit_shape.as_deref() == Some("starred-segment");
    splice_name(&facts.name, pattern, name, starred_segment)
}

/// Whether `pattern` places `name` whole. A `:` in a path-derived identity is the read
/// side's join of the directories a placement spans, so only a declared location places
/// it; a field-derived identity (`named-field`) is opaque and places as spelled. Of
/// several templates, a starless one places only the name its filename's stem spells —
/// `**/AGENTS.md` places `AGENTS`, never `CLAUDE`; a lone template places any name.
fn places_whole(facts: &KindFactRow, pattern: &str, name: &str, lone: bool) -> bool {
    let opaque = facts
        .unit_shape
        .as_deref()
        .is_some_and(|shape| shape.starts_with("named-field("));
    if name.contains(':') && !opaque {
        return false;
    }
    let under = pattern.strip_prefix("**/").unwrap_or(pattern);
    if lone || under.contains('*') {
        return true;
    }
    let file = under.rsplit('/').next().unwrap_or(under);
    Path::new(file)
        .file_stem()
        .and_then(std::ffi::OsStr::to_str)
        == Some(name)
}

/// The template and in-locus placement a member takes: its declared `location` through
/// the first template that finds it, else its name whole through the first template that
/// places it ([`places_whole`]).
///
/// # Errors
/// Returns [`DriftError::MemberLocation`] for a location that is not a plain relative path
/// and [`DriftError::UnplacedMember`] for a name no template places whole with no location
/// declared; propagates [`DriftError::FlatGlobDepth`] from the splice.
fn placement_through<'g>(
    facts: &KindFactRow,
    patterns: &[&'g str],
    name: &str,
    host: Option<&str>,
    location: Option<&str>,
) -> Result<(&'g str, String), DriftError> {
    let member = || member_address_under(host, &facts.name, name);
    let first = patterns.first().copied().unwrap_or("");
    if let Some(location) = location {
        if !is_plain_relative(location) {
            return Err(DriftError::MemberLocation {
                kind: facts.name.clone(),
                member: member(),
                location: location.to_string(),
                detail: "it is no plain relative path — non-empty `/`-joined segments, none \
                         empty, `.` or `..`"
                    .to_string(),
            });
        }
        let pattern = patterns
            .iter()
            .copied()
            .find(|pattern| {
                crate::glob::compile_glob(pattern).is_some_and(|matcher| matcher.is_match(location))
            })
            .unwrap_or(first);
        return Ok((pattern, location.to_string()));
    }
    let lone = patterns.len() < 2;
    let Some(pattern) = patterns
        .iter()
        .copied()
        .find(|pattern| places_whole(facts, pattern, name, lone))
    else {
        return Err(DriftError::UnplacedMember {
            kind: facts.name.clone(),
            member: member(),
            templates: patterns.join("`, `"),
        });
    };
    Ok((pattern, placement_in_unit(facts, pattern, name)?))
}

/// The in-locus path a member of `facts` named `name` takes with no location declared —
/// its name placed whole through the first template that places it — or [`None`] where no
/// template does, so only a declared location places it.
pub(crate) fn whole_placement(facts: &KindFactRow, name: &str) -> Option<String> {
    let globs: Vec<&str> = facts.locus_glob.iter().map(String::as_str).collect();
    placement_through(facts, &globs, name, None, None)
        .ok()
        .map(|(_, placement)| placement)
}

/// Whether `location` is a plain relative path: non-empty `/`-joined segments, none empty,
/// `.`, `..`, or carrying a `\\`.
fn is_plain_relative(location: &str) -> bool {
    !location.is_empty()
        && location
            .split('/')
            .all(|segment| !matches!(segment, "" | "." | "..") && !segment.contains('\\'))
}

/// Refuse a top-level member whose declared location reads back as another identity: the
/// read side derives identity from the path, so a location disagreeing with the name's
/// path-derived prefix would emit a member `check` names differently.
///
/// # Errors
/// Returns [`DriftError::MemberLocation`] naming the identity the location reads back as.
fn refuse_disagreeing_location(
    facts: &KindFactRow,
    member: &PayloadMember,
    root: &str,
    pattern: &str,
    location: &str,
) -> Result<(), DriftError> {
    let shape = facts
        .unit_shape
        .as_deref()
        .and_then(crate::kind::unit_shape_from_label);
    let locus = Path::new(root);
    let read = crate::extract::unit_shape_id(
        shape.as_ref(),
        &locus.join(location),
        &fold_base(locus, pattern),
        Some(pattern),
        |field| {
            member
                .fields
                .iter()
                .find(|(key, _)| key == field)
                .map(|(_, value)| value)
        },
    );
    match read {
        Ok(identity) if identity == member.name => Ok(()),
        Ok(identity) => Err(DriftError::MemberLocation {
            kind: facts.name.clone(),
            member: payload_member_address(member),
            location: location.to_string(),
            detail: format!(
                "the read side names that path `{identity}`, so the name's path-derived prefix \
                 and its location disagree"
            ),
        }),
        Err(fault) => Err(DriftError::MemberLocation {
            kind: facts.name.clone(),
            member: payload_member_address(member),
            location: location.to_string(),
            detail: format!("the read side derives no identity from it ({fault:?})"),
        }),
    }
}

/// Every declared member location, by the member's whole address — what a host's own
/// placement is read off when a nested child composes under it.
fn member_locations(members: &[PayloadMember]) -> BTreeMap<String, &str> {
    members
        .iter()
        .filter_map(|member| {
            let location = member.location.as_deref()?;
            Some((payload_member_address(member), location))
        })
        .collect()
}

/// A nested file child's harness-relative locus: its host member's unit joined with the
/// host kind's template pattern for this child kind, the child's name placed through the
/// pattern ([`placement_in_unit`]). The pattern is the host's declared fact — one home —
/// so the child kind governs no glob and can never contend with its host's own.
///
/// The host's unit is **composed, never read off its kind's `governs` columns**: it is the
/// directory the host's own projection sits in, derived by running
/// [`member_projection_path`] on the host. A host at an `at` locus lands
/// `<root>/<name>/<entry>` and so supplies `<root>/<name>`; a host that is itself a nested
/// file child lands under *its* host's unit and supplies an interior all the same. One
/// rule composes every layer, so nesting reaches the arbitrary depth the model declares
/// (`specs/model/representation.md`, "nesting") rather than stopping at one.
///
/// The recursion is bounded by the host **address**, not by the kind graph: each step
/// strips the two trailing segments a nested address carries, so the chain is as long as
/// the address is deep and no shorter. A cycle among the declared kinds is refused where
/// it is declared ([`refuse_template_cycle`]), ahead of any member reaching here.
///
/// # Errors
/// Returns [`DriftError::NestedFileLocus`] when the host cannot supply both halves of the
/// composition: no host address, an address naming no declared kind, a host kind
/// templating no file layer for this child, or a host owning no directory unit (a
/// template's pattern is relative to its unit, and a lone file has no interior).
/// Propagates [`DriftError::FlatGlobDepth`] from the pattern's own name splice, and every
/// refusal the host's own composition raises.
fn nested_file_path(
    facts: &KindFactRow,
    name: &str,
    host: Option<&str>,
    kind_facts: &BTreeMap<&str, &KindFactRow>,
    locations: &BTreeMap<String, &str>,
) -> Result<PathBuf, DriftError> {
    let refuse = |detail: String| DriftError::NestedFileLocus {
        kind: facts.name.clone(),
        member: member_address_under(host, &facts.name, name),
        detail,
    };
    let address = host.ok_or_else(|| refuse("it names no host member".to_string()))?;
    let (host_kind, host_identity, host_host) = host_grain(address)
        .ok_or_else(|| refuse(format!("its host `{address}` is no member address")))?;
    let host_facts = kind_facts
        .get(host_kind)
        .ok_or_else(|| refuse(format!("its host `{address}` names no declared kind")))?;
    let pattern = host_facts
        .templates
        .iter()
        .find(|template| template.kind == facts.name && template.path.is_some())
        .and_then(|template| template.path.as_deref())
        .ok_or_else(|| {
            refuse(format!(
                "its host kind `{host_kind}` templates no file layer for it"
            ))
        })?;
    if host_facts.unit_shape.as_deref() != Some("directory") {
        return Err(refuse(format!(
            "its host `{address}` owns no directory unit to compose under"
        )));
    }
    let host_projection =
        member_projection_path(host_facts, host_identity, host_host, kind_facts, locations)?;
    let host_unit = host_projection.parent().ok_or_else(|| {
        refuse(format!(
            "its host `{address}` projects no directory for a child to sit in"
        ))
    })?;
    let location = locations
        .get(&member_address_under(host, &facts.name, name))
        .copied();
    let (pattern, placed) = placement_through(facts, &[pattern], name, host, location)?;
    // The host's unit is the locus the template pattern is rooted at — `import`'s own
    // per-host scan walks the pattern from exactly there — so the placement is what the
    // pattern has to find.
    refuse_ungoverned(&facts.name, host, name, pattern, &placed)?;
    Ok(host_unit.join(placed))
}

/// Refuse a **cycle** in the declared kind graph's nested-file composition edges — the
/// well-formedness bar the whole composition rests on, checked once per emit over the
/// declared facts rather than per member.
///
/// The edges are the ones that actually compose a locus: a host kind templating a **file**
/// layer for a child that governs no glob of its own. A child with its own `at` locus is
/// placed by its own glob however its host templates it, so that template carries no
/// composition and is no edge here.
///
/// Depth is the model's to choose and is not what this refuses: `area` → `page` → `leaf`
/// is three declared layers and composes fine, however deep the instances run. What it
/// refuses is a kind reaching back to itself, which composes no path at all — the unit it
/// would sit in is its own descendant's — and which `import`'s per-host descent would
/// otherwise walk without a base case.
///
/// # Errors
/// Returns [`DriftError::TemplateCycle`] naming the cycle, host-to-child and closing on
/// the kind it started at.
fn refuse_template_cycle(kind_facts: &BTreeMap<&str, &KindFactRow>) -> Result<(), DriftError> {
    // Depth-first over the composition edges, carrying the descent path so a revisit of a
    // kind *on the current path* is the cycle itself and the path spells it. `settled`
    // keeps a kind reached by two hosts from being walked twice — a diamond is no cycle.
    let mut settled: BTreeSet<&str> = BTreeSet::new();
    for root in kind_facts.keys() {
        let mut trail: Vec<&str> = Vec::new();
        descend(root, kind_facts, &mut trail, &mut settled)?;
    }
    return Ok(());

    fn descend<'a>(
        kind: &'a str,
        kind_facts: &BTreeMap<&'a str, &'a KindFactRow>,
        trail: &mut Vec<&'a str>,
        settled: &mut BTreeSet<&'a str>,
    ) -> Result<(), DriftError> {
        if let Some(at) = trail.iter().position(|seen| *seen == kind) {
            let mut cycle: Vec<&str> = trail[at..].to_vec();
            cycle.push(kind);
            return Err(DriftError::TemplateCycle {
                cycle: cycle.join(" -> "),
            });
        }
        if settled.contains(kind) {
            return Ok(());
        }
        let Some(facts) = kind_facts.get(kind) else {
            return Ok(());
        };
        trail.push(kind);
        for template in &facts.templates {
            if template.path.is_none() {
                continue;
            }
            let Some((child, child_facts)) = kind_facts.get_key_value(template.kind.as_str())
            else {
                continue;
            };
            // Only a child governing no glob composes under this host's unit; one with its
            // own `at` locus is placed by its own glob and roots a chain of its own.
            if child_facts.locus_root.is_some() || !child_facts.locus_glob.is_empty() {
                continue;
            }
            descend(child, kind_facts, trail, settled)?;
        }
        trail.pop();
        settled.insert(kind);
        Ok(())
    }
}

/// The harness-relative locus a member of `facts` named `name` projects onto: a file
/// member places its name inside the locus its own `governs` glob is rooted at
/// ([`placement_in_unit`]); a nested file child — one governing no glob — places it inside
/// its host's unit instead, through that same rule and its host kind's declared template
/// pattern ([`nested_file_path`]). The SDK's `projectionPath`
/// (`sdk/src/emit.ts`) derives the same locus from the same facts, and
/// `tests/it/projection_path_seam.rs` gates the two into agreement.
///
/// Whichever branch derives it, the path round-trips: it is matched back through the very
/// glob that has to find it ([`refuse_ungoverned`]) before it is returned, so placement and
/// discovery stay one agreement rather than two derivations that happen to coincide.
///
/// # Errors
/// Returns [`DriftError::MemberNameSeparator`] when the name carries the `/` an address is
/// cut at, [`DriftError::FlatGlobDepth`] when a glob maps its member name to no one path
/// ([`splice_name`]), [`DriftError::NestedFileLocus`] when a nested file child's host
/// supplies no unit and pattern to compose against, or
/// [`DriftError::UngovernedProjection`] when the derived path is one the deriving glob
/// cannot find, [`DriftError::ExcludedProjection`] when the kind excludes it, or
/// [`DriftError::SubkindProjection`] or [`DriftError::HostUnitProjection`] when it lies in
/// a locus the kind's row records ceded.
fn member_projection_path(
    facts: &KindFactRow,
    name: &str,
    host: Option<&str>,
    kind_facts: &BTreeMap<&str, &KindFactRow>,
    locations: &BTreeMap<String, &str>,
) -> Result<PathBuf, DriftError> {
    // Ahead of the locus dispatch, so the bar is total: the directory-unit branch below
    // composes `<name>/<entry>` and never reaches the splice, so a splice-side guard would
    // leave a slashed name admitted for exactly that shape.
    if !is_one_segment(name) {
        return Err(DriftError::MemberNameSeparator {
            kind: facts.name.clone(),
            name: name.to_string(),
        });
    }
    // The two governs columns are one spelling: present together at an `at` locus, absent
    // together for a nested file kind, whose path composes from its host instead.
    let Some(root) = facts
        .locus_root
        .as_deref()
        .filter(|_| !facts.locus_glob.is_empty())
    else {
        return nested_file_path(facts, name, host, kind_facts, locations);
    };
    let globs: Vec<&str> = facts.locus_glob.iter().map(String::as_str).collect();
    let location = locations
        .get(&member_address_under(host, &facts.name, name))
        .copied();
    let (glob, relative) = placement_through(facts, &globs, name, host, location)?;
    let placed = join_locus(root, &relative);
    // Placement asks the one membership question discovery asks — the templates less the
    // excluded paths and the recorded cedes — so emit never writes a member `check` would
    // not find.
    let harness_relative = HarnessRelativePath::from_path(&placed);
    let patterns: Vec<String> = facts
        .locus_glob
        .iter()
        .map(|glob| crate::kind::locus_pattern(root, glob))
        .collect();
    if !crate::kind::locus_admits_any(&patterns, &facts.exclude, &facts.ceded, &harness_relative) {
        // `locus_root` is the locus the glob is rooted at, so the relative path is what
        // the glob has to find; a path the template finds failed on the exclusion half or
        // the ceded half.
        refuse_ungoverned(&facts.name, host, name, glob, &relative)?;
        let member = member_address_under(host, &facts.name, name);
        let path = harness_relative.to_string();
        if let Some(cede) = facts
            .ceded
            .iter()
            .find(|cede| crate::kind::locus_admits(&cede.pattern, &[], &[], &harness_relative))
        {
            let to_subkind = kind_facts
                .get(cede.to.as_str())
                .is_some_and(|row| row.base.as_deref() == Some(facts.name.as_str()));
            return Err(if to_subkind {
                DriftError::SubkindProjection {
                    kind: facts.name.clone(),
                    subkind: cede.to.clone(),
                    member,
                    path,
                }
            } else {
                DriftError::HostUnitProjection {
                    kind: facts.name.clone(),
                    host: cede.to.clone(),
                    member,
                    path,
                }
            });
        }
        return Err(DriftError::ExcludedProjection {
            kind: facts.name.clone(),
            member,
            path,
        });
    }
    Ok(placed)
}

/// Run the SDK program at `<workspace_dir>/harness.ts` and compile its payload in one
/// call — the whole seam: `node` runs the authored module through the SDK's pipe, the
/// engine reads the harness it default-exports as the JSON the pipe prints on stdout and becomes the sole compiler of every projection and the
/// whole lock. No harness root is re-supplied — the payload IS the source.
///
/// # Errors
/// Returns a [`DriftError`] if no SDK program exists at the entry point, `node`
/// cannot be spawned, the program exits non-zero, a second run prints a different
/// payload ([`DriftError::Nondeterministic`]), its output fails to parse, it declares
/// no typecheck or its declared typecheck refuses, or [`emit`] itself fails.
///
/// The typecheck runs first, as the last lock records it: a program too broken to run
/// still reaches its author as the compiler's diagnostics. Only a lock that records no
/// typecheck — a first emit — runs the payload's own declaration, right after the run;
/// a changed declaration otherwise takes effect from the emit after the one recording it.
pub fn emit_program(workspace_dir: &Path, options: EmitOptions) -> miette::Result<EmitReport> {
    let harness_entry = workspace_dir.join("harness.ts");
    if !harness_entry.is_file() {
        return Err(DriftError::NoSdkProgram {
            path: harness_entry,
        }
        .into());
    }
    let locked = locked_typecheck(workspace_dir);
    if let Some((typecheck, nested_members)) = &locked {
        run_typecheck(typecheck, nested_members, workspace_dir)?;
    }
    let json = run_sdk_program(&harness_entry)?;
    // Double-emit covers the program, not only the engine's render: a second,
    // independent run must print the same payload byte-for-byte. Authoring code that
    // reads the clock, randomness or an unordered source surfaces here as a loud
    // refusal before a byte is written, never as churn the next `emit` rewrites.
    if run_sdk_program(&harness_entry)? != json {
        return Err(DriftError::Nondeterministic {
            path: harness_entry,
        }
        .into());
    }
    peek_and_validate_seam_version(&json, &harness_entry)?;
    let payload: Payload =
        serde_json::from_str(&json).map_err(|source| DriftError::PayloadParse {
            path: harness_entry.clone(),
            source,
        })?;
    let typecheck =
        payload
            .declarations
            .typecheck
            .as_ref()
            .ok_or_else(|| DriftError::TypecheckUndeclared {
                path: harness_entry.clone(),
            })?;
    if locked.is_none() {
        run_typecheck(
            typecheck,
            &payload.declarations.nested_members,
            workspace_dir,
        )?;
    }
    let report = emit(&payload, workspace_dir, options)?;
    // A program written by hand has the same per-machine files an installed one does.
    if !options.dry_run {
        crate::install::ensure_workspace_gitignore(workspace_dir)?;
    }
    Ok(report)
}

/// The typecheck the workspace's last lock records, with the lock's `nested_member` rows
/// its tool resolves against, its harness-relative project re-rooted at the harness so the
/// row runs exactly as the payload's absolute one would. `None` when there is no lock, or
/// the lock records no typecheck: the first-emit case. A lock that cannot be read or
/// parsed is one emit rewrites whole ([`emit`] reads it with the same tolerance), so it
/// too records nothing to run.
fn locked_typecheck(workspace_dir: &Path) -> Option<(TypecheckRow, Vec<NestedMemberRow>)> {
    let doc = read_lock_document(workspace_dir).ok()?;
    let table = doc.get(DECLARATION_TABLE)?.as_table_like()?;
    let typecheck = typecheck_from_table(table).ok()??;
    let nested_members = family(table, "nested_member", NestedMemberRow::from_table).ok()?;
    let workspace_dir =
        std::path::absolute(workspace_dir).unwrap_or_else(|_| workspace_dir.to_path_buf());
    let project = harness_root_of(&workspace_dir).join(&typecheck.project);
    Some((
        TypecheckRow {
            tool: typecheck.tool,
            project: project.to_string_lossy().into_owned(),
        },
        nested_members,
    ))
}

/// The flags every typecheck run passes its compiler: check the declared project and
/// write nothing. `tsc`'s own spellings — `--project` compiles "the project given the path
/// to its configuration file", `--noEmit` disables "emitting files from a compilation"
/// (typescriptlang.org/docs/handbook/compiler-options.html, retrieved 2026-11-25).
const TYPECHECK_FLAGS: [&str; 2] = ["--noEmit", "--project"];

/// Run the program's declared typecheck: the compiler the declaration's `tool` names,
/// over its project, before any byte of the payload is compiled. The command is read off
/// the tool and never guessed — a `{ package, bin }` tool runs `node_modules/.bin/<bin>`
/// under its named project, else the program's own (never a PATH lookup), a `{ file }`
/// tool its harness-relative script, a `{ system }` tool the name on the PATH it claims.
/// The run's working directory is the workspace.
///
/// # Errors
/// [`DriftError::TypecheckTool`] when the tool is not a composed root-hosted tool with a
/// command, [`DriftError::TypecheckSpawn`] when its command cannot be spawned, and
/// [`DriftError::TypecheckFailed`] — carrying the compiler's own diagnostics — when it
/// exits non-zero.
fn run_typecheck(
    typecheck: &TypecheckRow,
    nested_members: &[NestedMemberRow],
    workspace_dir: &Path,
) -> Result<(), DriftError> {
    // The run moves into the workspace, so a relative workspace would re-resolve the
    // command against that new working directory and name a path that is not there.
    let workspace_dir =
        &std::path::absolute(workspace_dir).unwrap_or_else(|_| workspace_dir.to_path_buf());
    let harness_root = harness_root_of(workspace_dir);
    let command = typecheck_command(typecheck, nested_members, workspace_dir, &harness_root)?;
    let output = Command::new(&command)
        .args(TYPECHECK_FLAGS)
        .arg(&typecheck.project)
        .current_dir(workspace_dir)
        .output()
        .map_err(|source| DriftError::TypecheckSpawn {
            tool: typecheck.tool.clone(),
            command: command.clone(),
            source,
        })?;
    if output.status.success() {
        return Ok(());
    }
    // `tsc` prints its diagnostics on stdout; stderr carries anything the command itself
    // failed on. Both are the compiler's words, so both reach the author verbatim.
    let mut diagnostics = String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        if !diagnostics.is_empty() {
            diagnostics.push('\n');
        }
        diagnostics.push_str(stderr.trim_end());
    }
    if diagnostics.is_empty() {
        diagnostics = format!(
            "(the compiler printed nothing; it exited with {})",
            output.status
        );
    }
    let project = harness_relative(contract::ROOT_OWNER, &typecheck.project, &harness_root)
        .map_or_else(|_| typecheck.project.clone(), String::from);
    Err(DriftError::TypecheckFailed {
        tool: typecheck.tool.clone(),
        project,
        diagnostics,
    })
}

/// The command path the typecheck's tool runs — the one place a tool member's leaves
/// become a spawnable program.
///
/// # Errors
/// [`DriftError::TypecheckTool`] when no composed root-hosted tool carries the address,
/// or the tool carries no command leaf.
fn typecheck_command(
    typecheck: &TypecheckRow,
    nested_members: &[NestedMemberRow],
    workspace_dir: &Path,
    harness_root: &Path,
) -> Result<PathBuf, DriftError> {
    let refused = || DriftError::TypecheckTool {
        tool: typecheck.tool.clone(),
    };
    let tool = nested_members
        .iter()
        .find(|row| {
            row.kind == TOOL_KIND
                && row.host == contract::ROOT_OWNER
                && crate::member_address::nested_address(&row.host, &row.kind, &row.key)
                    == typecheck.tool
        })
        .ok_or_else(refused)?;
    let leaf = |name: &str| {
        tool.leaves
            .get(name)
            .and_then(crate::extract::Leaf::text)
            .filter(|value| !value.is_empty())
    };
    if let Some(bin) = leaf(TOOL_BIN_LEAF).filter(|_| leaf(TOOL_PACKAGE_LEAF).is_some()) {
        // npm lays a package bin out as `node_modules/.bin/<bin>`, and on Windows as the
        // `<bin>.cmd` shim beside it, which `Command` names exactly (it never consults
        // `PATHEXT`) — the same shim rule `install::npm_program` follows.
        let bin = if cfg!(windows) {
            format!("{bin}.cmd")
        } else {
            bin.to_string()
        };
        let package_dir = leaf(TOOL_PROJECT_LEAF).map_or_else(
            || workspace_dir.to_path_buf(),
            |project| harness_root.join(project),
        );
        return Ok(package_dir.join("node_modules").join(".bin").join(bin));
    }
    if let Some(file) = leaf(TOOL_FILE_LEAF) {
        return Ok(harness_root.join(file));
    }
    leaf(TOOL_SYSTEM_LEAF)
        .map(PathBuf::from)
        .ok_or_else(refused)
}

/// The module `node` evaluates to run a program: the SDK's one pipe imports the entry
/// handed it as `argv[1]`, reads the harness it default-exports, and prints its seam. The
/// program writes no stdout and calls no emit of its own.
const SDK_PIPE_DRIVER: &str =
    "import { pipe } from \"@dtmd/temper/pipe\";\nawait pipe(process.argv[1]);\n";

/// Run the SDK program at `harness_entry` through the SDK's pipe ([`SDK_PIPE_DRIVER`])
/// and capture its stdout — the internal versioned JSON pipe. The subprocess's working
/// directory is the program's own directory, so the driver's bare `@dtmd/temper/pipe`
/// import resolves through the consuming project's `node_modules`, walking up from there
/// exactly as the program's own `@dtmd/temper` import does — one SDK instance. The entry arg
/// itself is canonicalized first: a relative `harness_entry` (the `./.temper`
/// default) would otherwise be re-resolved by Node against the *new* cwd once
/// `current_dir` moves under it, doubling the path (`./.temper/.temper/harness.ts`,
/// cascade field report 07-06) — an absolute arg is unambiguous regardless of cwd.
fn run_sdk_program(harness_entry: &Path) -> Result<String, DriftError> {
    let cwd = harness_entry.parent().unwrap_or_else(|| Path::new("."));
    let entry_arg =
        fs::canonicalize(harness_entry).map_err(|source| DriftError::SdkProgramSpawn {
            path: harness_entry.to_path_buf(),
            source,
        })?;
    let entry_arg = strip_verbatim_prefix(&entry_arg);
    let output = Command::new("node")
        .arg("--import")
        .arg(module_recorder_preload())
        .arg("--input-type=module")
        .arg("--eval")
        .arg(SDK_PIPE_DRIVER)
        .arg(&entry_arg)
        .current_dir(cwd)
        .output()
        .map_err(|source| DriftError::SdkProgramSpawn {
            path: harness_entry.to_path_buf(),
            source,
        })?;
    if !output.status.success() {
        return Err(DriftError::SdkProgramFailed {
            path: harness_entry.to_path_buf(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        });
    }
    String::from_utf8(output.stdout).map_err(|source| DriftError::SdkProgramOutput {
        path: harness_entry.to_path_buf(),
        source,
    })
}

/// The `globalThis` symbol key the module recorder publishes its set under — the one name
/// the engine's preload and the SDK's `emit` (`sdk/src/emit.ts`) agree on. Change both.
const LOADED_MODULES_KEY: &str = "@dtmd/temper.loaded-modules";

/// The engine-owned preload, as a `data:` URL for `node --import`: a synchronous
/// `module.registerHooks` load hook recording every `file:` URL the run loads into a
/// `Set` the SDK reads at emit. It has to run before the entry: ESM links every static
/// import before any module body evaluates, so a hook registered from inside the SDK
/// would see nothing. A Node without `registerHooks` refuses loud rather than emitting a
/// lock that silently fingerprints no module.
fn module_recorder_preload() -> String {
    let source = format!(
        "import module from \"node:module\";\n\
         if (typeof module.registerHooks !== \"function\") {{\n\
         throw new Error(\"temper emit needs Node's module.registerHooks (Node >= 22.15) to fingerprint the program's modules\");\n\
         }}\n\
         const seen = new Set();\n\
         globalThis[Symbol.for({key:?})] = seen;\n\
         module.registerHooks({{ load(url, context, nextLoad) {{\n\
         if (url.startsWith(\"file:\")) seen.add(url);\n\
         return nextLoad(url, context);\n\
         }} }});\n",
        key = LOADED_MODULES_KEY,
    );
    let mut url = String::from("data:text/javascript,");
    for byte in source.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            url.push(char::from(byte));
        } else {
            url.push_str(&format!("%{byte:02X}"));
        }
    }
    url
}

/// Strip Windows' `\\?\` verbatim-path prefix from a canonicalized path.
///
/// `fs::canonicalize` on Windows always returns the verbatim form (plain
/// `\\?\C:\...` or UNC `\\?\UNC\server\share\...`), which Node's
/// `resolveMainPath` rejects outright. Elsewhere `canonicalize` never
/// produces this prefix, so this is a no-op.
pub(crate) fn strip_verbatim_prefix(path: &Path) -> PathBuf {
    let Some(raw) = path.to_str() else {
        return path.to_path_buf();
    };
    if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{rest}"))
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        path.to_path_buf()
    }
}

/// Peek at the `version` field in a raw JSON payload string and validate it matches
/// [`SEAM_VERSION`]. Extracts the version before attempting a full strict deserialize, so a
/// mismatched version surfaces as [`DriftError::UnsupportedSeamVersion`] even when the
/// remaining payload shape is incompatible with [`Payload`].
///
/// # Errors
/// Returns [`DriftError::PayloadParse`] if the payload is not JSON or carries no numeric
/// `version` — a broken program output, not version skew — and
/// [`DriftError::UnsupportedSeamVersion`] if the read version does not match
/// [`SEAM_VERSION`].
fn peek_and_validate_seam_version(json: &str, harness_entry: &Path) -> Result<(), DriftError> {
    #[derive(Deserialize)]
    struct VersionPeek {
        version: u32,
    }

    let peek: VersionPeek =
        serde_json::from_str(json).map_err(|source| DriftError::PayloadParse {
            path: harness_entry.to_path_buf(),
            source,
        })?;

    if peek.version != SEAM_VERSION {
        return Err(DriftError::UnsupportedSeamVersion { got: peek.version });
    }

    Ok(())
}

/// Compile a seam `payload` into every projection and the whole lock — the sole
/// compiler. `workspace_dir` is the
/// surface root (`.temper`, carrying `lock.toml`); projections land beside it, at
/// `workspace_dir`'s parent joined with each member's kind-derived locus. Every
/// projection is double-emit verified (`emit_one`); the lock is rewritten whole,
/// never patched — it is tool-written, never composed. Nothing is written under
/// `options.dry_run`.
///
/// # Errors
/// Returns a [`DriftError`] if the payload's seam version is unsupported, a member
/// names an undeclared kind, a projection cannot be read/written, or a projection
/// fails to reproduce byte-for-byte across a double-emit.
pub fn emit(
    payload: &Payload,
    workspace_dir: &Path,
    options: EmitOptions,
) -> miette::Result<EmitReport> {
    if payload.version != SEAM_VERSION {
        return Err(DriftError::UnsupportedSeamVersion {
            got: payload.version,
        }
        .into());
    }

    // Every path this pass books — member index keys, projection paths, manifest keys,
    // owned paths, every lock row — is spelled relative to the harness root, and the root
    // is joined back on only where disk is actually touched. The lock is committed and a
    // verb may be aimed at a harness from any cwd, so a row that baked in the cwd prefix
    // this emit happened to run under would resolve from nowhere else.
    let harness_root = harness_root_of(workspace_dir);
    let runner_tools = RunnerTools::new(&payload.declarations.nested_members, workspace_dir);
    // Each row carries its claim resolutions from here on: placement reads the cedes off
    // the row, and the lock records the same rows.
    let resolved_kinds = compose::resolved_kind_rows(&payload.declarations);
    let kind_facts: BTreeMap<&str, &KindFactRow> = resolved_kinds
        .iter()
        .map(|row| (row.name.as_str(), row))
        .collect();

    // Ahead of every path derivation: a nested file child's unit composes under its
    // host's, so a kind graph that templates a cycle of file layers composes no path at
    // all. Refused here, once over the declared facts, rather than discovered as a
    // non-terminating descent on the read side.
    refuse_template_cycle(&kind_facts)?;

    // The projection-path → `kind:name` index a layout import resolves its target
    // against, built over every member before any projection is derived: an import may
    // point at a member that appears later in the list, so the whole map must be on hand
    // first. Keyed by lexically-normalized path so a resolved target joins it cleanly.
    let member_index = member_path_index(&payload.members, &kind_facts)?;
    let locations = member_locations(&payload.members);

    // The composed-prose includes each host member declares, grouped by host address in
    // authored order — the same order the body's include slots carry, so the k-th slot
    // pulls the k-th include's target.
    let mut includes_by_member: BTreeMap<&str, Vec<&IncludeRow>> = BTreeMap::new();
    for include in &payload.declarations.includes {
        includes_by_member
            .entry(include.member.as_str())
            .or_default()
            .push(include);
    }

    // The declared inputs, resolved in their own pass over the declaration family
    // rather than inside the projection loop below: an input rides any member, composed
    // or not, and moves no byte into that member's artifact. A dangling input refuses
    // here, before any projection is derived, the same posture an include takes.
    let mut input_rows = resolve_inputs(&payload.declarations.inputs, &harness_root)?;
    // The typecheck's project is the root's declared input: the compiler's verdict rests
    // on it, so a moved project marks the lock stale like any input's moved bytes.
    if let Some(typecheck) = &payload.declarations.typecheck {
        let project = InputRow {
            member: contract::ROOT_OWNER.to_string(),
            source_path: typecheck.project.clone(),
        };
        input_rows.extend(resolve_inputs(
            std::slice::from_ref(&project),
            &harness_root,
        )?);
    }
    let mut claim_rows = resolve_tool_files(&payload.declarations.nested_members, &harness_root)?;
    let holder_claims = resolve_claims(
        &payload.declarations.path_claims,
        &input_rows,
        &harness_root,
    )?;
    claim_rows.extend(holder_claims.iter().cloned());
    let module_rows = resolve_modules(&payload.declarations.modules, &harness_root)?;

    let mut projections = Vec::with_capacity(payload.members.len());
    // The composed-prose includes emit resolved this pass — each fingerprinted as a
    // never-reaped source dependency (its own `include` lock family), refusing loud when
    // the target dangles (below), the same posture a layout import takes.
    let mut include_rows: Vec<LayoutImportRow> = Vec::new();
    // A layout kind's document is a source, not a projection: emit reads it under the
    // declared layout and derives its declaration rows, but writes nothing at its path
    // and never reaps it. Its rows join the lock's `nested_member` family alongside the
    // program's own.
    let mut layout_rows = Vec::new();
    // The layout prose imports emit resolved this pass — each a content dependency the
    // lock fingerprints, refusing loud when the target is dangling (below).
    let mut layout_import_rows: Vec<LayoutImportRow> = Vec::new();
    // What the layout documents' *verbatim* prose regions captured this pass — the span
    // an import region never has, carried whole into its own lock family so the words a
    // region took are addressable rather than read and dropped.
    let mut layout_prose_rows: Vec<LayoutProseRow> = Vec::new();
    // The `satisfies` fill edges emit derived from layout edge slots this pass — merged
    // into the program's own `satisfies` family, so a layout host's fills reach the
    // roster/coverage/graph tiers exactly as a file-content member's do.
    let mut layout_satisfies: Vec<SatisfiesRow> = Vec::new();
    // The lock's record that emit *read* each committed layout document — the layout
    // host's only trace that does not depend on what its body lowered into, and so the
    // fact the root `locus-declared` clause asks about.
    let mut layout_source_rows: Vec<LayoutSourceRow> = Vec::new();
    let mut layout_paths: BTreeSet<HarnessRelativePath> = BTreeSet::new();
    // The local-locus members this pass passed over: emit writes nothing at their paths
    // and rows none of them, but the paths are still owned — an author's uncommitted
    // document is never an orphan for the reap to claim (the member loop below).
    let mut local_paths: BTreeSet<HarnessRelativePath> = BTreeSet::new();

    // The represented manifests this pass writes whole through the canonical write face,
    // keyed by their host manifest's on-disk path (resolved off the registration kind's
    // `governs`): each carries its declared collection segments and, when a container
    // member projects to the same path, that member's opaque residue. Built before the
    // member loop so a container member is recognized by path as the loop reaches it.
    let mut manifests: BTreeMap<HarnessRelativePath, ManifestBuild> = BTreeMap::new();
    for (index, registration) in payload.declarations.registrations.iter().enumerate() {
        let facts =
            kind_facts
                .get(registration.kind.as_str())
                .ok_or_else(|| DriftError::UnknownKind {
                    kind: registration.kind.clone(),
                    member: registration.key.clone(),
                })?;
        let path = manifest_target_path(facts).ok_or_else(|| DriftError::NestedFileLocus {
            kind: registration.kind.clone(),
            member: registration.key.clone(),
            detail: "it declares a collection address, and a manifest's host file lives at \
                         the governs path this kind has none of"
                .to_string(),
        })?;
        let collection = collection_key_of(&registration.key_path);
        let build = manifests.entry(path).or_default();
        let segment = build.segments.entry(collection.clone()).or_default();

        let entry_shape = collection_address_from_row(facts)?
            .map(|addr| addr.entry_shape)
            .ok_or_else(|| DriftError::UnknownKind {
                kind: registration.kind.clone(),
                member: registration.key.clone(),
            })?;

        let hash = match entry_shape {
            crate::kind::EntryShape::GroupArray {
                member_key,
                lifted_fields,
            } => {
                // A group-array entry value is Claude Code's array of matcher groups, not a
                // lone entry object, and one registration row is one whole GROUP: nest this
                // member's fields — its lifted fields beside its handler array — into that
                // group and append it, so two rows sharing a lifecycle event accumulate as
                // the two groups they are (the flat object a naive insert would write is
                // silently ignored).
                let fields = gate_rendered_fields(registration, &runner_tools)?;
                let group =
                    crate::json_manifest::hook_matcher_group(&fields, &member_key, &lifted_fields);
                let hash = entry_hash(&group);
                if let JsonValue::Array(groups) = segment
                    .entry(registration.key.clone())
                    .or_insert_with(|| JsonValue::Array(Vec::new()))
                {
                    groups.push(group);
                }
                hash
            }
            crate::kind::EntryShape::Scalar { field } => {
                // A scalar entry's value is the bare value its declared field carries,
                // not an entry object: render it back through the read face's inverse, so the
                // map Claude Code loads round-trips rather than an object it does not document.
                let entry_value =
                    crate::json_manifest::enablement_entry_value(&registration.fields, &field);
                let hash = entry_hash(&entry_value);
                segment.insert(registration.key.clone(), entry_value);
                hash
            }
            crate::kind::EntryShape::Object => {
                let entry_value: JsonValue = registration
                    .fields
                    .iter()
                    .cloned()
                    .collect::<serde_json::Map<String, JsonValue>>()
                    .into();
                let hash = entry_hash(&entry_value);
                segment.insert(registration.key.clone(), entry_value);
                hash
            }
        };
        build.rendered.push(RenderedEntry {
            registration: index,
            collection,
            key: registration.key.clone(),
            hash,
        });
    }

    for member in &payload.members {
        let facts =
            kind_facts
                .get(member.kind.as_str())
                .ok_or_else(|| DriftError::UnknownKind {
                    kind: member.kind.clone(),
                    member: payload_member_address(member),
                })?;
        // The derived locus enters the lock's vocabulary at this one door: every reader
        // below — the owned sets, the manifest lookup, the layout rows, the projection —
        // takes the typed path rather than re-spelling the raw one.
        let source_path = HarnessRelativePath::from_path(&member_projection_path(
            facts,
            &member.name,
            member.host.as_deref(),
            &kind_facts,
            &locations,
        )?);
        // The declared commitment class is lifted once, above the locus fence: the fence's
        // own `local` exemption and the skip below are the same class's two consequences,
        // so a second lift here would be a second chance to disagree.
        let commitment = commitment_from_row(facts)?;
        // An `at` locus (both locus_root and locus_glob present) rooted under the
        // workspace would emit and lock but never be discoverable, since discovery fences
        // `.temper/` by design. Buried-or-not is `kind`'s call, shared with the check-time
        // judge (`crate::admissibility::at_locus_under_workspace_admissibility`).
        if let Some(root) = facts.locus_root.as_deref()
            && !facts.locus_glob.is_empty()
            && crate::kind::at_locus_is_under_workspace(root, commitment)
        {
            return Err(DriftError::AtLocusUnderWorkspace {
                member: payload_member_address(member),
                kind: member.kind.clone(),
                root: root.to_string(),
            }
            .into());
        }
        // A **local**-locus member: the kind is declared and reviewed, its document is
        // not. Emit writes nothing at its path and
        // derives no row for it — no projection, no provenance/emit-hash rollup, no
        // nested-member or satisfies row — so the committed lock captures the committed
        // harness alone and its bytes stay layer-invariant by construction. The
        // declaration rows this pass skips are check's to derive at read time, off the
        // document itself, under the kind this row declares.
        //
        // The path is still booked owned. A local document is an author's own file, so
        // it must never read as an ownerless projection to the reap below — which it
        // otherwise would the first time a kind that used to be committed is declared
        // local, its prior rollup row still on the lock and its live document about to
        // be deleted as the orphan of a member emit no longer projects.
        if commitment == Some(Commitment::Local) {
            local_paths.insert(source_path);
            continue;
        }
        // A container member of a represented manifest: its typed fields are the manifest's
        // opaque residue, and the whole file is regenerated by the write face below — never
        // projected as a frontmatter-and-body text artifact.
        if let Some(build) = manifests.get_mut(&source_path) {
            let (fields, _) = command_rendered(member, String::new(), &runner_tools)?;
            build.residue = fields.into_iter().collect();
            build.container = Some(ContainerMember {
                kind: member.kind.clone(),
                name: member.name.clone(),
                host: member.host.clone(),
            });
            continue;
        }
        if let Content::Layout(layout) = content_from_row(facts)? {
            let kind = CustomKind::from_kind_fact_row(facts)?;
            let edge_fields = kind.edge_field_slots(&payload.declarations.assembly)?;
            let derivation = derive_layout_rows(
                &kind,
                &layout,
                member,
                source_path.as_ref(),
                &harness_root,
                &member_index,
                &edge_fields,
            )?;
            layout_rows.extend(derivation.nested);
            layout_import_rows.extend(derivation.imports);
            layout_prose_rows.extend(derivation.prose);
            layout_satisfies.extend(derivation.satisfies);
            layout_source_rows.push(LayoutSourceRow {
                member: derivation.host,
                source_path: source_path.clone(),
            });
            layout_paths.insert(source_path);
            continue;
        }
        // The member's own whole address — the one spelling every refusal below names it
        // by, and the key the SDK's own include rows are grouped under
        // (`sdk/src/declarations.ts`'s `includeRows` writes `memberAddress`). A
        // `<kind>:<name>` spelled here instead named no nested child and matched none of
        // its include rows.
        let address = payload_member_address(member);
        let format = format_from_row(facts)?;
        // A read-face-only format has no writer for this member to reach, so it is refused
        // whole — body or not — ahead of the include resolution below, for the reason that
        // resolution's own refusal is sited there: nothing is fingerprinted against a
        // projection that was never going to happen.
        if let Some(Format::TomlDocument) = format {
            return Err(DriftError::FormatHasNoWriteFace {
                member: address,
                format: Format::TomlDocument.label().to_string(),
            }
            .into());
        }
        // A format that renders its fields alone has no slot to put a body in, so an
        // authored body is refused here rather than dropped at the write face. Sited above
        // the include resolution below: the words are already homeless whether or not they
        // splice, and refusing first keeps `emit` from fingerprinting a dependency whose
        // content could reach no artifact.
        if let Some(Format::JsonDocument) = format
            && !member.body.is_empty()
        {
            return Err(DriftError::BodyHasNoHome {
                member: address,
                format: Format::JsonDocument.label().to_string(),
            }
            .into());
        }
        // A composed-prose member whose body declares includes: resolve each against
        // disk (refusing before any byte is written when it dangles), splice its bytes
        // into the body at the matching slot, and fingerprint the dependency.
        let body = match includes_by_member.get(address.as_str()) {
            None => member.body.clone(),
            Some(includes) => {
                let mut contents = Vec::with_capacity(includes.len());
                for include in includes {
                    // The SDK resolves an include's target absolutely; the row is spelled
                    // against the harness root, so it resolves under a harness at any path.
                    let relative = harness_relative(&address, &include.source_path, &harness_root)?;
                    let (row, bytes) = resolve_source_dependency(
                        &address,
                        &relative,
                        Path::new("."),
                        &harness_root,
                        &member_index,
                    )?;
                    contents.push(String::from_utf8(bytes).map_err(|_| {
                        DriftError::IncludeNotUtf8 {
                            member: address.clone(),
                            path: String::from(row.source_path.clone()),
                        }
                    })?);
                    include_rows.push(row);
                }
                splice_includes(&address, &member.body, &contents)?
            }
        };
        let (fields, body) = command_rendered(member, body, &runner_tools)?;
        projections.push(Projection {
            kind: member.kind.clone(),
            name: member.name.clone(),
            host: member.host.clone(),
            location: member.location.clone(),
            source_path,
            format,
            fields,
            body,
        });
    }

    // The harness-level settings residue this pass folds into its manifest: each key is an
    // opaque top-level entry of the manifest it names (Claude Code's settings.json), the same
    // residue slot a container member's fields fill. A key whose manifest names no in-play
    // kind cannot be placed, and one colliding with a differing value already present would
    // shed a value — each refused loud, never dropped (invariant 6).
    for row in &payload.declarations.settings {
        let path = manifest_path_for(&row.manifest, &kind_facts).ok_or_else(|| {
            DriftError::UnplaceableSettings {
                manifest: row.manifest.clone(),
                key: row.key.clone(),
            }
        })?;
        let residue = &mut manifests.entry(path).or_default().residue;
        match residue.get(&row.key) {
            Some(existing) if existing != &row.value => {
                return Err(DriftError::SettingsResidueCollision {
                    manifest: row.manifest.clone(),
                    key: row.key.clone(),
                }
                .into());
            }
            _ => {
                residue.insert(row.key.clone(), row.value.clone());
            }
        }
    }

    // Total runs in reverse too: a member the prior lock knew and the current
    // payload no longer owns leaves its projection stranded on disk unless emit
    // reaps it. The owned set the prior rows are diffed against is complete now —
    // projections, layout sources, and represented manifests — so the reap wave
    // is decided here, before a byte is written, and the cliff refusal never has
    // to undo a deletion.
    let mut owned_paths: BTreeSet<HarnessRelativePath> = projections
        .iter()
        .map(|projection| projection.source_path.clone())
        .collect();
    // A layout document is a source — never reaped even when no rollup row projects it.
    owned_paths.extend(layout_paths);
    // A local document is the author's own, per-machine and uncommitted — owned by the
    // kind that governs it, never a projection this pass could have written and so never
    // one it may reap.
    owned_paths.extend(local_paths);
    // A represented manifest is emit-owned by its path even when no container member gives
    // it a rollup row, so a re-emit never reaps the file it just wrote.
    owned_paths.extend(manifests.keys().cloned());

    // Read and parse the lock document once for reuse across the reap-diff and
    // layer-drop checks below — whole-input work hoists parsing per run, never
    // recomputed per phase.
    // A lock that exists but will not parse is tolerated as empty: emit heals a corrupt
    // lock by rewriting it, so the pass that would fix it must not abort on it.
    let lock_doc = read_lock_document(workspace_dir).unwrap_or_default();
    // A lock whose input rows will not lift fingerprinted nothing this emit can name.
    let dropped_inputs = dropped_inputs(
        &inputs_from_doc(&lock_doc).unwrap_or_default(),
        &input_rows,
        &holder_claims,
    );

    // Classify every prior projection the payload no longer owns without touching
    // disk. Both sides are `HarnessRelativePath`, so a `./`-prefixed row off an older
    // lock still joins its live projection.
    let mut orphans: Vec<(ProvenanceRow, PathBuf, EmitOutcome)> = Vec::new();
    let mut any_survivor = false;
    let prior_rows = read_prior_provenance_from_doc(&lock_doc);
    // The owned side of the very column the orphan classification reads: one
    // path-to-`emit_hash` index off this same single walk, so `emit_one`/`emit_manifest`
    // can tell a projection they overwrote a hand edit from a plain source-side re-emit
    // without a second parse — keyed by the same type the reap diff above joins on.
    let prior_emit_hashes: PriorEmitHashes = prior_rows
        .iter()
        .map(|row| (row.source_path.clone(), row.emit_hash.clone()))
        .collect();
    for row in prior_rows {
        if owned_paths.contains(&row.source_path) {
            any_survivor = true;
            continue;
        }
        // The row is harness-relative, so the file it names is under the root this emit
        // targets — never under whatever cwd the emit happens to run from.
        let disk_path = harness_root.join(&row.source_path);
        if let Some(outcome) = classify_orphan(&disk_path, &row.emit_hash)? {
            orphans.push((row, disk_path, outcome));
        }
    }

    // The cliff: a reap wave that would delete every live
    // projection while emitting nothing in its place refuses, unless the author
    // spells the teardown. A genuine single-orphan reap keeps a survivor, so it
    // never trips this — the guard fires only when the whole prior tree reads
    // ownerless at once, never on a spelling mismatch the normalized join already
    // heals.
    let reaping = orphans
        .iter()
        .filter(|(_, _, outcome)| *outcome == EmitOutcome::Reaped)
        .count();
    if !any_survivor && reaping >= 2 && !options.teardown {
        return Err(DriftError::TotalReapWave { count: reaping }.into());
    }

    // The second cliff: a re-read that mines zero members for a
    // whole layer the committed lock still declares — every embedded member of one
    // host gone at once — refuses, unless the author spells the teardown. The
    // derived side is the payload's own nested-member declarations plus this pass's
    // layout derivations; the prior side is the committed lock's declared
    // collections, grouped by host. A host the lock still carries but this emit
    // derives nothing for is a dropped layer. The disappearance is loud because the
    // lock declares it, never because a projection's prose was scanned (invariant 1),
    // and a partial loss — a host that keeps at least one derived member — never
    // trips it. A host member the lock records and the program no longer declares
    // takes its layer with it: that is a member removed, which the reap governs, never
    // a re-read mining nothing under a host that still stands.
    if !options.teardown {
        let mut derived_hosts: BTreeSet<&str> = payload
            .declarations
            .nested_members
            .iter()
            .map(|row| row.host.as_str())
            .collect();
        derived_hosts.extend(layout_rows.iter().map(|row| row.host.as_str()));
        let declared: BTreeSet<String> =
            payload.members.iter().map(payload_member_address).collect();

        let mut prior_by_host: BTreeMap<String, usize> = BTreeMap::new();
        if let Ok(declarations) = declarations_from_doc(&lock_doc) {
            let removed: BTreeSet<String> = declarations
                .member_sources
                .into_iter()
                .map(|row| row.member)
                .filter(|member| !declared.contains(member))
                .collect();
            for row in declarations.nested_members {
                if !removed.contains(&row.host) {
                    *prior_by_host.entry(row.host).or_default() += 1;
                }
            }
        }
        if let Some((host, count)) = prior_by_host
            .into_iter()
            .find(|(host, _)| !derived_hosts.contains(host.as_str()))
        {
            return Err(DriftError::LayerDropped { host, count }.into());
        }
    }

    // The reap doctrine carried down to a manifest's segments: a represented manifest is
    // rewritten whole, so a member the on-disk file carried and the payload no longer
    // declares would vanish with no finding. The diff runs before any byte is written, so
    // the segment cliff refuses a total collection drop without undoing a write.
    // A lock whose declaration rows will not lift records no prior registration.
    let prior_registrations = declarations_from_doc(&lock_doc)
        .map(|declarations| declarations.registrations)
        .unwrap_or_default();
    let (segment_reaps, cached_manifest_raws) = manifest_segment_reaps(
        &manifests,
        &kind_facts,
        &harness_root,
        &prior_registrations,
        options.teardown,
    )?;

    let mut entries = Vec::with_capacity(projections.len() + orphans.len() + segment_reaps.len());
    let mut rollups: BTreeMap<String, Vec<RollupEntry>> = BTreeMap::new();
    for projection in &projections {
        let (entry, hash) = emit_one(
            projection,
            &harness_root,
            options.dry_run,
            &prior_emit_hashes,
        )?;
        rollups
            .entry(projection.kind.clone())
            .or_default()
            .push(RollupEntry {
                name: projection.name.clone(),
                host: projection.host.clone(),
                location: projection.location.clone(),
                source_path: projection.source_path.clone(),
                source_hash: hash.clone(),
                emit_hash: hash,
            });
        entries.push(entry);
    }

    // Each represented manifest is regenerated whole through the canonical write face and
    // written like any other projection — its container member's rollup row carries the
    // fingerprint drift compares.
    for (path, build) in &manifests {
        let cached_raw = cached_manifest_raws.get(path).map(|s| s.as_str());
        let (entry, hash) = emit_manifest(
            path,
            &harness_root,
            build,
            options.dry_run,
            cached_raw,
            &prior_emit_hashes,
        )?;
        if let Some(container) = &build.container {
            rollups
                .entry(container.kind.clone())
                .or_default()
                .push(RollupEntry {
                    name: container.name.clone(),
                    host: container.host.clone(),
                    location: None,
                    source_path: path.clone(),
                    source_hash: hash.clone(),
                    emit_hash: hash,
                });
        }
        entries.push(entry);
    }

    // The manifest segment reaps diffed before the writes above — each dropped discovered
    // member named in the ledger beside the whole-file reaps.
    entries.extend(segment_reaps);

    // Reap the byte-faithful orphans classified above — the deletion deferred past
    // the cliff check so a refused wave never removed a file. A drifted orphan is
    // left on disk and only reported: deleting hand-touched bytes is never the safe
    // default. Under `--dry-run` nothing is removed; the outcome stands regardless.
    for (row, disk_path, outcome) in orphans {
        if outcome == EmitOutcome::Reaped && !options.dry_run {
            fs::remove_file(&disk_path).map_err(|source| DriftError::Remove {
                path: disk_path.clone(),
                source,
            })?;
        }
        entries.push(EmitEntry {
            kind: row.kind,
            name: row.name,
            source_path: disk_path,
            outcome,
        });
    }

    if !options.dry_run {
        // The lock carries the program's declaration rows plus the ones emit derived
        // from layout sources this same pass — collection members merged into the
        // `nested_member` family and edge-slot fills into the `satisfies` family, with
        // the layout imports' content-dependency fingerprints alongside.
        let mut declarations = payload.declarations.clone();
        declarations.kinds.clone_from(&resolved_kinds);
        // An ownerless manifest has no whole-file fingerprint, so each entry it renders
        // carries its own; a container's rollup row already fingerprints the whole file.
        for build in manifests.values().filter(|build| build.container.is_none()) {
            for entry in &build.rendered {
                if let Some(row) = declarations.registrations.get_mut(entry.registration) {
                    row.emit_hash = Some(entry.hash.clone());
                }
            }
        }
        declarations.nested_members.extend(layout_rows);
        declarations.satisfies.extend(layout_satisfies);
        // The typecheck rides the lock spelled harness-relative, as every lock path is,
        // for the next `emit_program` to run before the program.
        declarations.typecheck = payload
            .declarations
            .typecheck
            .as_ref()
            .map(|typecheck| {
                harness_relative(contract::ROOT_OWNER, &typecheck.project, &harness_root).map(
                    |project| TypecheckRow {
                        tool: typecheck.tool.clone(),
                        project: project.to_string(),
                    },
                )
            })
            .transpose()?;
        // Each member's declaring source rides the lock harness-relative, like the typecheck.
        declarations.member_sources = payload
            .declarations
            .member_sources
            .iter()
            .map(|row| {
                harness_relative(&row.member, &row.source_path, &harness_root).map(|path| {
                    MemberSourceRow {
                        member: row.member.clone(),
                        source_path: path.to_string(),
                    }
                })
            })
            .collect::<Result<_, _>>()?;
        stamp_clause_labels(&mut declarations);
        write_rollup(
            workspace_dir,
            &rollups,
            &declarations,
            &SourceDeps {
                layout_imports: &layout_import_rows,
                includes: &include_rows,
                inputs: &input_rows,
                modules: &module_rows,
                claims: &claim_rows,
            },
            &layout_prose_rows,
            &layout_source_rows,
        )?;
    }

    Ok(EmitReport {
        entries,
        dropped_inputs,
    })
}

/// Write every clause row's [`id`](ClauseRow::id) — its address — over the whole
/// declaration set, kinds' own clauses and requirements' nested ones alike. The single
/// write: the seam ships no label, so an authored one cannot disagree with the emitted
/// one, and a re-emit of the same program lands the same labels.
///
/// Two rows name no kind, and nesting tells them apart. A requirement's nested row takes
/// the requirement it hangs off as its owner — the one place that name is in scope. A
/// top-level row is the **root member's**, and takes [`crate::contract::ROOT_OWNER`], so
/// a root clause addresses under the same owner.predicate.field join a kind clause does.
fn stamp_clause_labels(declarations: &mut Declarations) {
    for row in &mut declarations.clauses {
        let owner = row
            .kind
            .clone()
            .unwrap_or_else(|| crate::contract::ROOT_OWNER.to_string());
        stamp_clause_label(row, Some(&owner));
    }
    for requirement in &mut declarations.requirements {
        let owner = crate::contract::requirement_owner(&requirement.name);
        for row in &mut requirement.clauses {
            stamp_clause_label(row, Some(&owner));
        }
    }
}

/// Write one clause row's address, derived from the row's own identity columns.
///
/// A `when` row's `field` column is its guard's field, so two guards over one field
/// would compile one address; [`crate::contract::when_label_field`] qualifies the
/// segment with the guard's value set — read off `values` (an `enum` guard) or
/// `value_type` (a `type` guard), discriminated by `guard_predicate`, all three already
/// on the row, so nothing new round-trips.
///
/// A body clause is an ordinary clause, so it takes an owner exactly as a
/// requirement's nested row does — the nesting rule one level down, with the **host row's
/// own freshly stamped label** as the owner. A body row addresses
/// `<host-label>.<predicate>.<field>`, which is the one name in scope that tells two
/// guards' bodies apart: without it, the `url` and `git-subdir` source guards both compile
/// a `required.source.url` no dial could reach and no finding could distinguish.
fn stamp_clause_label(row: &mut ClauseRow, owner: Option<&str>) {
    let field = match row.predicate.as_str() {
        "when" => crate::contract::when_label_field(row),
        "allowed-chars" => crate::contract::allowed_chars_label_field(row),
        _ => row.field.clone(),
    };
    let label = crate::contract::clause_label(owner, &row.predicate, field.as_deref());
    row.id = Some(label.clone());
    // Recursively stamp labels on nested body clauses in a `when` clause, each owned by
    // the host guard's address. Guards do not nest, so this recurses exactly one level.
    if let Some(body) = &mut row.body {
        for nested in body {
            stamp_clause_label(nested, Some(&label));
        }
    }
}

/// One represented manifest under construction during [`emit`]: its declared collection
/// segments (collection key → entry key → the entry's JSON value) and, when a container
/// member projects to the manifest's path, that member's opaque residue plus its
/// `kind:name` identity for the rollup row. `BTreeMap`s throughout, so a re-emit lands the
/// segments and residue in the same sorted order — the double-emit byte-stability the write
/// face rests on.
#[derive(Default)]
struct ManifestBuild {
    /// Collection key (`hooks`, `mcpServers`) → its entries (entry key → the JSON value).
    segments: BTreeMap<String, BTreeMap<String, JsonValue>>,
    /// The container member's opaque field residue — every top-level key no collection owns.
    residue: BTreeMap<String, JsonValue>,
    /// The container member, when one projects to the manifest's path.
    container: Option<ContainerMember>,
    /// One per registration row rendered here, in payload order: the row's index among the
    /// payload's registrations, its `(collection, key)` address, and its entry's hash.
    rendered: Vec<RenderedEntry>,
}

/// One registration entry a [`ManifestBuild`] renders, fingerprinted by [`entry_hash`].
struct RenderedEntry {
    /// The row's index in the payload's `declarations.registrations`.
    registration: usize,
    /// The collection key the entry lands under (`hooks`, `mcpServers`).
    collection: String,
    /// The entry key within that collection.
    key: String,
    /// The [`entry_hash`] of the value rendered for this one row — a hook's matcher group,
    /// a server's entry object, a plugin's scalar.
    hash: String,
}

/// The hash of one rendered registration entry value: SHA-256 over its compact JSON
/// serialization, so the comparison is over content, never the manifest's whitespace.
fn entry_hash(value: &JsonValue) -> String {
    sha256_hex(value.to_string().as_bytes())
}

/// The member whose own projection path is a represented manifest's — the identity its
/// roll-up row is written under. The `host` column rides along from the payload rather
/// than being assumed absent, so the row spells its member address by the one rule every
/// other row does ([`member_address_under`]).
struct ContainerMember {
    /// The member's kind — the `[[<kind>]]` array its roll-up row lands in.
    kind: String,
    /// The member's own name.
    name: String,
    /// The host member's own whole address, or `None` for a top-level member.
    host: Option<String>,
}

/// The harness-relative path a manifest kind's host file lives at — its `governs` locus. A
/// manifest kind's glob is a concrete filename (`settings.json`, `.mcp.json`), so this is
/// the file its registration members surface inside and the path the canonical write face
/// regenerates. `None` for a kind governing no locus at all — a nested file kind has no
/// host file to register inside.
fn manifest_target_path(facts: &KindFactRow) -> Option<HarnessRelativePath> {
    let root = facts.locus_root.as_deref()?;
    let glob = facts.sole_glob()?;
    Some(crate::kind::locus_path(root, glob))
}

/// The harness-relative path the manifest named `manifest` lives at, resolved through any
/// in-play registration kind whose locus names it — the same `governs` locus
/// [`manifest_target_path`] gives that kind. `None` when no in-play kind declares the
/// manifest, so its residue has nowhere to land.
fn manifest_path_for(
    manifest: &str,
    kind_facts: &BTreeMap<&str, &KindFactRow>,
) -> Option<HarnessRelativePath> {
    kind_facts
        .values()
        .find(|facts| facts.collection_address.is_some() && facts.sole_glob() == Some(manifest))
        .and_then(|facts| manifest_target_path(facts))
}

/// The `kind`/`name` label a represented manifest's path carries where no member row of
/// its own names it — the same pair [`emit_manifest`] writes its roll-up row under: the
/// kind that governs the path and declares no collection address inside it (the
/// **container**), or the ownerless `manifest` label over the file's own name when the
/// program declares no container kind for that path.
fn manifest_owner_label(
    path: &HarnessRelativePath,
    kind_facts: &BTreeMap<&str, &KindFactRow>,
) -> (String, String) {
    let (ownerless_kind, name) = ownerless_manifest_label(path.as_ref());
    let kind = kind_facts
        .values()
        .find(|facts| {
            facts.collection_address.is_none() && manifest_target_path(facts).as_ref() == Some(path)
        })
        .map_or(ownerless_kind, |facts| facts.name.clone());
    (kind, name)
}

/// The `kind`/`name` label a manifest no member of the program owns is identified by: the
/// `manifest` kind over the file's own name. The one home for that label — the write face
/// labels its roll-up row with it ([`emit_manifest`]) and the emit-owned derivation falls
/// back to it ([`manifest_owner_label`]), so the two can never disagree about what an
/// ownerless manifest is called.
fn ownerless_manifest_label(path: &Path) -> (String, String) {
    (
        "manifest".to_string(),
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
    )
}

/// The kind facts a program reads: `committed` with the embedded built-in lock's rows laid
/// underneath, name-keyed, a committed row winning **wholesale** — it is the authored
/// declaration for that kind, and half of it backfilled off the floor would answer with a
/// locus the harness never declared. [`emit`] writes a `kind` row only for a kind the
/// harness has a member of, so the committed family alone leaves a shipped kind the
/// harness holds no member of with no facts at all. Appended rather than sorted, so a
/// harness declaring every kind it reads is unchanged by the floor.
///
/// A merge, not a lowering: [`builtin_lock::declarations`](crate::builtin_lock::declarations)
/// is already the [`KindFactRow`] shape the committed family is, off the same document
/// [`crate::builtin`] projects the floor contracts from.
#[must_use]
pub fn kind_facts_over_floor(committed: &[KindFactRow]) -> Vec<KindFactRow> {
    let declared: BTreeSet<&str> = committed.iter().map(|row| row.name.as_str()).collect();
    let mut facts = committed.to_vec();
    facts.extend(
        crate::builtin_lock::declarations()
            .kinds
            .iter()
            .filter(|row| !declared.contains(row.name.as_str()))
            .cloned(),
    );
    facts
}

/// The top-level manifest collection key a registration's key-path label names — the
/// segment its entries land in. `hooks.<Event>` keys under `hooks`, `mcpServers.*` under
/// `mcpServers`: the collection is the label's head, before the first `.`.
fn collection_key_of(key_path: &str) -> String {
    key_path.split('.').next().unwrap_or(key_path).to_string()
}

/// Regenerate one represented manifest whole through the canonical write face and write it
/// like any other projection — its declared collection segments in sorted order, then the
/// container's opaque residue. Returns the [`EmitEntry`] (the same three write outcomes
/// [`emit_one`] reports, off the same [`write_outcome`] join) and the SHA-256 of the bytes
/// now on disk. A pure function of the build, so a double-emit reproduces every byte;
/// nothing is written under `dry_run`. An ownerless manifest (no container member) is
/// labelled by its filename under a `manifest` kind.
///
/// When `cached_raw` is `Some`, uses the pre-read file contents instead of reading again,
/// hoisting the read cost outside this function's loop. When `None`, reads the file directly.
fn emit_manifest(
    locus: &HarnessRelativePath,
    harness_root: &Path,
    build: &ManifestBuild,
    dry_run: bool,
    cached_raw: Option<&str>,
    prior_emit_hashes: &PriorEmitHashes,
) -> Result<(EmitEntry, String), DriftError> {
    let path = &harness_root.join(locus);
    let segments: Vec<crate::json_manifest::CollectionSegment> = build
        .segments
        .iter()
        .map(
            |(collection_key, entries)| crate::json_manifest::CollectionSegment {
                collection_key: collection_key.clone(),
                entries: entries.clone(),
            },
        )
        .collect();
    let desired = crate::json_manifest::write_manifest(&segments, &build.residue);

    let (kind, name) = match &build.container {
        Some(container) => (container.kind.clone(), container.name.clone()),
        None => ownerless_manifest_label(path),
    };
    let row = |outcome| EmitEntry {
        kind: kind.clone(),
        name: name.clone(),
        source_path: path.to_path_buf(),
        outcome,
    };

    let current = if let Some(raw) = cached_raw {
        Some(raw.as_bytes().to_vec())
    } else {
        match crate::bytes::open(path) {
            Ok(bytes) => Some(bytes),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
            Err(source) => {
                return Err(DriftError::Read {
                    path: path.to_path_buf(),
                    source,
                });
            }
        }
    };
    let hash = sha256_hex(desired.as_bytes());
    if current.as_deref() == Some(desired.as_bytes()) {
        return Ok((row(EmitOutcome::Unchanged), hash));
    }
    let outcome = write_outcome(prior_emit_hashes, locus, current.as_deref());
    if !dry_run {
        write_placement(path, &desired)?;
    }
    Ok((row(outcome), hash))
}

/// Every prior lock row's `emit_hash`, keyed by its [`HarnessRelativePath`]: the
/// fingerprint column [`write_outcome`] joins a projection's on-disk bytes against to tell
/// an overwritten hand edit from a plain source-side re-emit. Built once per [`emit`] off
/// the single provenance walk the reap diff already makes.
type PriorEmitHashes = BTreeMap<HarnessRelativePath, String>;

/// Which outcome a re-emit over `current` reports for the projection at harness-relative
/// `locus`: [`Overwritten`](EmitOutcome::Overwritten) when the prior lock fingerprinted
/// this path and the bytes there no longer hash to that fingerprint, otherwise plain
/// [`Emitted`](EmitOutcome::Emitted). Either way emit regenerates the file whole — the
/// classification decides the report line alone.
///
/// The hash is taken over EOL-canonicalized bytes, the same comparator the drift family
/// uses (line endings are layout, not content), so a CRLF-filtered checkout reads
/// `Emitted`. Absent bytes or an absent prior row are `Emitted` too: a first emit —
/// adoption's included, where the one reviewable diff overwrites a hand-authored file on
/// purpose — replaces bytes no lock ever fingerprinted.
#[must_use]
fn write_outcome(
    prior_emit_hashes: &PriorEmitHashes,
    locus: &HarnessRelativePath,
    current: Option<&[u8]>,
) -> EmitOutcome {
    let Some(bytes) = current else {
        return EmitOutcome::Emitted;
    };
    match prior_emit_hashes.get(locus) {
        Some(prior) if sha256_hex(&canonicalize_eol(bytes)) != *prior => EmitOutcome::Overwritten,
        _ => EmitOutcome::Emitted,
    }
}

/// The manifest segment reaps this emit performs: for each represented manifest, every
/// member the on-disk file discovers at a declared collection address — and every opaque
/// residue key it carries — that the payload no longer declares. A represented manifest is
/// regenerated whole through the write face, so an undeclared hook, installed plugin, or
/// residue key would vanish with no finding; this diffs the current file's discovered
/// members and residue keys against the build's `segments` and `residue` and names each
/// dropped one in the reap ledger — the whole-file reap doctrine carried down to a
/// manifest's segments.
///
/// The current file is parsed for **drift detection alone**, never a projection read for
/// meaning: an absent or unreadable file discovers nothing, and the reap is decided here,
/// before a byte is written, so the segment cliff never has to undo a write.
///
/// Returns both the reap entries and a map of manifest paths to their raw file contents
/// (for successful reads), hoisting the read cost outside the emit loop — each manifest
/// file is read exactly once and shared with [`emit_manifest`].
///
/// # Errors
/// Returns [`DriftError::SegmentReapWave`] when the drop is total — every discovered member
/// of one collection gone, the payload declaring none in its place — unless `teardown` is
/// set; [`DriftError::OwnerlessManifestKeys`] when a manifest no container member owns
/// carries a residue key the build does not declare;
/// [`DriftError::OwnerlessManifestEntries`] when such a manifest carries registration
/// entries neither the build renders nor a prior lock row records. Propagates a [`LockRowError`] when a
/// kind fact's collection address carries a key-path label outside the closed vocabulary.
fn manifest_segment_reaps(
    manifests: &BTreeMap<HarnessRelativePath, ManifestBuild>,
    kind_facts: &BTreeMap<&str, &KindFactRow>,
    harness_root: &Path,
    prior_registrations: &[RegistrationRow],
    teardown: bool,
) -> Result<(Vec<EmitEntry>, BTreeMap<HarnessRelativePath, String>), DriftError> {
    let mut reaps = Vec::new();
    let mut cached_raws: BTreeMap<HarnessRelativePath, String> = BTreeMap::new();
    for (path, build) in manifests {
        // Every collection address that targets this manifest file — the kinds whose
        // registration members surface inside it (a hook and an installed plugin both key
        // into one settings.json). A collection with no address here reads as one opaque
        // top-level key, so an undeclared collection still surfaces as a residue-key drop,
        // never silently.
        let mut addresses = Vec::new();
        for facts in kind_facts.values() {
            if manifest_target_path(facts).as_ref() == Some(path)
                && let Some(address) = collection_address_from_row(facts)?
            {
                addresses.push(address);
            }
        }
        let address_refs: Vec<&CollectionAddress> = addresses.iter().collect();

        // Read the current manifest for drift detection only. An absent or unreadable file
        // discovers nothing; a malformed one carries no members this pass can honor — either
        // way the whole-file rewrite below stands, and nothing is falsely reaped.
        let disk_path = harness_root.join(path);
        let Ok(raw) = crate::bytes::open_to_string(&disk_path) else {
            continue;
        };
        increment_manifest_reads();
        let Ok(current) = crate::json_manifest::Manifest::parse(&disk_path, &raw, &address_refs)
        else {
            continue;
        };

        let mut discovered: BTreeMap<&str, usize> = BTreeMap::new();
        for member in &current.members {
            *discovered.entry(member.collection.as_str()).or_default() += 1;
            let declared = build
                .segments
                .get(&member.collection)
                .is_some_and(|entries| entries.contains_key(&member.key));
            if !declared {
                reaps.push(EmitEntry {
                    kind: member.collection.clone(),
                    name: member.key.clone(),
                    source_path: disk_path.clone(),
                    outcome: EmitOutcome::MemberReaped,
                });
            }
        }
        // A residue key drop is keyed by the manifest's filename — the same label an
        // ownerless manifest wears in the ledger.
        let manifest_label = disk_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());
        let undeclared: Vec<String> = current
            .opaque_fields
            .keys()
            // A rejected collection value sits in the residue; a segment this build renders
            // at that key replaces it, so it is no drop.
            .filter(|key| !build.residue.contains_key(*key) && !build.segments.contains_key(*key))
            .cloned()
            .collect();
        if build.container.is_none() && !undeclared.is_empty() {
            return Err(DriftError::OwnerlessManifestKeys {
                manifest: path.to_string(),
                keys: undeclared,
            });
        }
        if build.container.is_none() {
            let entries = unrecorded_registration_entries(
                path,
                build,
                &current,
                &address_refs,
                kind_facts,
                prior_registrations,
            );
            if !entries.is_empty() {
                return Err(DriftError::OwnerlessManifestEntries {
                    manifest: path.to_string(),
                    entries,
                });
            }
            let members = drifted_registration_entries(
                path,
                &build.rendered,
                &raw,
                kind_facts,
                prior_registrations,
            );
            if !members.is_empty() {
                return Err(DriftError::OwnerlessRegistrationDrift {
                    manifest: path.to_string(),
                    members,
                });
            }
        }
        for key in undeclared {
            reaps.push(EmitEntry {
                kind: manifest_label.clone(),
                name: key,
                source_path: disk_path.clone(),
                outcome: EmitOutcome::MemberReaped,
            });
        }

        // The segment cliff: a collection whose every discovered member is dropped, the
        // payload declaring none in its place, is a total teardown of that segment — refused
        // unless the author spells it, the whole-file cliff's segment-level peer. A residue
        // key is no collection, so its drop is a ledger finding but never trips this.
        if !teardown {
            for (collection, count) in &discovered {
                let survives = build
                    .segments
                    .get(*collection)
                    .is_some_and(|entries| !entries.is_empty());
                if !survives {
                    return Err(DriftError::SegmentReapWave {
                        manifest: path.to_string(),
                        collection: (*collection).to_string(),
                        count: *count,
                    });
                }
            }
        }

        // Cache the raw file contents for reuse in emit_manifest, hoisting the read cost
        // outside the emit loop.
        cached_raws.insert(path.clone(), raw);
    }
    Ok((reaps, cached_raws))
}

/// The `<collection>.<key>` addresses at which an ownerless manifest carries registration
/// members no emit can account for, sorted. With no fingerprint over the file, the prior
/// lock's registration rows are the record of what an earlier emit wrote: a key whose
/// on-disk members outnumber the rows the prior lock carries for it holds hand-added
/// content, and when any of its members is one this build does not render equal, the
/// rewrite could delete that content. Which unmatched member is the hand one is beyond what
/// the lock can tell, so the key refuses whole. A hand edit that keeps the count stays
/// invisible: the lock records how many groups emit wrote, never their bytes.
fn unrecorded_registration_entries(
    path: &HarnessRelativePath,
    build: &ManifestBuild,
    current: &crate::json_manifest::Manifest,
    address_refs: &[&CollectionAddress],
    kind_facts: &BTreeMap<&str, &KindFactRow>,
    prior_registrations: &[RegistrationRow],
) -> Vec<String> {
    // The members this build renders, read through the same parser as the disk file so the
    // two sides compare in one currency; a render that will not parse matches nothing.
    let segments: Vec<crate::json_manifest::CollectionSegment> = build
        .segments
        .iter()
        .map(
            |(collection_key, entries)| crate::json_manifest::CollectionSegment {
                collection_key: collection_key.clone(),
                entries: entries.clone(),
            },
        )
        .collect();
    let desired_raw = crate::json_manifest::write_manifest(&segments, &build.residue);
    let mut desired = crate::json_manifest::Manifest::parse(
        &current.provenance.source_path,
        &desired_raw,
        address_refs,
    )
    .map(|manifest| manifest.members)
    .unwrap_or_default();

    // Per entry key: (members on disk, members this build does not render equal).
    let mut on_disk: BTreeMap<(&str, &str), (usize, usize)> = BTreeMap::new();
    for member in &current.members {
        let counts = on_disk
            .entry((member.collection.as_str(), member.key.as_str()))
            .or_default();
        counts.0 += 1;
        if let Some(index) = desired.iter().position(|wanted| wanted == member) {
            desired.swap_remove(index);
        } else {
            counts.1 += 1;
        }
    }

    let recorded = |collection: &str, key: &str| {
        prior_registrations
            .iter()
            .filter(|row| {
                row.key == key
                    && collection_key_of(&row.key_path) == collection
                    && kind_facts
                        .get(row.kind.as_str())
                        .and_then(|facts| manifest_target_path(facts))
                        .as_ref()
                        == Some(path)
            })
            .count()
    };
    on_disk
        .into_iter()
        .filter(|((collection, key), (count, unmatched))| {
            *unmatched > 0 && *count > recorded(collection, key)
        })
        .map(|((collection, key), _)| format!("{collection}.{key}"))
        .collect()
}

/// The member addresses of the entries in an ownerless manifest a hand edit changed since
/// the prior emit, sorted. Per `(collection, key)` the prior lock fingerprinted, an entry
/// on disk is accounted for when it hashes to a prior row's [`RegistrationRow::emit_hash`]
/// or to an entry of `rendered` (emit's build; `check`, rendering nothing, passes none);
/// an unaccounted entry is drift once a fingerprinted one has vanished — the edit replaced it. A hand-added entry leaves every fingerprint in
/// place and is [`unrecorded_registration_entries`]' to refuse. A prior row with no hash
/// is unknown, never drift. The address names the drifted entry by its own lifted fields,
/// so a hook group routes to `hook:<Event>:<matcher>`.
fn drifted_registration_entries(
    path: &HarnessRelativePath,
    rendered: &[RenderedEntry],
    raw: &str,
    kind_facts: &BTreeMap<&str, &KindFactRow>,
    prior_registrations: &[RegistrationRow],
) -> Vec<String> {
    let Ok(document) = serde_json::from_str::<JsonValue>(raw) else {
        return Vec::new();
    };
    let mut prior: BTreeMap<(String, &str), (&str, Vec<&str>)> = BTreeMap::new();
    for row in prior_registrations {
        let Some(hash) = &row.emit_hash else {
            continue;
        };
        let targets_path = kind_facts
            .get(row.kind.as_str())
            .and_then(|facts| manifest_target_path(facts))
            .as_ref()
            == Some(path);
        if targets_path {
            prior
                .entry((collection_key_of(&row.key_path), row.key.as_str()))
                .or_insert_with(|| (row.kind.as_str(), Vec::new()))
                .1
                .push(hash.as_str());
        }
    }

    let mut drifted = BTreeSet::new();
    for ((collection, key), (kind, hashes)) in &prior {
        let Some(value) = document
            .get(collection)
            .and_then(|entries| entries.get(*key))
        else {
            continue;
        };
        let shape = kind_facts
            .get(kind)
            .and_then(|facts| collection_address_from_row(facts).ok().flatten())
            .map(|address| address.entry_shape);
        let (on_disk, lifted): (Vec<&JsonValue>, &[String]) = match &shape {
            Some(crate::kind::EntryShape::GroupArray { lifted_fields, .. }) => (
                value
                    .as_array()
                    .map(|groups| groups.iter().collect())
                    .unwrap_or_default(),
                lifted_fields,
            ),
            _ => (vec![value], &[]),
        };
        let on_disk: Vec<(String, &JsonValue)> = on_disk
            .into_iter()
            .map(|entry| (entry_hash(entry), entry))
            .collect();
        let replaced = hashes
            .iter()
            .any(|hash| !on_disk.iter().any(|(disk, _)| disk == hash));
        if !replaced {
            continue;
        }
        let rendered = |hash: &str| {
            rendered.iter().any(|entry| {
                entry.collection == *collection && entry.key == *key && entry.hash == hash
            })
        };
        for (hash, entry) in &on_disk {
            if hashes.contains(&hash.as_str()) || rendered(hash) {
                continue;
            }
            let mut name = (*key).to_string();
            for qualifier in lifted
                .iter()
                .filter_map(|field| entry.get(field).and_then(JsonValue::as_str))
            {
                name.push(':');
                name.push_str(qualifier);
            }
            drifted.insert(host_address(kind, &name));
        }
    }
    drifted.into_iter().collect()
}

/// What emit derives from one layout source in a single read: its member collections
/// as `nested_member` declaration rows, its prose imports as content-dependency
/// [`LayoutImportRow`]s the lock fingerprints, what its verbatim prose regions captured
/// as [`LayoutProseRow`]s, and its `satisfies` edge slot as
/// [`SatisfiesRow`] fill edges. All fall out of the one document read, so they travel
/// together rather than forcing a second pass over the same source.
struct LayoutDerivation {
    /// The layout host's own address — the identity `check` reads off the same document,
    /// which every row below keys under and the `layout_source` record names.
    host: String,
    /// The collection members, lowered into `nested_member` rows.
    nested: Vec<NestedMemberRow>,
    /// The prose imports, resolved and fingerprinted.
    imports: Vec<LayoutImportRow>,
    /// What the verbatim prose regions captured, one row per region that took a span.
    prose: Vec<LayoutProseRow>,
    /// The `satisfies` edge slot's entries, lowered into `satisfies` fill-edge rows —
    /// the layout host's own fill claims, keyed by its member name exactly as a
    /// file-content member's SDK-emitted rows are.
    satisfies: Vec<SatisfiesRow>,
}

/// The edge fields each kind declares, off the lock's `assembly` `edge` facts, keyed by
/// the fact's `from` kind — the one derivation every edge-field reader folds over
/// ([`CustomKind::edge_field_slots`], the embedded-member placement lift). A fact with no
/// `from` names no kind to key under; [`edges_from_declarations`] rejects it at load.
///
/// # Errors
///
/// Returns a [`LockRowError`] when an `edge` fact omits its required `field` column — a
/// corrupt assembly row surfaced loud, never a silently dropped slot.
pub fn edge_fields_by_kind(
    assembly: &[AssemblyFactRow],
) -> Result<BTreeMap<String, BTreeSet<String>>, LockRowError> {
    let mut by_kind: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for fact in assembly.iter().filter(|fact| fact.fact == "edge") {
        let Some(from) = fact.from.clone() else {
            continue;
        };
        by_kind
            .entry(from)
            .or_default()
            .insert(edge_column(fact.field.clone(), "field")?);
    }
    Ok(by_kind)
}

/// The member address `member` wears — [`crate::member_address::address_of`]'s **emit-side
/// twin**, over a payload member whose host arrives as its own `host` column rather than
/// already folded into its identity.
///
/// A nested **file** child's identity is its whole `<host-address>/<kind>/<key>` address,
/// so two hosts may each carry a `checklist` and each one still names exactly one member.
/// Every emit-side spelling of a member's address that `check` reads back against the
/// corpus goes through here — the `layout_source` record the root's `locus-declared`
/// clause asks about, and the rows a layout document lowers into — so the two faces
/// cannot key one member two ways.
fn payload_member_address(member: &PayloadMember) -> String {
    member_address_under(member.host.as_deref(), &member.kind, &member.name)
}

/// The member address a `(kind, key)` pair wears beneath `host` — the one home for the
/// discrimination [`crate::member_address::address_of`] draws, for the sites where the
/// host arrives as a **column of its own** rather than already folded into the identity.
///
/// `host` carries the host member's own whole address, so the join nests as deep as the
/// model does; absent, the pair is a top-level member's and its address is its kind joined
/// onto its name. Both the payload side ([`payload_member_address`]) and the lock-row side
/// ([`config_stale_from_doc`]) reach it, so a finding raised at emit and a finding raised
/// at check cannot name one member two ways.
fn member_address_under(host: Option<&str>, kind: &str, key: &str) -> String {
    match host {
        Some(host) => nested_address(host, kind, key),
        None => host_address(kind, key),
    }
}

/// Read one layout member's document off disk and lower it into declaration rows — the
/// rows emit derives from a layout source (`pipeline.md`, "The lock"). The host address is
/// the layout member's own ([`payload_member_address`]); each collection member becomes one
/// embedded member of its declared child kind, keyed by its slugged-heading (or explicit-key)
/// identity, carrying its own sub-heading spans as leaves. Each prose region declared as
/// an import resolves against raw disk to the file's contents ([`resolve_source_dependency`]),
/// fingerprinted so a moved target is drift; a dangling target refuses loud before a byte
/// is written.
///
/// # Errors
/// Returns a [`DriftError`] if the document cannot be read, a dangling import is found, or
/// a `LayoutError` (as a [`miette::Report`]) when the document does not fit its declared
/// layout.
fn derive_layout_rows(
    kind: &CustomKind,
    layout: &Layout,
    member: &PayloadMember,
    source_path: &Path,
    harness_root: &Path,
    member_index: &BTreeMap<PathBuf, String>,
    edge_fields: &BTreeSet<String>,
) -> miette::Result<LayoutDerivation> {
    let disk_path = harness_root.join(source_path);
    let (host, document) = read_layout_document(kind, layout, member, &disk_path, edge_fields)?;

    let mut imports = Vec::new();
    for region in &layout.regions {
        let LayoutRegion::Prose {
            import: Some(target),
        } = region
        else {
            continue;
        };
        let base_dir = source_path.parent().unwrap_or_else(|| Path::new("."));
        let (row, _bytes) =
            resolve_source_dependency(&host, target, base_dir, harness_root, member_index)?;
        imports.push(row);
    }

    Ok(LayoutDerivation {
        host,
        nested: document.nested,
        imports,
        prose: document.prose,
        satisfies: document.satisfies,
    })
}

/// The declaration rows one layout **document** yields, read off disk — the part of a
/// layout source's lowering that is the document's alone, with no dependency on how the
/// reader reached it.
///
/// Both faces of a layout document share the one lowering ([`lower_layout_reading`]).
/// `emit` lowers a committed layout host's source into the rows it writes to the lock
/// ([`derive_layout_rows`], which adds the prose imports it also fingerprints); `check`
/// derives a **local**-locus member's rows at read time, because a local locus's rows
/// never enter the lock to be read back. One lowering means the two faces can never
/// disagree about what a document declares — the same posture [`CustomKind::edge_field_slots`]
/// takes for the slots this read is handed. Only the *reach* differs: `emit` reads and
/// parses the document ([`read_layout_document`]), `check` lowers the reading its unit
/// adapter already parsed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutDocumentRows {
    /// The collection members, lowered into `nested_member` rows.
    pub nested: Vec<NestedMemberRow>,
    /// The `satisfies` edge slot's entries, lowered into fill-edge rows.
    pub satisfies: Vec<SatisfiesRow>,
    /// What each verbatim prose region captured, lowered into `layout_prose` rows — one
    /// per region that took a span, none for a region that read empty.
    pub prose: Vec<LayoutProseRow>,
}

/// Read the layout document at `disk_path`, parse its body under `layout`, and lower the
/// reading into the rows it declares — the reaching half, for a caller that does not
/// already hold the document. A caller that has already parsed one lowers its reading
/// directly ([`lower_layout_reading`]) rather than reading and parsing it twice.
///
/// Returns the address the rows key under beside them: the member's identity is the one
/// `check` reads off the same document. A path-shaped or file-shaped unit's identity is
/// the placement emit composed from the member's own name, so the name is it; a
/// `named-field` unit's is the document's own frontmatter value, which the program's name
/// does not govern.
///
/// # Errors
/// Returns a [`DriftError`] when the document cannot be read or is not UTF-8, the
/// frontmatter adapter's refusal when its frontmatter is malformed or names no id, or a
/// `LayoutError` (as a [`miette::Report`]) when its body does not fit its declared layout.
fn read_layout_document(
    kind: &CustomKind,
    layout: &Layout,
    member: &PayloadMember,
    disk_path: &Path,
    edge_fields: &BTreeSet<String>,
) -> miette::Result<(String, LayoutDocumentRows)> {
    let base = disk_path.parent().unwrap_or(disk_path);
    let document = read_layout_document_member(&crate::bytes::Bytes::new(), kind, disk_path, base)
        .map_err(|fault| match fault {
            LayoutDocumentFault::Read(err) => miette::Report::new(DriftError::from(err)),
            LayoutDocumentFault::Frontmatter(err) => miette::Report::new(err),
        })?;
    let host = match &kind.unit_shape {
        Some(UnitShape::NamedField { .. } | UnitShape::NamedFieldOrFile { .. }) => {
            member_address_under(member.host.as_deref(), &member.kind, &document.id)
        }
        _ => payload_member_address(member),
    };
    let reading = layout.read(&document.body, disk_path, edge_fields)?;
    let rows = lower_layout_reading(layout, &host, reading);
    Ok((host, rows))
}

/// Read one layout document off disk through its format's frontmatter adapter — the **one
/// counted door** onto a layout document's bytes. Both sites that load one come through
/// here: the unit adapter that fills a member's fields off its sections
/// (`compose::layout_unit`) and the reaching half of the row derivation above. Counting at
/// the door rather than per caller makes [`layout_document_read_count`] the pass's true
/// disk-read total, which is what lets a count pin catch a document read a second time.
///
/// A layout structures the body alone: the document's frontmatter, its fields and the
/// identity the kind's unit shape takes off them read exactly as a `file`-content member's
/// do ([`crate::frontmatter::Member::from_source_rooted`]), and the returned member's
/// `body` is what the layout parses. `base` is the fold base a file-shaped id folds
/// against.
///
/// The fault comes back split rather than mapped: the two callers sit in different
/// vocabularies (a unit adapter refuses a read as a
/// [`LayoutError`](crate::layout::LayoutError), the row lowering as a [`DriftError`]),
/// so each maps the read half at its own call site; the frontmatter half is the
/// frontmatter adapter's own refusal on either face.
///
/// # Errors
/// Returns a [`LayoutDocumentFault`] when the document cannot be read, is not valid UTF-8,
/// carries a malformed frontmatter block, or yields no id for its kind's unit shape.
pub(crate) fn read_layout_document_member(
    bytes: &crate::bytes::Bytes,
    kind: &CustomKind,
    disk_path: &Path,
    base: &Path,
) -> Result<crate::frontmatter::Member, LayoutDocumentFault> {
    let raw = bytes
        .read_utf8(disk_path)
        .map_err(LayoutDocumentFault::Read)?;
    let member = crate::frontmatter::Member::from_text_rooted(kind, &raw, disk_path, base)
        .map_err(LayoutDocumentFault::Frontmatter)?;
    increment_layout_document_reads();
    Ok(member)
}

/// Why [`read_layout_document_member`] could not hand back a document: its bytes, or its
/// frontmatter.
#[derive(Debug)]
pub(crate) enum LayoutDocumentFault {
    /// The document could not be read or decoded — each caller's own vocabulary maps it.
    Read(crate::hash::ReadUtf8Error),
    /// The frontmatter adapter refused the document, as it refuses any file member's.
    Frontmatter(crate::frontmatter::FrontmatterError),
}

/// Lower an already-parsed [`LayoutReading`] into the rows its document declares — the
/// member collections' embedded members, the `satisfies` edge slot's fill claims, and
/// what each verbatim prose region captured, each keyed by the host member's own
/// **address**.
///
/// `host` is that address, already spelled: a top-level member's `<kind>:<name>`, and a
/// nested **file** child's whole `<host-address>/<kind>/<key>` — so neither face spells the
/// grammar here. Both hand it in through [`crate::member_address`], the grammar's one home
/// (emit through [`payload_member_address`], check through
/// [`crate::member_address::address_of`] over the unit's own id), because a file child's
/// identity *is* host-scoped and a kind colon-joined onto it a second time would key its
/// rows under an address no member resolves.
///
/// Nothing here reaches disk or re-reads the document's heading tree: the reading is the
/// parse, taken by value, so the caller that already holds one pays neither a second read
/// nor a second parse for the rows. The reading's field half is the unit adapter's
/// (`compose::layout_unit`); this half is the rows'.
#[must_use]
pub fn lower_layout_reading(
    layout: &Layout,
    host: &str,
    reading: LayoutReading,
) -> LayoutDocumentRows {
    let host = host.to_string();

    // A `satisfies` edge slot's entries are the host's own fill claims, keyed by its own
    // member address (the label `resolve_kind_units` folds them back onto) — a dangling
    // one is the gate's existing `requirement.resolves` refusal to catch, never a new one.
    let satisfies = reading
        .edges
        .get(crate::kind::SATISFIES_EDGE_FIELD)
        .into_iter()
        .flatten()
        .map(|requirement| SatisfiesRow {
            member: host.clone(),
            requirement: requirement.clone(),
        })
        .collect();

    // What the verbatim prose regions took. `Layout::read` pushes exactly one span per
    // declared `Prose` region, in declared order, so zipping the declared regions with
    // the read spans pairs each span with the region that captured it — the region's own
    // position, the only identity a prose region has (it declares no slot and no key).
    // A region that read empty — an `import` region, whose content rides the
    // `layout_import` family instead, or a verbatim one the document gave no preamble —
    // captured nothing, so it declares no row.
    let prose = layout
        .regions
        .iter()
        .enumerate()
        .filter(|(_, region)| matches!(region, LayoutRegion::Prose { .. }))
        .zip(&reading.prose)
        .filter(|(_, span)| !span.is_empty())
        .map(|((region_index, _), span)| LayoutProseRow {
            member: host.clone(),
            region_index,
            prose: span.clone(),
        })
        .collect();

    let nested = reading
        .members
        .into_iter()
        .map(|member| NestedMemberRow {
            host: host.clone(),
            kind: member.member_kind,
            key: member.key,
            // A layout reads each sub-heading as one span, so its leaves are text; an
            // address list reaches a row only off the SDK's typed value.
            leaves: member
                .leaves
                .into_iter()
                .map(|(field, span)| (field, crate::extract::Leaf::Text(span)))
                .collect(),
            collections: Vec::new(),
            // A member embedded in a layout document is read off its host's declared
            // layout — source, never projection — so no format rendered it: none could
            // have omitted an edge, and there is no rendered span to budget.
            placed_edges: None,
            rendered_lines: None,
            rendered_chars: None,
        })
        .collect();
    LayoutDocumentRows {
        nested,
        satisfies,
        prose,
    }
}

/// Resolve one prose reference — a layout region's `import` or a composed-prose
/// `include` — to its target file's contents, fingerprint it, and return the bytes.
///
/// `target` joins onto `base_dir` — both harness-relative: the referencing document's own
/// directory for a layout import, `.` for an include whose SDK-resolved absolute path was
/// relativized against the root ([`harness_relative`]). That resolved path is what the row
/// records and what the member index is keyed by; `harness_root` joins it back on to reach
/// **raw disk**, never the ignore-filtered discovery view. The two are split because the
/// row is committed and the read is not: a row spelling the emit's cwd resolves under no
/// other one.
///
/// A target absent from disk is a dangling reference, refused loud. When the resolved path
/// is a member's own projection, the edge names that member; a plain repository file
/// carries a content dependency but no member edge (an empty `target`). The returned bytes
/// are verbatim — the same single read the fingerprint is taken over, so a splicing caller
/// pulls exactly the target's own bytes (one read, no time-of-check gap) — while the
/// fingerprint itself is EOL-blind: it hashes [`canonicalize_eol`] of that read, the
/// vocabulary [`source_dep_stale_from_doc`] compares in, so a CRLF target reads fresh
/// against its own baseline instead of drifting forever.
///
/// # Errors
/// Returns [`DriftError::DanglingImport`] when the target does not exist, or
/// [`DriftError::Read`] when it exists but cannot be read.
fn resolve_source_dependency(
    host: &str,
    target: &str,
    base_dir: &Path,
    harness_root: &Path,
    member_index: &BTreeMap<PathBuf, String>,
) -> Result<(LayoutImportRow, Vec<u8>), DriftError> {
    let resolved = crate::path::normalize_path(&base_dir.join(target));
    let disk_path = harness_root.join(&resolved);
    let bytes = match crate::bytes::open(&disk_path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            return Err(DriftError::DanglingImport {
                member: host.to_string(),
                import: target.to_string(),
                path: disk_path,
            });
        }
        Err(source) => {
            return Err(DriftError::Read {
                path: disk_path,
                source,
            });
        }
    };
    let row = LayoutImportRow {
        member: host.to_string(),
        target: member_index.get(&resolved).cloned().unwrap_or_default(),
        source_path: HarnessRelativePath::from_path(&resolved),
        import_hash: sha256_hex(&canonicalize_eol(&bytes)),
    };
    Ok((row, bytes))
}

/// Fingerprint every declared input — the files the program's members say their
/// claims rest on — into the lock's `input` source-dependency family.
///
/// Each row's path arrives SDK-resolved and absolute, as an include's does, so it is
/// re-expressed against `harness_root` ([`harness_relative`]) before it is resolved and
/// hashed. No member index is offered: an input's target is a file that need not be a
/// member, so every row's `target` stays empty and no graph surface sees one. Nothing is
/// decoded either: an input moves no byte into any projection, so a binary input is legal.
///
/// # Errors
/// Returns [`DriftError::DanglingImport`] when an input does not exist — refused before a
/// byte is written — or [`DriftError::Read`] when it exists but cannot be read.
fn resolve_inputs(
    rows: &[InputRow],
    harness_root: &Path,
) -> Result<Vec<LayoutImportRow>, DriftError> {
    let no_members = BTreeMap::new();
    let mut resolved = Vec::with_capacity(rows.len());
    for input in rows {
        let relative = harness_relative(&input.member, &input.source_path, harness_root)?;
        let (row, _bytes) = resolve_source_dependency(
            &input.member,
            &relative,
            Path::new("."),
            harness_root,
            &no_members,
        )?;
        resolved.push(row);
    }
    Ok(resolved)
}

use crate::tool::{
    TOOL_BIN_LEAF, TOOL_FILE_LEAF, TOOL_KIND, TOOL_PACKAGE_LEAF, TOOL_PROJECT_LEAF,
    TOOL_SYSTEM_LEAF,
};

/// Claim each root-hosted `{ file }` tool's script by its path: the file joins the roster
/// through its tool, and its bytes are fingerprinted nowhere, so an edit that leaves the
/// command where it was leaves the lock fresh. The path is the harness root's, where the
/// command that runs it resolves it, never a stating module's.
///
/// # Errors
/// Returns [`DriftError::DanglingImport`] when a tool's file does not exist, or
/// [`DriftError::Read`] when its presence cannot be read.
fn resolve_tool_files(
    rows: &[NestedMemberRow],
    harness_root: &Path,
) -> Result<Vec<PathClaimRow>, DriftError> {
    rows.iter()
        .filter(|row| row.kind == TOOL_KIND && row.host == contract::ROOT_OWNER)
        .filter_map(|row| {
            let file = row
                .leaves
                .get(TOOL_FILE_LEAF)
                .and_then(crate::extract::Leaf::text)?;
            let member = crate::member_address::nested_address(&row.host, &row.kind, &row.key);
            Some(resolve_path_claim(&member, file, harness_root))
        })
        .collect()
}

/// Resolve the members' declared path claims into their lock rows, each SDK-resolved
/// absolute path re-expressed against `harness_root` as an input's is. A claim the same
/// member also declares as an input is dropped: the input's fingerprint already holds the
/// file, so a second row would only report its absence twice. Repeats collapse to one row.
///
/// # Errors
/// Returns [`DriftError::DanglingImport`] when a claimed file does not exist,
/// [`DriftError::UnrootedSourcePath`] when it sits outside the harness root, or
/// [`DriftError::Read`] when its presence cannot be read.
fn resolve_claims(
    rows: &[ClaimRow],
    inputs: &[LayoutImportRow],
    harness_root: &Path,
) -> Result<Vec<PathClaimRow>, DriftError> {
    let mut resolved: Vec<PathClaimRow> = Vec::with_capacity(rows.len());
    for claim in rows {
        let relative = harness_relative(&claim.member, &claim.source_path, harness_root)?;
        let row = resolve_path_claim(&claim.member, &relative, harness_root)?;
        let fingerprinted = inputs
            .iter()
            .any(|input| input.member == row.member && input.source_path == row.source_path);
        if !fingerprinted && !resolved.contains(&row) {
            resolved.push(row);
        }
    }
    Ok(resolved)
}

/// Resolve `member`'s claim on the harness-relative `path` into its lock row, refusing a
/// path with no file behind it: a claim records where the file is, never what it says.
///
/// # Errors
/// Returns [`DriftError::DanglingImport`] when no file is at the path, or
/// [`DriftError::Read`] when its presence cannot be read.
fn resolve_path_claim(
    member: &str,
    path: &str,
    harness_root: &Path,
) -> Result<PathClaimRow, DriftError> {
    let resolved = crate::path::normalize_path(Path::new(path));
    let disk_path = harness_root.join(&resolved);
    match claimed_file_present(&disk_path) {
        Ok(true) => Ok(PathClaimRow {
            member: member.to_string(),
            source_path: HarnessRelativePath::from_path(&resolved),
        }),
        Ok(false) => Err(DriftError::DanglingImport {
            member: member.to_string(),
            import: path.to_string(),
            path: disk_path,
        }),
        Err(source) => Err(DriftError::Read {
            path: disk_path,
            source,
        }),
    }
}

/// Whether a regular file stands at `path` — the one presence test a path claim is
/// resolved at emit and judged at `check` by, so the two never disagree on what counts.
fn claimed_file_present(path: &Path) -> std::io::Result<bool> {
    match std::fs::metadata(path) {
        Ok(meta) => Ok(meta.is_file()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err),
    }
}

/// Fingerprint every local module the program's run loaded that its repository tracks
/// into the lock's `module` source-dependency family, each row owned by the root member:
/// a moved module changes what the whole program compiles to, so no one member answers
/// for it. A module the repository's ignore rules exclude (a linked package's build
/// output) is no committed source, so it gets no row.
///
/// # Errors
/// Returns [`DriftError::DanglingImport`] when a reported module no longer exists, or
/// [`DriftError::Read`] when it exists but cannot be read.
fn resolve_modules(
    rows: &[String],
    harness_root: &Path,
) -> Result<Vec<LayoutImportRow>, DriftError> {
    let no_members = BTreeMap::new();
    let mut resolved = Vec::with_capacity(rows.len());
    for module in rows {
        if !crate::import::repository_keeps(Path::new(module), harness_root) {
            continue;
        }
        let relative = harness_relative(contract::ROOT_OWNER, module, harness_root)?;
        let (row, _bytes) = resolve_source_dependency(
            contract::ROOT_OWNER,
            &relative,
            Path::new("."),
            harness_root,
            &no_members,
        )?;
        resolved.push(row);
    }
    Ok(resolved)
}

/// Re-express a source dependency's SDK-resolved absolute `target` as a path relative to
/// `harness_root` — the one home for that transform, and the only place a path enters
/// this pass already absolute. The result matches the member index and rides the lock in
/// the same harness-relative vocabulary a projection path is spelled in, so the committed
/// row resolves under the harness wherever it sits. A target above the root is spelled
/// with `..` segments ([`path::relative_from_root`](crate::path::relative_from_root)) —
/// the spelling a layout region's `import` above the root already records, and the one
/// thing that keeps the lock's bytes identical across two checkouts of one repo.
///
/// Resolves both paths canonically to handle symlink hopping consistently with how the
/// SDK resolves targets: when a symlink sits between the cwd and the harness, the two
/// sides' lexical absolutization can diverge, putting `..` segments in a row that should
/// have none. Canonicalization unifies them first, so the row is harness-relative
/// regardless of symlinks in the cwd.
///
/// # Errors
/// Returns [`DriftError::UnrootedSourcePath`] where no relative path exists at all — a
/// target on another Windows drive. Recording the absolute path instead would commit a
/// row naming one machine's checkout, so the refusal is loud.
fn harness_relative(
    host: &str,
    target: &str,
    harness_root: &Path,
) -> Result<HarnessRelativePath, DriftError> {
    let target_path = PathBuf::from(target);
    // Try canonicalizing both sides to resolve symlinks consistently. The SDK canonicalizes
    // targets via fs::canonicalize (via import.meta.url resolution), so our root must too.
    // Fallback to pure lexical absolutization if either path doesn't exist yet.
    let target_abs = fs::canonicalize(&target_path)
        .or_else(|_| std::path::absolute(&target_path))
        .unwrap_or(target_path);
    let root_abs = fs::canonicalize(harness_root)
        .or_else(|_| std::path::absolute(harness_root))
        .unwrap_or_else(|_| harness_root.to_path_buf());
    match crate::path::relative_from_root(&root_abs, &target_abs) {
        Some(relative) => Ok(HarnessRelativePath::from_path(&relative)),
        None => Err(DriftError::UnrootedSourcePath {
            member: host.to_string(),
            import: target.to_string(),
            root: root_abs,
        }),
    }
}

/// Splice each resolved include's `contents` into `body` at its include slot, in order
/// — the body carries one [`INCLUDE_SLOT`] per declared include (SDK-planted, authored
/// order), so the k-th slot becomes the k-th target's text. Splitting on the slot byte
/// yields `contents.len() + 1` chunks when the counts agree.
///
/// # Errors
/// Returns [`DriftError::IncludeArity`] when the body's slot count disagrees with the
/// number of declared includes — a malformed seam.
fn splice_includes(host: &str, body: &str, contents: &[String]) -> Result<String, DriftError> {
    let chunks: Vec<&str> = body.split(INCLUDE_SLOT).collect();
    if chunks.len() != contents.len() + 1 {
        return Err(DriftError::IncludeArity {
            member: host.to_string(),
            declared: contents.len(),
            slots: chunks.len() - 1,
        });
    }
    let mut out = String::from(chunks[0]);
    for (content, chunk) in contents.iter().zip(&chunks[1..]) {
        out.push_str(content);
        out.push_str(chunk);
    }
    Ok(out)
}

/// The projection-path → member-address index every member contributes, keyed by the
/// lexically-normalized harness-relative path so a resolved layout import joins it the way
/// [`resolve_source_dependency`] resolves its target. A member whose kind the payload carries
/// no fact for is skipped — the [`emit`] loop reports that fault where it dispatches.
///
/// The value is the member's own whole address ([`payload_member_address`]), not a label: a
/// reference resolving to a nested file child's projection records that child's
/// `<host-address>/<kind>/<key>` identity, so the edge it lifts into names a member that
/// exists and two hosts' same-keyed children never collide. A top-level member's value is
/// unmoved.
///
/// # Errors
/// Returns the refusals [`member_projection_path`] raises when a member maps to no one
/// projection path — the same ones [`emit`]'s member loop raises, surfaced here so the
/// index never carries a nonsense path — and [`DriftError::ProjectionPathCollision`] when
/// two members derive one path, since the index is the one place every member's path
/// is on hand before a byte is written.
fn member_path_index(
    members: &[PayloadMember],
    kind_facts: &BTreeMap<&str, &KindFactRow>,
) -> Result<BTreeMap<PathBuf, String>, DriftError> {
    let mut index = BTreeMap::new();
    let locations = member_locations(members);
    for member in members {
        let Some(facts) = kind_facts.get(member.kind.as_str()) else {
            continue;
        };
        let path = crate::path::normalize_path(&member_projection_path(
            facts,
            &member.name,
            member.host.as_deref(),
            kind_facts,
            &locations,
        )?);
        if let (Some(location), Some(root)) =
            (member.location.as_deref(), facts.locus_root.as_deref())
        {
            let globs: Vec<&str> = facts.locus_glob.iter().map(String::as_str).collect();
            let (pattern, _) = placement_through(
                facts,
                &globs,
                &member.name,
                member.host.as_deref(),
                Some(location),
            )?;
            refuse_disagreeing_location(facts, member, root, pattern, location)?;
        }
        let address = payload_member_address(member);
        // One path, one owner: two members deriving the same projection would each
        // write it, and whichever the loop reached last would silently win.
        if let Some(first) = index.get(&path) {
            return Err(DriftError::ProjectionPathCollision {
                path: HarnessRelativePath::from_path(&path).to_string(),
                first: String::clone(first),
                second: address,
            });
        }
        index.insert(path, address);
    }
    Ok(index)
}

/// One raw row from the lock's declaration table — all fields as Options, since
/// [`read_prior_provenance_from_doc`], [`config_stale`], and
/// [`emit_owned_targets_from_doc`] each
/// require different subsets of the columns (name+source_path+emit_hash,
/// name+source_path+emit_hash, and name+source_path respectively). A single
/// `walk_lock_rows_from_doc` walks the already-parsed lock once; each consumer
/// filter_maps over rows to extract its required columns.
struct RawLockRow {
    /// The member's kind (bare name — `"skill"`, `"rule"`, …).
    kind: String,
    /// The member's name, absent if the row's `name` column is missing or malformed.
    name: Option<String>,
    /// The host member's own whole address, absent for a top-level member — the column
    /// [`RollupEntry::host`] writes, and the whole of what lets a reader spell a nested
    /// child's address rather than its bare key.
    host: Option<String>,
    /// The projection's on-disk path as the lock recorded it, absent if missing or malformed.
    source_path: Option<HarnessRelativePath>,
    /// The projection's last-emitted fingerprint, absent if the row's `emit_hash` column is missing or malformed.
    emit_hash: Option<String>,
}

/// Extract lock rows from an already-parsed lock document, walking every `[[<kind>]]`
/// array-of-tables entry — returns all columns (as Options) for each row.
fn walk_lock_rows_from_doc(doc: &DocumentMut) -> Vec<RawLockRow> {
    let mut rows = Vec::new();
    for (kind, item) in doc.as_table().iter() {
        let Some(table_rows) = item.as_array_of_tables() else {
            continue;
        };
        for row in table_rows.iter() {
            rows.push(RawLockRow {
                kind: kind.to_string(),
                name: row
                    .get("name")
                    .and_then(Item::as_str)
                    .map(|s| s.to_string()),
                host: row
                    .get("host")
                    .and_then(Item::as_str)
                    .map(|s| s.to_string()),
                source_path: row
                    .get("source_path")
                    .and_then(Item::as_str)
                    .map(|s| HarnessRelativePath::new(s.to_string())),
                emit_hash: row
                    .get("emit_hash")
                    .and_then(Item::as_str)
                    .map(|s| s.to_string()),
            });
        }
    }
    rows
}

/// One provenance row read back off a workspace's prior `lock.toml` — the same
/// `name`/`source_path`/`emit_hash` columns [`config_stale`] and
/// [`emit_owned_targets`] already read, kept here as owned scalars since this
/// reader's rows outlive the parsed document (they cross into the next lock's
/// rewrite).
struct ProvenanceRow {
    /// The member's kind (bare name — `"skill"`, `"rule"`, …).
    kind: String,
    /// The member's name.
    name: String,
    /// The projection's on-disk path, as the lock recorded it.
    source_path: HarnessRelativePath,
    /// The projection's last-emitted fingerprint.
    emit_hash: String,
}

/// Every provenance row the lock document carries, across every kind (built-in and
/// custom) — the anchor [`emit`]'s reap step diffs the current payload's owned paths
/// against to find a lock-known projection with no current owner. A row missing a
/// required column yields no rows — the same tolerant-read absence
/// [`config_stale`]/[`emit_owned_targets`] take: nothing to compare against forges
/// no reap, no drift finding.
fn read_prior_provenance_from_doc(doc: &DocumentMut) -> Vec<ProvenanceRow> {
    walk_lock_rows_from_doc(doc)
        .into_iter()
        .filter_map(|raw| {
            let (Some(name), Some(source_path), Some(emit_hash)) =
                (raw.name, raw.source_path, raw.emit_hash)
            else {
                return None;
            };
            Some(ProvenanceRow {
                kind: raw.kind,
                name,
                source_path,
                emit_hash,
            })
        })
        .collect()
}

/// Classify one lock-known projection whose owning member is gone, mutating no
/// disk state: the bytes at `disk_path` — the row's harness-relative path already
/// joined onto the root this emit targets — are hashed against the row's recorded
/// `emit_hash` to tell `Reaped` (byte-faithful — temper wrote every byte, so
/// deleting it loses nothing authored) from `OrphanDrift` (hand-touched — left
/// in place and reported, never silently deleted). A file already absent yields
/// `None`: there is nothing left to act on. The reap wave is decided over this
/// classification before any deletion runs, so the cliff refusal never has to
/// undo one.
fn classify_orphan(disk_path: &Path, emit_hash: &str) -> Result<Option<EmitOutcome>, DriftError> {
    match crate::bytes::open(disk_path) {
        Ok(bytes) if sha256_hex(&canonicalize_eol(&bytes)) == emit_hash => {
            Ok(Some(EmitOutcome::Reaped))
        }
        Ok(_) => Ok(Some(EmitOutcome::OrphanDrift)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(DriftError::Read {
            path: disk_path.to_path_buf(),
            source,
        }),
    }
}

/// Re-emit one projection whole, returning its [`EmitEntry`] and the SHA-256 of the
/// bytes now on disk (or that would be, under `--dry-run`) — the fresh rollup row's
/// `source_hash`/`emit_hash`, always equal for a payload-compiled member (there is no
/// separate authored-source file to diverge from; the resolved payload IS the source).
///
/// The projection is regenerated from the payload — never merged against on-disk
/// bytes — so a hand-edited projection is simply overwritten: a direct edit to
/// emitted output is drift routed to the source (the root `fresh` clause/the guard
/// surface it), not a mergeable conflict. The on-disk read decides the report line alone:
/// the idempotent [`Unchanged`](EmitOutcome::Unchanged), or — joined against
/// `prior_emit_hashes` through [`write_outcome`] — whether the bytes replaced were
/// temper's own ([`Emitted`](EmitOutcome::Emitted)) or a hand edit
/// ([`Overwritten`](EmitOutcome::Overwritten)).
fn emit_one(
    projection: &Projection,
    harness_root: &Path,
    dry_run: bool,
    prior_emit_hashes: &PriorEmitHashes,
) -> Result<(EmitEntry, String), DriftError> {
    // The projection path is harness-relative (the lock's vocabulary); disk is reached
    // under the root this emit targets, and the report names the file it actually wrote.
    let disk_path = harness_root.join(&projection.source_path);
    let row = |outcome| EmitEntry {
        kind: projection.kind.clone(),
        name: projection.name.clone(),
        source_path: disk_path.clone(),
        outcome,
    };

    // Read the committed projection first — never to merge authored content, but to
    // tell `Emitted` from the idempotent no-op *and* to carry the managed metadata
    // comments through the whole-file re-emit. The managed-by note and banner ride
    // `emit`, which places them below; the schema modeline rides `install`, so emit
    // only preserves it. An absent source carries no placements and is not a conflict:
    // emit writes it.
    let current = match crate::bytes::open(&disk_path) {
        Ok(bytes) => Some(bytes),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(source) => {
            return Err(DriftError::Read {
                path: disk_path.clone(),
                source,
            });
        }
    };
    // A prior placement carries only where the current shape holds its form: the `#`
    // comments live inside a frontmatter block, the banner heads a frontmatterless body.
    // A projection whose kind gained or dropped frontmatter would otherwise carry the old
    // form into the wrong slot — a stray `#` line atop the body — that the next emit,
    // reading the new shape, drops again.
    let frontmatter = renders_frontmatter(projection.format, &projection.fields);
    let mut placements: Vec<String> = current
        .as_deref()
        .map(|bytes| crate::placement::placement_lines(&String::from_utf8_lossy(bytes)))
        .unwrap_or_default()
        .into_iter()
        .filter(|line| {
            let line = line.trim_start();
            if frontmatter {
                line.starts_with('#')
            } else {
                line.starts_with(crate::placement::BANNER_MARKER)
            }
        })
        .collect();

    // Emit owns a represented projection's bytes in full, so it places the
    // managed-projection marker itself rather than leaving a freshly emitted file
    // part-emitted and part-installed until the next `install`. The rendered form
    // follows the artifact's own shape: a frontmatter block carries the `#` note as its
    // leading line, a frontmatterless markdown body carries the HTML-comment banner at
    // its head. A body that renders neither (a JSON document, a frontmatterless
    // non-markdown file) has nowhere inert to hold a marker and takes none.
    let marker = if frontmatter {
        Some((
            crate::placement::NOTE_MARKER,
            crate::placement::NOTE_COMMENT,
        ))
    } else if crate::placement::is_markdown_path(projection.source_path.as_ref()) {
        Some((crate::placement::BANNER_MARKER, crate::placement::BANNER))
    } else {
        None
    };
    if let Some((marker, line)) = marker
        && !placements
            .iter()
            .any(|p| p.trim_start().starts_with(marker))
    {
        placements.push(line.to_string());
    }

    let render = || {
        project_bytes(
            projection.format,
            &projection.fields,
            &projection.body,
            &placements,
        )
        .map(|bytes| canonicalize_eol_str(&bytes))
        .ok_or_else(|| DriftError::FormatHasNoWriteFace {
            member: member_address_under(
                projection.host.as_deref(),
                &projection.kind,
                &projection.name,
            ),
            format: projection
                .format
                .map(|format| format.label().to_string())
                .unwrap_or_default(),
        })
    };
    let desired = render()?;

    // Double-emit determinism: a second
    // projection over the same surface must be byte-identical. Nondeterministic
    // authoring (a timestamp, an unordered map surfacing into a field) is a loud
    // failure here, never a silent churn the next `emit` would rewrite.
    let second_pass = render()?;
    if second_pass != desired {
        return Err(DriftError::Nondeterministic {
            path: disk_path.clone(),
        });
    }

    let hash = sha256_hex(desired.as_bytes());
    if current.as_deref() == Some(desired.as_bytes()) {
        return Ok((row(EmitOutcome::Unchanged), hash));
    }

    let outcome = write_outcome(
        prior_emit_hashes,
        &projection.source_path,
        current.as_deref(),
    );
    if !dry_run {
        write_placement(&disk_path, &desired)?;
    }
    Ok((row(outcome), hash))
}

/// Whether `format` over `fields` renders a `---`-delimited frontmatter block — the one
/// projection shape with a slot for the `#` managed-by note. [`project_bytes`] renders by
/// this predicate and [`emit_one`] picks the marker form by it, so the writer and the
/// marker can never disagree about which artifacts carry frontmatter.
#[must_use]
fn renders_frontmatter(format: Option<Format>, fields: &[(String, JsonValue)]) -> bool {
    matches!(format, Some(Format::YamlFrontmatter) | None) && !fields.is_empty()
}

/// Re-emit the desired projection deterministically through the canonical write face
/// `format` names — **the one write dispatch**, the read side's `read_file_unit` match
/// mirrored: a `json-document` kind renders its fields as the whole JSON artifact, every
/// other file kind renders a `---`-delimited frontmatter block over its body. Both
/// determinism passes route through here, so a per-call-site format match cannot exist to
/// disagree with this one.
///
/// The authored content is *generated*, not patched — a hand-edited
/// field is not preserved (that is drift, routed to the authored source). The managed
/// metadata comments are the one exception the caller feeds in: the managed-by note and
/// banner emit itself places, and the schema modeline install owns, so emit round-trips
/// the ones already on disk rather than dropping them. A JSON document carries none by
/// construction — the metadata forms are a frontmatter comment and a markdown banner,
/// neither of which a JSON artifact's bytes can hold — so that face takes no
/// `placements`. It renders `fields` alone: a JSON document has no prose slot, so `body`
/// reaches this face empty or not at all — [`emit`]'s projection loop refuses a
/// `json-document` member carrying one ([`DriftError::BodyHasNoHome`]) rather than let
/// this arm drop it. An artifact with no fields (a rule that
/// carries no `paths`/unknown keys, a memory `CLAUDE.md`) projects to its body alone —
/// no frontmatter block, so its metadata is the block-level HTML-comment banner heading
/// the body, round-tripped the same way.
///
/// `None` when `format` names a **read face only** (`toml-document`): there is no write
/// face to render through, and inventing one here would be the silent degrade
/// [`DriftError::FormatHasNoWriteFace`] exists to refuse. The match over [`Format`] is
/// exhaustive so that a format joining the vocabulary must answer here rather than
/// inherit the frontmatter fall-through by default; each caller raises the refusal
/// naming its own subject.
#[must_use]
pub fn project_bytes(
    format: Option<Format>,
    fields: &[(String, JsonValue)],
    body: &str,
    placements: &[String],
) -> Option<String> {
    match format {
        Some(Format::JsonDocument) => {
            return Some(crate::json_manifest::write_document(
                &fields.iter().cloned().collect(),
            ));
        }
        Some(Format::TomlDocument) => return None,
        Some(Format::YamlFrontmatter) | None => {}
    }
    if !renders_frontmatter(format, fields) {
        // A frontmatterless projection: the banner, if any, heads the body with
        // one blank line between; otherwise the body alone.
        let mut out = String::new();
        for line in placements {
            out.push_str(line);
            out.push_str("\n\n");
        }
        out.push_str(body);
        return Some(out);
    }
    let mut frontmatter = String::new();
    for line in placements {
        frontmatter.push_str(line);
        frontmatter.push('\n');
    }
    for (key, value) in fields {
        frontmatter.push_str(&render_field(key, value));
    }
    Some(format!("---\n{frontmatter}---\n{body}"))
}

/// Render one frontmatter field as `key: <value>\n`. The value is emitted as
/// compact JSON, which is valid YAML flow — a double-quoted string, a bare number
/// or bool, a `[..]` sequence — so it round-trips back to the same JSON on the next
/// parse (keeping the re-emitted projection idempotent).
fn render_field(key: &str, value: &JsonValue) -> String {
    // Serializing a `serde_json::Value` is infallible in practice; fall back to a
    // null literal rather than panic on the unreachable error path.
    let rendered = serde_json::to_string(value).unwrap_or_else(|_| "null".to_string());
    format!("{key}: {rendered}\n")
}

/// Render an emit report for the terminal: one `<outcome>  <kind>  <name>` line per
/// entry in the report's stable order, then a one-line tally.
#[must_use]
pub fn render_emit(report: &EmitReport) -> String {
    let mut out = String::new();
    let (
        mut emitted,
        mut overwritten,
        mut unchanged,
        mut reaped,
        mut orphan_drift,
        mut member_reaped,
    ) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    for entry in &report.entries {
        match entry.outcome {
            EmitOutcome::Emitted => emitted += 1,
            EmitOutcome::Overwritten => overwritten += 1,
            EmitOutcome::Unchanged => unchanged += 1,
            EmitOutcome::Reaped => reaped += 1,
            EmitOutcome::OrphanDrift => orphan_drift += 1,
            EmitOutcome::MemberReaped => member_reaped += 1,
        }
        out.push_str(&format!(
            "{:<13}  {:<5}  {}\n",
            entry.outcome.label(),
            entry.kind,
            entry.name
        ));
    }
    for dropped in &report.dropped_inputs {
        out.push_str(&format!(
            "{:<13}  {}  {}\n",
            "dropped-input", dropped.member, dropped.source_path
        ));
        if let Some(claimant) = &dropped.restored_by {
            out.push_str(&format!(
                "{:<13}  a check on {claimant} still claims `{}`; declare it in {claimant}'s `inputs` with `input()` to restore its fingerprint\n",
                "",
                dropped.source_path
            ));
        }
    }
    out.push_str(&format!(
        "\n{emitted} emitted, {overwritten} overwritten, {unchanged} unchanged, {reaped} reaped, {orphan_drift} orphan-drift, {member_reaped} member-reaped\n"
    ));
    out
}

// ---------------------------------------------------------------------------
// place — the whole-file direction
// ---------------------------------------------------------------------------

/// One placement's outcome from [`place`] — its own three-state merge, distinct from
/// [`EmitOutcome`]. A placement is merged into a file temper shares with the human, so
/// it keeps `Conflicted`; emit, which regenerates a projection whole, does not. The
/// two-projectors seam stays until `install` rides emit's projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyOutcome {
    /// The placement was written (created or re-placed) to match `desired`, or would
    /// be under `--dry-run`.
    Applied,
    /// `desired` already sat on disk byte-for-byte; nothing to write.
    Unchanged,
    /// The placement drifted from its recorded baseline *and* differs from `desired`
    /// — a human changed it out from under temper, surfaced rather than clobbered.
    Conflicted,
    /// A `hook` member is seated at this placement's own `(event, matcher)` address and
    /// runs something other than the placement's command — so the projection carries the
    /// member's bytes, not temper's. The placement is *stale*, not settled: this is the
    /// shape a respelled gate command leaves behind, and it is reported with the remedy
    /// its module owes rather than passed over.
    SupersededByMember,
    /// The placement holds a retired engine rendering of its own command — bytes an older
    /// temper wrote. Stale, and re-rendering converges it.
    Retired,
}

impl ApplyOutcome {
    /// The lower-case label used in the rendered report and stable for tests.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            ApplyOutcome::Applied => "applied",
            ApplyOutcome::Unchanged => "unchanged",
            ApplyOutcome::Conflicted => "conflicted",
            ApplyOutcome::SupersededByMember => "superseded-by-member",
            ApplyOutcome::Retired => "retired",
        }
    }
}

/// Project `desired` onto `path` under a three-state merge — the whole-file
/// placement direction, for artifacts temper *places* rather than emits.
/// It carries its own
/// [`ApplyOutcome`] and reuses [`DriftError`] so `install` builds on this write-back
/// direction; unlike [`emit`], which regenerates a projection whole, a placement
/// merges into a file it shares with the human, so it keeps conflict detection (the
/// two-projectors seam stays until `install` rides emit's projection).
///
/// The three states are the engine's own: **desired** (the caller's bytes),
/// **last-applied** (the fingerprint of the file as temper last wrote it, from
/// `last_applied`), and **real on-disk**. The merge:
///
/// - target **absent** ⇒ [`ApplyOutcome::Applied`] — the placement is *created*
///   (an `install` onto a harness that does not carry it yet, or re-placing one a
///   human deleted): a placement has no prior on-disk source to have been deleted,
///   so writing it is the whole point.
/// - real **equals** desired ⇒ [`ApplyOutcome::Unchanged`] (the idempotent no-op).
/// - real **differs**, and either no baseline is recorded (`last_applied` is
///   `None`) or real still hashes to it ⇒ [`ApplyOutcome::Applied`], desired
///   written.
/// - real **differs** and has drifted from a recorded baseline ⇒
///   [`ApplyOutcome::Conflicted`]: a human changed the placement out from under
///   temper, so the merge surfaces the choice and writes nothing.
///
/// A `None` `last_applied` is the *idempotent-placement* mode: when `desired` is a
/// pure function of the current file (temper's own gate wiring merged into it),
/// temper keeps no fingerprint of its own — re-running re-derives the invariant —
/// so a present-but-different file is a clean merge target, never a conflict. A
/// caller that records a fingerprint gets full conflict detection by passing
/// `Some`. Nothing is written under `dry_run`; the outcome is computed all the same.
pub fn place(
    bytes: &crate::bytes::Bytes,
    path: &Path,
    desired: &str,
    last_applied: Option<&str>,
    dry_run: bool,
) -> Result<ApplyOutcome, DriftError> {
    let real = match bytes.read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            // Absent: create it (fresh install / re-place). There is nothing on disk
            // to conflict with, so the placement is always written.
            if !dry_run {
                write_placement_through(bytes, path, desired)?;
            }
            return Ok(ApplyOutcome::Applied);
        }
        Err(source) => {
            return Err(DriftError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    if *real == *desired.as_bytes() {
        return Ok(ApplyOutcome::Unchanged);
    }

    // The file differs from desired. With no recorded baseline the merge trusts the
    // projection (an idempotent placement); with one, a drift away from it is a
    // human edit the merge must surface rather than clobber.
    let drifted_from_baseline =
        last_applied.is_some_and(|baseline| sha256_hex(&canonicalize_eol(&real)) != baseline);
    if drifted_from_baseline {
        return Ok(ApplyOutcome::Conflicted);
    }

    if !dry_run {
        write_placement_through(bytes, path, desired)?;
    }
    Ok(ApplyOutcome::Applied)
}

/// Write a placement's bytes to `path`, creating any missing parent directories.
/// Both failures surface as [`DriftError::Write`] so a placement that cannot be
/// written **errors loudly** rather than silently skipping.
fn write_placement(path: &Path, desired: &str) -> Result<(), DriftError> {
    crate::fs_util::write_creating_parents(path, desired.as_bytes()).map_err(|source| {
        DriftError::Write {
            path: path.to_path_buf(),
            source,
        }
    })
}

/// [`write_placement`] through `bytes`, so the owner's later readers see the write.
fn write_placement_through(
    bytes: &crate::bytes::Bytes,
    path: &Path,
    desired: &str,
) -> Result<(), DriftError> {
    bytes
        .write(path, desired.as_bytes())
        .map_err(|source| DriftError::Write {
            path: path.to_path_buf(),
            source,
        })
}

// ---------------------------------------------------------------------------
// the `fresh` clause's projection half — the freshness fact the gate reads
// ---------------------------------------------------------------------------

/// The projection-freshness findings for a surface `workspace_dir`:
/// a
/// committed projection whose bytes no longer match the emit fingerprint the lock
/// recorded — the authored source changed and `emit` has not run, or the emitted
/// output was hand-edited. One finding
/// per drifted row, pointing at the projection that moved.
///
/// `clause` is the root member's own [`contract::Predicate::Fresh`] clause
/// ([`crate::engine::root_clause`]), and it is every channel a finding carries: the
/// author's declared severity, the `label` the finding reports under, and the guidance
/// the gate teaches through. How loudly drift is treated is the clause's to declare,
/// never this judge's (`specs/model/pipeline.md`, "Drift") — the shipped root default
/// binds it at `advisory`, so an adopter who declares nothing sees the same nudge to
/// re-emit, and a `.temper/dial.toml` naming the label at `required` makes a drifted
/// projection block.
///
/// Read off `<workspace_dir>/lock.toml` — every `[[<kind>]]` row (built-in and custom):
/// each row's `source_path` is re-hashed and compared to its `emit_hash`. A row without
/// an `emit_hash` (a lock predating the fingerprint) or a `source_path` that cannot be
/// read is **skipped** — the safe direction, since
/// absent evidence must never *forge* a staleness finding (a removed source is the drift
/// engine's `removed` state, not this freshness fact). A missing or malformed lock
/// yields no findings for the same reason.
///
/// An in-place member carries **no lock row** (`install` writes no copy tree, no lock — the
/// landscape file is its own source), so it contributes no freshness fact here: an
/// in-place member cannot drift.
#[must_use]
pub fn config_stale(
    workspace_dir: &Path,
    clause: &contract::Clause,
) -> Vec<crate::check::Diagnostic> {
    // A lock that exists but will not parse is tolerated as empty — absent evidence
    // forges no finding, the tolerance this judge's doc comment states above.
    let doc = read_lock_document(workspace_dir).unwrap_or_default();
    config_stale_from_doc(&doc, workspace_dir, clause)
}

/// Staleness findings from the given lock document without re-reading from disk.
/// Reuses a parsed lock document to avoid duplicate read+parse operations when gate()
/// already holds the document. Findings are harness-relative to `workspace_dir`, and
/// each reads its severity, label and guidance off `clause` as [`config_stale`] documents.
pub fn config_stale_from_doc(
    doc: &DocumentMut,
    workspace_dir: &Path,
    clause: &contract::Clause,
) -> Vec<crate::check::Diagnostic> {
    config_stale_members_from_doc(&crate::bytes::Bytes::new(), doc, workspace_dir, clause)
        .into_iter()
        .map(|finding| finding.finding)
        .collect()
}

/// A finding paired with the address of the member it indicts — what a caller resolving
/// the member's own enforcement mode reads ([`crate::compose::EnforcementModes`]).
#[derive(Debug, Clone)]
pub struct MemberFinding {
    /// The indicted member's whole address.
    pub member: String,
    /// The finding itself.
    pub finding: crate::check::Diagnostic,
}

/// [`config_stale_from_doc`]'s findings, each paired with the member whose projection or
/// registration entry drifted.
#[must_use]
pub fn config_stale_members_from_doc(
    bytes: &crate::bytes::Bytes,
    doc: &DocumentMut,
    workspace_dir: &Path,
    clause: &contract::Clause,
) -> Vec<MemberFinding> {
    let mut findings = Vec::new();
    let harness_root = harness_root_of(workspace_dir);
    for raw in walk_lock_rows_from_doc(doc) {
        let (Some(name), Some(source_path), Some(emit_hash)) =
            (raw.name, raw.source_path, raw.emit_hash)
        else {
            continue;
        };
        // Only a present-and-differing projection is stale: a source that is gone
        // (or otherwise unreadable) is the `removed`/drift axis, never forged here.
        // The row is harness-relative, so it resolves under the harness this check
        // was aimed at, whatever the cwd.
        let Ok(real) = bytes.read(&harness_root.join(&source_path)) else {
            continue;
        };
        if sha256_hex(&canonicalize_eol(&real)) != emit_hash {
            // The member's own whole address, never its bare `name`: a nested file
            // child's identity *is* its `<host-address>/<kind>/<key>` address, so two
            // same-keyed children under different hosts are two findings a reader can
            // tell apart (`specs/model/representation.md`, "member").
            let member = member_address_under(raw.host.as_deref(), &raw.kind, &name);
            let finding = crate::check::Diagnostic::from_clause(
                clause,
                &source_path as &str,
                format!(
                    "committed projection `{source_path}` (member `{member}`) does not match the lock's emit fingerprint — the authored source changed and `emit` has not run, or the projection was hand-edited; re-emit to reconcile"
                ),
            );
            findings.push(MemberFinding { member, finding });
        }
    }
    findings.extend(drifted_ownerless_registrations(
        bytes,
        doc,
        &harness_root,
        clause,
    ));
    findings
}

/// The fresh findings for hand-edited entries in manifests no member owns, one per drifted
/// entry, named by its owning member. Only rows carrying an entry hash take part — a
/// hashless row is unknown, never drift — and an unreadable lock or manifest yields none.
fn drifted_ownerless_registrations(
    bytes: &crate::bytes::Bytes,
    doc: &DocumentMut,
    harness_root: &Path,
    clause: &contract::Clause,
) -> Vec<MemberFinding> {
    let Ok(declarations) = declarations_from_doc(doc) else {
        return Vec::new();
    };
    let facts = kind_facts_over_floor(&declarations.kinds);
    let kind_facts: BTreeMap<&str, &KindFactRow> =
        facts.iter().map(|row| (row.name.as_str(), row)).collect();
    let manifests: BTreeSet<HarnessRelativePath> = declarations
        .registrations
        .iter()
        .filter(|row| row.emit_hash.is_some())
        .filter_map(|row| kind_facts.get(row.kind.as_str()))
        .filter_map(|facts| manifest_target_path(facts))
        .collect();
    let mut findings = Vec::new();
    for path in manifests {
        let Ok(raw) = bytes.read_to_string(&harness_root.join(&path)) else {
            continue;
        };
        for member in
            drifted_registration_entries(&path, &[], &raw, &kind_facts, &declarations.registrations)
        {
            let finding = crate::check::Diagnostic::from_clause(
                clause,
                &path as &str,
                format!(
                    "registration entry of member `{member}` in `{path}` does not match the lock's emit fingerprint — the entry was hand-edited; move the edit into the owning member's source and re-emit"
                ),
            );
            findings.push(MemberFinding { member, finding });
        }
    }
    findings
}

// ---------------------------------------------------------------------------
// the `locus-declared` clause's layout half — the second disk-vs-lock fact, over
// declaration rows rather than fingerprints
// ---------------------------------------------------------------------------

/// One discovered committed layout-kind member, as the gate found it on disk — the
/// address the lock is asked about and the path a finding names.
pub struct LayoutMemberSite {
    /// The member's own address — `<kind>:<name>` for a top-level member, the whole
    /// `<host-address>/<kind>/<key>` for a nested **file** child.
    pub member: String,
    /// The document's path, harness-relative, as the finding reports it. The type
    /// carries the form, so no reader re-spells it. This path joins nothing — the
    /// layout oracle keys [`member`](Self::member) addresses, not paths — so the type
    /// buys form at the field alone, where the file-locus twin's buys the join too
    /// ([`LocusMemberSite::source_path`]).
    pub source_path: HarnessRelativePath,
}

/// Every layout host address the lock records `emit` as having read — the
/// `[[declaration.layout_source]]` family alone, one row per committed layout member emit
/// lowered. Presence is the whole question: what the document *lowered into* is content,
/// and a member's declaration can never turn on whether its body had anything to give.
///
/// `None` when the family is present but malformed. The lock is tool-written, so a row the
/// SDK could not have emitted is corruption — refused loud by [`layout_sources_from_doc`],
/// the reader that owns it — and here an unreadable row must never be what *forges* a
/// finding, so the oracle declines rather than reading corruption as absence.
fn declared_member_addresses(doc: &DocumentMut) -> Option<BTreeSet<String>> {
    Some(
        layout_sources_from_doc(doc)
            .ok()?
            .into_iter()
            .map(|row| row.member)
            .collect(),
    )
}

/// The undeclared-member findings for the discovered committed layout documents
/// `sites` names — one per member the lock carries no [`LayoutSourceRow`] for.
///
/// A layout document is a *source*: `emit` projects nothing at its path and writes it no
/// rollup row, so its `layout_source` record is the lock's only evidence that emit read it
/// at all. A member the program never declared is still discovered and read for its field
/// slots, and then read for nothing else — its collections count zero, `explain` reports no
/// nested members, and every leaf address under it fails to resolve. This states the cause.
///
/// `clause` is the root member's own [`contract::Predicate::LocusDeclared`] clause
/// ([`crate::engine::root_clause`]), and it is every channel a finding carries: the
/// author's declared severity, the `label` the finding reports under, and the guidance
/// the gate teaches through. A layout host's locus is governed the same way a file
/// kind's is, so both halves report under the one label
/// [`undeclared_locus_members`] reads.
///
/// What is asked is that record's *presence*, never what the document lowered into: a
/// declared member of a field-regions-only layout, or one whose collection emptied, yields
/// no content row anywhere and must still read as declared.
#[must_use]
pub fn undeclared_layout_members_from_doc(
    doc: &DocumentMut,
    sites: &[LayoutMemberSite],
    clause: &contract::Clause,
) -> Vec<crate::check::Diagnostic> {
    undeclared_layout_member_findings_from_doc(doc, sites, clause)
        .into_iter()
        .map(|finding| finding.finding)
        .collect()
}

/// [`undeclared_layout_members_from_doc`]'s findings, each paired with its site's member.
#[must_use]
pub fn undeclared_layout_member_findings_from_doc(
    doc: &DocumentMut,
    sites: &[LayoutMemberSite],
    clause: &contract::Clause,
) -> Vec<MemberFinding> {
    let Some(declared) = declared_member_addresses(doc) else {
        return Vec::new();
    };
    sites
        .iter()
        .filter(|site| !declared.contains(&site.member))
        .map(|site| MemberFinding {
            member: site.member.clone(),
            finding: crate::check::Diagnostic::from_clause(
                clause,
                &*site.source_path,
                format!(
                    "layout document `{}` (member `{}`) is discovered but the lock declares no member for it — its body's members, prose, and leaf addresses are absent from every read, so its collections count zero and `explain` reports none; declare the member in the program and re-emit, or declare its kind `local` so `check` derives the rows at read time",
                    site.source_path, site.member
                ),
            ),
        })
        .collect()
}

// ---------------------------------------------------------------------------
// the same clause's file-locus half
// ---------------------------------------------------------------------------

/// One discovered committed member of a **file-content** kind at a governed locus, as
/// the gate found it on disk — the path the lock is asked about, the kind that governs
/// it, and whether the author may respell that kind's commitment.
pub struct LocusMemberSite {
    /// The governing kind's bare name, as the finding reports it.
    pub kind: String,
    /// The document's path, harness-relative, as the finding reports it — the key
    /// [`undeclared_locus_members`] looks up among the lock's emit-owned paths, in the
    /// one form those paths are spelled.
    pub source_path: HarnessRelativePath,
    /// Whether the governing kind is a lock-declared *custom* kind. A built-in's
    /// commitment cannot be respelled — no lock row relocates it off its embedded
    /// committed class, and `relocate`'s delta is edge-fields-only — so the `local`
    /// remedy is offered only where the author actually owns the kind's declaration.
    pub custom: bool,
    /// The absence gate the document sits behind, read off the disk the site was found
    /// on ([`crate::kind::CustomKind::absence_gate`]); [`None`] where its template carries none.
    /// The loader claim turns on it: a document whose gate is shut is never said to load.
    pub gate: Option<crate::kind::AbsenceGateState>,
}

/// The undeclared-member verdict over a represented harness's governed file loci: the
/// findings to report, plus how many fell to each kind.
///
/// Both come off one pass over one predicate: the count the `coverage.checked`
/// disclosure states apart is the same set the findings name, never a second
/// re-derivation of it.
pub struct UndeclaredLocusMembers {
    /// One finding per discovered document no provenance row names, under the
    /// `locus-declared` clause's own label and severity.
    pub findings: Vec<crate::check::Diagnostic>,
    /// How many undeclared members fell to each kind, keyed by bare kind name. A
    /// **disclosure**, not the clause's finding: the `coverage.checked` note states it
    /// whatever severity the clause declares, so dialing the clause changes a finding's
    /// weight and never the count the note prints.
    pub counts: BTreeMap<String, usize>,
}

/// The loader claim a finding about an undeclared document at a governed locus makes —
/// the one spelling `check`'s [`undeclared_locus_members`] and `temper guard`'s
/// pending-write message share. A built-in kind's ungated locus is Claude Code's own, so
/// the document loads; a custom kind's locus is the author's, and who reads it is not
/// temper's to assert. A gated document says which gate it sits behind and whether it is
/// open, and behind a shut gate it names the shutting document and is never said to load;
/// a built-in kind's gate, open or shut, also names that it is judged at the
/// instruction-files setting's documented default.
#[must_use]
pub fn locus_loader_claim(gate: Option<&crate::kind::AbsenceGateState>, custom: bool) -> String {
    use crate::kind::AbsenceGateState;
    match (gate, custom) {
        (Some(AbsenceGateState::Shut(closure)), false) => {
            format!(", and {}", closure.builtin_reason())
        }
        (Some(AbsenceGateState::Shut(closure)), true) => format!(", and {}", closure.reason()),
        (Some(AbsenceGateState::Open(scope)), false) => format!(
            ", yet its {} gate is open, so Claude Code loads it — the gate {}",
            scope.label(),
            crate::kind::DEFAULT_INSTRUCTION_FILES_ASSUMPTION
        ),
        (Some(AbsenceGateState::Open(scope)), true) => {
            format!(", and its {} gate is open", scope.label())
        }
        (None, false) => ", yet Claude Code loads it".to_string(),
        (None, true) => String::new(),
    }
}

/// The second answer an undeclared document at a governed locus names after declaring
/// the member — shared by `check`'s finding and `temper guard`'s pending-write message.
/// A built-in's locus is the harness's, so the author leaves a tree ungoverned by adding
/// an exclusion through the kind's relocation; a built-in's commitment is not the
/// author's to respell, so `local` would name a move that refuses. A custom kind's
/// locus is the author's own, so declaring it `local` is the answer there.
#[must_use]
pub fn locus_alternative_remedy(kind: &str, custom: bool) -> String {
    if custom {
        ", or declare its kind `local` so `check` derives its rows at read time".to_string()
    } else {
        format!(
            ", or leave its tree ungoverned by excluding it through the kind's relocation (`relocate({kind}, {{ exclude: [...] }})`)"
        )
    }
}

/// The undeclared-member findings for the discovered committed file documents
/// `sites` names — one per document the lock never fingerprints.
///
/// A file-content member's whole trace on the lock is its **projection provenance row**,
/// not the [`layout_source`](LayoutSourceRow) record a layout host reaches the lock
/// through — so this joins each site's path against the emit-owned constituency
/// ([`emit_owned_targets_from_doc`]): every provenance row's path, plus every manifest the
/// lock's registration rows render into, whether or not a member owns that file. Both sides of the join carry the canonical spelling, each at its
/// own type's door: row and site are alike [`HarnessRelativePath`], so the compare is a
/// set lookup with nothing left to re-spell.
///
/// A document at a represented kind's locus that no row names is the file-locus twin of
/// the layout stranger: `emit` will never maintain it — orphan classification iterates
/// *lock rows*, so a disk file with no row is never classified and no orphan-drift is
/// reported over it — and `guard` never bound it. Remedy named first is to declare the
/// member and re-emit.
///
/// The loader claim rides [`LocusMemberSite::custom`], the same discriminator the `local`
/// remedy does: a built-in kind's locus is Claude Code's own, so the finding says Claude
/// Code loads the document; a custom kind's locus is the author's, and who reads it is
/// not temper's to assert. A gated document ([`LocusMemberSite::gate`]) says which gate
/// it sits behind and whether it is open, and one whose gate is shut names the document
/// that shut it and is never said to load.
///
/// `clause` is the root member's own [`contract::Predicate::LocusDeclared`] clause, read
/// for all three channels exactly as [`undeclared_layout_members_from_doc`] reads it:
/// how loudly a stranger at a governed locus is treated is the author's to declare, and
/// the shipped root default binds it at `advisory`.
///
/// `declared` is the lock's [`emit_owned_paths_from_doc`], lifted once by the caller so a
/// run judging its sites in several calls walks the lock's rows once.
///
/// The caller gates this on the lock's *presence*: on an unrepresented harness every
/// discovered member is undeclared, and naming them all would be noise, not a finding.
#[must_use]
pub fn undeclared_locus_members(
    declared: &BTreeSet<HarnessRelativePath>,
    sites: &[LocusMemberSite],
    clause: &contract::Clause,
) -> UndeclaredLocusMembers {
    let mut verdict = UndeclaredLocusMembers {
        findings: Vec::new(),
        counts: BTreeMap::new(),
    };
    for site in sites {
        if declared.contains(&site.source_path) {
            continue;
        }
        *verdict.counts.entry(site.kind.clone()).or_default() += 1;
        let alternative = locus_alternative_remedy(&site.kind, site.custom);
        let loader_claim = locus_loader_claim(site.gate.as_ref(), site.custom);
        verdict.findings.push(crate::check::Diagnostic::from_clause(
            clause,
            &*site.source_path,
            format!(
                "document `{}` sits at the `{}` kind's governed locus but the lock declares no member for it — `emit` will never maintain it and `guard` never bound it{loader_claim}; declare the member in the program and re-emit{alternative}",
                site.source_path, site.kind
            ),
        ));
    }
    verdict
}

// ---------------------------------------------------------------------------
// prose source dependencies — the content a layout import or composed-prose include
// fingerprints (one shape, two families)
// ---------------------------------------------------------------------------

/// One prose source dependency the lock fingerprints — a layout region's `import` or a
/// composed-prose `include`, resolved and hashed at emit ([`resolve_source_dependency`]).
/// It rides the lock under its family's own `[[declaration.<family>]]` array, which the
/// reap/freshness readers (keyed on `name`/`emit_hash`) never see: a referenced target is
/// a *source* dependency, not an emit-owned projection, so it is fingerprinted for drift
/// yet never reaped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutImportRow {
    /// The referencing member's own `kind:name` address.
    pub member: String,
    /// The resolved target member's `kind:name` address, or empty when the reference
    /// resolves to a plain repository file that is not a member (a content dependency
    /// with no member edge).
    pub target: String,
    /// The target's on-disk path — the byte source the fingerprint hashes and drift
    /// re-hashes, in the form its type declares.
    pub source_path: HarnessRelativePath,
    /// The SHA-256 of the target's bytes at emit — a moved target re-hashes differently
    /// and surfaces as drift.
    pub import_hash: String,
}

/// The source-dependency families one emit pass derived, gathered for the lock write
/// ([`write_rollup`]). Named rather than positional: the fingerprinted families are the
/// same `LayoutImportRow` slice, so adjacent parameters would swap silently.
pub(crate) struct SourceDeps<'a> {
    /// The layout sources' `import` regions.
    pub(crate) layout_imports: &'a [LayoutImportRow],
    /// The composed prose's `include` targets.
    pub(crate) includes: &'a [LayoutImportRow],
    /// The members' declared inputs.
    pub(crate) inputs: &'a [LayoutImportRow],
    /// The local modules the program's run loaded, owned by the root member.
    pub(crate) modules: &'a [LayoutImportRow],
    /// The committed files members claim by path alone.
    pub(crate) claims: &'a [PathClaimRow],
}

/// One member's claim on a committed file by its path alone: the file joins the roster
/// through the member, and the lock records where it is and never its bytes, so an edit
/// to it moves nothing and only its absence is a finding. A member whose claim rests on
/// what the file says declares it as an input instead, which the lock fingerprints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathClaimRow {
    /// The claiming member's whole address.
    pub member: String,
    /// The claimed file's path, relative to the harness root.
    pub source_path: HarnessRelativePath,
}

/// The lock family path claims ride under.
const PATH_CLAIM_FAMILY: &str = "claim";

/// Write the path claims into a lock document's `[declaration]` table as
/// `[[declaration.claim]]`, in emit order; an empty set writes nothing.
fn write_path_claims(doc: &mut DocumentMut, rows: &[PathClaimRow]) {
    if rows.is_empty() {
        return;
    }
    let Some(table) = declaration_table_mut(doc) else {
        return;
    };
    let mut array = ArrayOfTables::new();
    for row in rows {
        let mut entry = Table::new();
        entry["member"] = value(row.member.clone());
        entry["source_path"] = value(String::from(row.source_path.clone()));
        array.push(entry);
    }
    table.insert(PATH_CLAIM_FAMILY, Item::ArrayOfTables(array));
}

/// Every path-claim row from an already-parsed lock document — the committed files that
/// joined the roster by a member's claim on their path.
///
/// # Errors
///
/// Returns a [`DriftError::LockRow`] if a present row is malformed.
pub fn path_claims_from_doc(doc: &DocumentMut) -> Result<Vec<PathClaimRow>, DriftError> {
    let Some(table) = doc.get(DECLARATION_TABLE).and_then(Item::as_table_like) else {
        return Ok(Vec::new());
    };
    Ok(family(table, PATH_CLAIM_FAMILY, |row| {
        Ok(PathClaimRow {
            member: req_str(row, "member")?,
            source_path: HarnessRelativePath::new(req_str(row, "source_path")?),
        })
    })?)
}

/// The `check` findings for path claims whose file has gone: one per claim, indicting the
/// claiming member under `clause`. A claim records no bytes, so presence is all it judges.
///
/// # Errors
///
/// Returns a [`DriftError`] if a present row is malformed or a claimed path's presence
/// cannot be read.
fn gone_path_claims_from_doc(
    doc: &DocumentMut,
    harness_root: &Path,
    clause: &contract::Clause,
) -> Result<Vec<MemberFinding>, DriftError> {
    let mut findings = Vec::new();
    for row in path_claims_from_doc(doc)? {
        let disk_path = harness_root.join(&row.source_path);
        let present = claimed_file_present(&disk_path).map_err(|source| DriftError::Read {
            path: disk_path,
            source,
        })?;
        if present {
            continue;
        }
        let message = format!(
            "claimed file `{}` (claimed by `{}`) is gone — restore it, or point the member's \
             claim at where it now is and re-emit",
            row.source_path, row.member
        );
        findings.push(MemberFinding {
            finding: crate::check::Diagnostic::from_clause(clause, &*row.source_path, message),
            member: row.member,
        });
    }
    Ok(findings)
}

/// The root lock key naming the engine version that wrote the file. Root-level, not a
/// `[declaration]` family: the stamp is a fact about the writer, not one of the program's
/// erased declarations, and the declaration table is held byte-exact against the embedded
/// built-in lock (`tests/it/builtin_lock_frozen.rs`).
pub(crate) const ENGINE_KEY: &str = "engine";

/// The root lock key the `[declaration]` family table rides under.
pub(crate) const DECLARATION_TABLE: &str = "declaration";

/// Every root key [`write_rollup`] writes outside its per-kind roll-up loop, each with
/// what the lock keeps there. A kind bearing one of these names would have its roll-up
/// array written at the same root key the stamp or the declaration table then overwrites
/// — the stamp erased, or a whole roll-up array lost, both silently — so a kind wearing
/// one is refused at the gate (`admissibility::reserved_kind_name_diagnostics`). Pinned
/// against the real writer, so a future root key joins the set by construction, carrying
/// the purpose the refusal names.
pub(crate) const RESERVED_LOCK_ROOT_KEYS: [(&str, &str); 2] = [
    (ENGINE_KEY, "the engine version that wrote the lock"),
    (DECLARATION_TABLE, "the program's declaration-row families"),
];

/// The lock family key layout imports fingerprint under.
const LAYOUT_IMPORT_FAMILY: &str = "layout_import";
/// The lock family key composed-prose includes fingerprint under.
const INCLUDE_FAMILY: &str = "include";
/// The lock family key declared inputs fingerprint under.
const INPUT_FAMILY: &str = "input";
/// The lock family key the program's loaded local modules fingerprint under.
const MODULE_FAMILY: &str = "module";

/// The remedy a moved layout-import or composed-prose include target reports: its bytes
/// were copied into the referencing projection, so re-emitting is the whole reconciliation.
const REEMIT_REMEDY: &str = "re-emit to reconcile";
/// The remedy a moved declared input reports. Nothing was copied, so re-emitting
/// alone would bless the new bytes without anyone re-checking the claim that rests on
/// them: temper never judges whether the claim still holds (invariant 8), it names the
/// place to look.
const INPUT_REMEDY: &str = "re-verify the member's claims against the input, then re-emit";

/// The lock document's `[declaration]` table, mutably — created when absent, so a lock
/// carrying nothing but an emit-derived family still round-trips. `None` only when the
/// key is already held by something that is not a table, which no lock writer produces.
fn declaration_table_mut(doc: &mut DocumentMut) -> Option<&mut Table> {
    doc.as_table_mut()
        .entry(DECLARATION_TABLE)
        .or_insert_with(|| Item::Table(Table::new()))
        .as_table_mut()
}

/// Write a source-dependency `family` into a lock document's `[declaration]` table as
/// `[[declaration.<family>]]` — one table per resolved reference, in emit order. Called
/// after [`Declarations::write_into`] so the `[declaration]` table already exists for a
/// program with any declaration at all; the table is created when absent so a
/// dependency-only lock still round-trips. An empty set writes nothing (an empty
/// `ArrayOfTables` vanishes on the round-trip, the same discipline every declaration
/// family keeps).
pub(crate) fn write_source_deps(doc: &mut DocumentMut, family: &str, rows: &[LayoutImportRow]) {
    if rows.is_empty() {
        return;
    }
    let Some(table) = declaration_table_mut(doc) else {
        return;
    };
    let mut array = ArrayOfTables::new();
    for row in rows {
        let mut entry = Table::new();
        entry["member"] = value(row.member.clone());
        if !row.target.is_empty() {
            entry["target"] = value(row.target.clone());
        }
        entry["source_path"] = value(String::from(row.source_path.clone()));
        entry["import_hash"] = value(row.import_hash.clone());
        array.push(entry);
    }
    table.insert(family, Item::ArrayOfTables(array));
}

/// Lift one source-dependency row off its `[[declaration.<family>]]` table — the
/// `member`/`source_path`/`import_hash` columns required, `target` optional.
fn source_dep_row(row: &Table) -> Result<LayoutImportRow, RowError> {
    Ok(LayoutImportRow {
        member: req_str(row, "member")?,
        target: opt_str(row, "target")?.unwrap_or_default(),
        source_path: HarnessRelativePath::new(req_str(row, "source_path")?),
        import_hash: req_str(row, "import_hash")?,
    })
}

/// Extract every source-dependency row under `family_key` from an already-parsed lock
/// document — the fingerprinted content dependencies emit wrote, read back for the drift
/// comparison and the reference-edge lift. A missing or malformed row is surfaced loud.
///
/// # Errors
///
/// Returns a [`DriftError::LockRow`] if a present dependency row is malformed.
pub(crate) fn source_deps_from_doc(
    doc: &DocumentMut,
    family_key: &str,
) -> Result<Vec<LayoutImportRow>, DriftError> {
    let Some(table) = doc.get(DECLARATION_TABLE).and_then(Item::as_table_like) else {
        return Ok(Vec::new());
    };
    Ok(family(table, family_key, source_dep_row)?)
}

/// Every source-dependency row a lock at `workspace_dir` carries under `family_key` — the
/// fingerprinted content dependencies emit wrote, read back for the drift comparison and
/// the reference-edge lift. A missing lock or an absent family yields none; a present
/// row missing a required column, or the wrong type in one, is surfaced loud.
///
/// Reads through the counted door ([`read_lock_document`]), so every face over it costs
/// the same count whatever the file's state; a caller already holding the parsed document
/// takes [`source_deps_from_doc`] instead of paying a second read.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock exists but cannot be read or parsed, or if a
/// present dependency row is malformed.
fn source_deps(workspace_dir: &Path, family_key: &str) -> miette::Result<Vec<LayoutImportRow>> {
    Ok(source_deps_from_doc(
        &read_lock_document(workspace_dir)?,
        family_key,
    )?)
}

/// Every layout-import row a lock at `workspace_dir` carries — the layout sources'
/// fingerprinted content dependencies, for the drift comparison and the import-edge lift.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock cannot be read/parsed or a present row is malformed.
pub fn layout_imports(workspace_dir: &Path) -> miette::Result<Vec<LayoutImportRow>> {
    source_deps(workspace_dir, LAYOUT_IMPORT_FAMILY)
}

/// Every layout-import row from an already-parsed lock document — the layout sources'
/// fingerprinted content dependencies, for the drift comparison and the import-edge lift.
///
/// # Errors
///
/// Returns a [`DriftError::LockRow`] if a present row is malformed.
pub fn layout_imports_from_doc(doc: &DocumentMut) -> Result<Vec<LayoutImportRow>, DriftError> {
    source_deps_from_doc(doc, LAYOUT_IMPORT_FAMILY)
}

/// Every composed-prose include row a lock at `workspace_dir` carries — the include
/// targets' fingerprinted content dependencies, for the drift comparison and the
/// include-edge lift (folded into the same `import`-locus edge set as a layout import).
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock cannot be read/parsed or a present row is malformed.
pub fn includes(workspace_dir: &Path) -> miette::Result<Vec<LayoutImportRow>> {
    source_deps(workspace_dir, INCLUDE_FAMILY)
}

/// Every composed-prose include row from an already-parsed lock document — the include
/// targets' fingerprinted content dependencies, for the drift comparison and the
/// include-edge lift (folded into the same `import`-locus edge set as a layout import).
///
/// # Errors
///
/// Returns a [`DriftError::LockRow`] if a present row is malformed.
pub fn includes_from_doc(doc: &DocumentMut) -> Result<Vec<LayoutImportRow>, DriftError> {
    source_deps_from_doc(doc, INCLUDE_FAMILY)
}

/// Every declared-input row a lock at `workspace_dir` carries — the files the members'
/// claims rest on, fingerprinted for the drift comparison alone: an input's target need
/// not be a member, so no edge lift reads this family.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock cannot be read/parsed or a present row is malformed.
pub fn inputs(workspace_dir: &Path) -> miette::Result<Vec<LayoutImportRow>> {
    source_deps(workspace_dir, INPUT_FAMILY)
}

/// Every declared-input row from an already-parsed lock document — the committed files
/// the members' claims rest on, each one a file that has joined the roster through the
/// member declaring it (`coverage_note`'s claim on a `.claude/` entry reads these).
///
/// # Errors
///
/// Returns a [`DriftError::LockRow`] if a present row is malformed.
pub fn inputs_from_doc(doc: &DocumentMut) -> Result<Vec<LayoutImportRow>, DriftError> {
    source_deps_from_doc(doc, INPUT_FAMILY)
}

// ---------------------------------------------------------------------------
// layout prose regions — what a verbatim prose region captured
// ---------------------------------------------------------------------------

/// One **verbatim prose region**'s captured span, keyed by the layout host whose document
/// it was read off — the row that keeps a prose region from being read and dropped
/// (invariant 6: no lowering represents less than it was given).
///
/// A prose region is the one layout primitive with no authored identity of its own: it
/// declares no `slot` and no `key`, so the region's position in the declared layout is
/// what names it — and position is exactly what an author needs, because the document's
/// preamble binds to the *first unimported* prose region wherever it is declared, a
/// non-first position included. A region resolving from an `import` carries no span here:
/// its content is the target file's, fingerprinted under the `layout_import` family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutProseRow {
    /// The layout host's own `kind:name` address — the document the span was read off.
    pub member: String,
    /// The capturing region's 0-based position among the layout's declared regions.
    pub region_index: usize,
    /// The span the region captured, verbatim as the reader trimmed it.
    pub prose: String,
}

/// The lock family a layout document's captured prose regions ride under.
const LAYOUT_PROSE_FAMILY: &str = "layout_prose";

/// Write the captured prose regions into a lock document's `[declaration]` table as
/// `[[declaration.layout_prose]]`, in emit order — the same discipline
/// [`write_source_deps`] keeps, an empty set writing nothing so a layout-less program's
/// lock stays byte-identical.
fn write_layout_prose(doc: &mut DocumentMut, rows: &[LayoutProseRow]) {
    if rows.is_empty() {
        return;
    }
    let Some(table) = declaration_table_mut(doc) else {
        return;
    };
    let mut array = ArrayOfTables::new();
    for row in rows {
        let mut entry = Table::new();
        entry["member"] = value(row.member.clone());
        entry["region_index"] = value(i64::try_from(row.region_index).unwrap_or(i64::MAX));
        entry["prose"] = value(row.prose.clone());
        array.push(entry);
    }
    table.insert(LAYOUT_PROSE_FAMILY, Item::ArrayOfTables(array));
}

/// Lift one captured-prose row off its `[[declaration.layout_prose]]` table — every
/// column required, the row carrying no optional facet.
fn layout_prose_row(row: &Table) -> Result<LayoutProseRow, RowError> {
    Ok(LayoutProseRow {
        member: req_str(row, "member")?,
        region_index: req_usize(row, "region_index")?,
        prose: req_str(row, "prose")?,
    })
}

/// Every captured-prose row from an already-parsed lock document — what each layout
/// document's verbatim prose regions took, for the read verbs that narrate them.
///
/// # Errors
///
/// Returns a [`DriftError::LockRow`] if a present row is malformed.
pub fn layout_prose_from_doc(doc: &DocumentMut) -> Result<Vec<LayoutProseRow>, DriftError> {
    let Some(table) = doc.get(DECLARATION_TABLE).and_then(Item::as_table_like) else {
        return Ok(Vec::new());
    };
    Ok(family(table, LAYOUT_PROSE_FAMILY, layout_prose_row)?)
}

/// Every captured-prose row a lock at `workspace_dir` carries. A missing lock or an absent
/// family yields none; a present malformed row is surfaced loud.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock exists but cannot be read or parsed, or if a
/// present row is malformed.
pub fn layout_prose(workspace_dir: &Path) -> miette::Result<Vec<LayoutProseRow>> {
    Ok(layout_prose_from_doc(&read_lock_document(workspace_dir)?)?)
}

// ---------------------------------------------------------------------------
// layout sources — the lock's record that emit read a layout document
// ---------------------------------------------------------------------------

/// One committed layout member `emit` lowered — the lock's record that emit *read* the
/// document, independent of whatever the document had to give.
///
/// A layout host's document is a source, so emit projects nothing at its path and writes
/// it no `[[<kind>]]` rollup row. Without this row the host's whole trace on the lock
/// would be the content families its document lowered into, and a member whose document
/// yields none of them — a layout of field regions alone, an emptied collection — would be
/// indistinguishable from one emit never saw. This row is the presence fact
/// [`undeclared_layout_members_from_doc`] asks about, so that oracle never has to read
/// content to answer a question about declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutSourceRow {
    /// The layout host's own `kind:name` address.
    pub member: String,
    /// The document's path, in the form its type declares.
    pub source_path: HarnessRelativePath,
}

/// The lock family a committed layout member's source record rides under.
const LAYOUT_SOURCE_FAMILY: &str = "layout_source";

/// Write the layout-source records into a lock document's `[declaration]` table as
/// `[[declaration.layout_source]]`, in emit order — the same discipline
/// [`write_layout_prose`] keeps, an empty set writing nothing so a layout-less program's
/// lock stays byte-identical.
fn write_layout_sources(doc: &mut DocumentMut, rows: &[LayoutSourceRow]) {
    if rows.is_empty() {
        return;
    }
    let Some(table) = declaration_table_mut(doc) else {
        return;
    };
    let mut array = ArrayOfTables::new();
    for row in rows {
        let mut entry = Table::new();
        entry["member"] = value(row.member.clone());
        entry["source_path"] = value(String::from(row.source_path.clone()));
        array.push(entry);
    }
    table.insert(LAYOUT_SOURCE_FAMILY, Item::ArrayOfTables(array));
}

/// Lift one layout-source row off its `[[declaration.layout_source]]` table — both
/// columns required, the row carrying no optional facet.
fn layout_source_row(row: &Table) -> Result<LayoutSourceRow, RowError> {
    Ok(LayoutSourceRow {
        member: req_str(row, "member")?,
        source_path: HarnessRelativePath::new(req_str(row, "source_path")?),
    })
}

/// Every layout-source row from an already-parsed lock document — the committed layout
/// members emit lowered this lock's pass.
///
/// # Errors
///
/// Returns a [`DriftError::LockRow`] if a present row is malformed.
fn layout_sources_from_doc(doc: &DocumentMut) -> Result<Vec<LayoutSourceRow>, DriftError> {
    let Some(table) = doc.get(DECLARATION_TABLE).and_then(Item::as_table_like) else {
        return Ok(Vec::new());
    };
    Ok(family(table, LAYOUT_SOURCE_FAMILY, layout_source_row)?)
}

/// Every layout-source row a lock at `workspace_dir` carries. A missing lock or an absent
/// family yields none; a present malformed row is surfaced loud.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock exists but cannot be read or parsed, or if a
/// present row is malformed.
pub fn layout_sources(workspace_dir: &Path) -> miette::Result<Vec<LayoutSourceRow>> {
    Ok(layout_sources_from_doc(&read_lock_document(
        workspace_dir,
    )?)?)
}

/// The drift findings for source dependencies under `family` from an already-parsed
/// document: a fingerprinted target whose bytes no longer match the lock's `import_hash` —
/// the target moved and `emit` has not re-run — or one no longer readable, the dependency
/// gone. One finding per drifted dependency, its target described as a `noun` and closed
/// by its family's `remedy`: what a copied-in target asks of the author is not what a
/// claim's declared input asks, and the finding names the remedy, never the tool's
/// judgement of whether the claim still holds.
///
/// `clause` is the root member's own [`contract::Predicate::Fresh`] clause, read for all
/// three channels exactly as [`config_stale_from_doc`] reads it: a source dependency's
/// fingerprint and a projection's are the same freshness fact over the same lock, so one
/// clause declares how loudly both are treated.
///
/// # Errors
///
/// Returns a [`DriftError`] if a present row is malformed.
pub fn source_dep_stale_from_doc(
    doc: &DocumentMut,
    harness_root: &Path,
    family: &str,
    noun: &str,
    remedy: &str,
    clause: &contract::Clause,
) -> Result<Vec<crate::check::Diagnostic>, DriftError> {
    Ok(
        source_dep_stale_members_from_doc(doc, harness_root, family, noun, remedy, clause)?
            .into_iter()
            .map(|finding| finding.finding)
            .collect(),
    )
}

/// [`source_dep_stale_from_doc`]'s findings, each paired with the member the row records
/// as referencing the dependency.
fn source_dep_stale_members_from_doc(
    doc: &DocumentMut,
    harness_root: &Path,
    family: &str,
    noun: &str,
    remedy: &str,
    clause: &contract::Clause,
) -> Result<Vec<MemberFinding>, DriftError> {
    let mut findings = Vec::new();
    for row in source_deps_from_doc(doc, family)? {
        let message = match crate::bytes::open(harness_root.join(&row.source_path)) {
            Ok(bytes) if sha256_hex(&canonicalize_eol(&bytes)) == row.import_hash => continue,
            Ok(_) => format!(
                "{noun} target `{}` (referenced by `{}`) no longer matches the lock's fingerprint — the target changed and `emit` has not run; {remedy}",
                row.source_path, row.member
            ),
            Err(_) => format!(
                "{noun} target `{}` (referenced by `{}`) is no longer readable — the fingerprinted dependency moved or was removed; {remedy}",
                row.source_path, row.member
            ),
        };
        findings.push(MemberFinding {
            finding: crate::check::Diagnostic::from_clause(clause, &*row.source_path, message),
            member: row.member,
        });
    }
    Ok(findings)
}

/// Every source-dependency drift finding over an already-parsed lock — fingerprinted
/// layout imports, prose includes, declared inputs and program modules, then path claims
/// whose file has gone — each paired with the member its row records as the referencer.
///
/// # Errors
///
/// Returns a [`DriftError`] if a present row in any family is malformed, or a claimed
/// path's presence cannot be read.
pub fn source_dependency_stale_members_from_doc(
    doc: &DocumentMut,
    harness_root: &Path,
    clause: &contract::Clause,
) -> Result<Vec<MemberFinding>, DriftError> {
    let mut findings = Vec::new();
    for (family, noun, remedy) in [
        (LAYOUT_IMPORT_FAMILY, "layout import", REEMIT_REMEDY),
        (INCLUDE_FAMILY, "prose include", REEMIT_REMEDY),
        (INPUT_FAMILY, "declared input", INPUT_REMEDY),
        (MODULE_FAMILY, "program module", REEMIT_REMEDY),
    ] {
        findings.extend(source_dep_stale_members_from_doc(
            doc,
            harness_root,
            family,
            noun,
            remedy,
            clause,
        )?);
    }
    findings.extend(gone_path_claims_from_doc(doc, harness_root, clause)?);
    Ok(findings)
}

/// The drift findings for a workspace's source dependencies under `family`: a
/// fingerprinted target whose bytes no longer match the lock's `import_hash` — the target
/// moved and `emit` has not re-run — or one no longer readable, the dependency gone. One
/// finding per drifted dependency, its target described as a `noun`, at the `clause`'s
/// declared severity and under its label ([`source_dep_stale_from_doc`]).
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock cannot be read/parsed or a present row is malformed.
fn source_dep_stale(
    workspace_dir: &Path,
    family: &str,
    noun: &str,
    remedy: &str,
    clause: &contract::Clause,
) -> miette::Result<Vec<crate::check::Diagnostic>> {
    Ok(source_dep_stale_from_doc(
        &read_lock_document(workspace_dir)?,
        &harness_root_of(workspace_dir),
        family,
        noun,
        remedy,
        clause,
    )?)
}

/// The drift findings for a workspace's layout imports — a moved or unreadable import
/// target, reported under `clause`'s label at `clause`'s declared severity.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock cannot be read/parsed or a present row is malformed.
pub fn layout_import_stale(
    workspace_dir: &Path,
    clause: &contract::Clause,
) -> miette::Result<Vec<crate::check::Diagnostic>> {
    source_dep_stale(
        workspace_dir,
        LAYOUT_IMPORT_FAMILY,
        "layout import",
        REEMIT_REMEDY,
        clause,
    )
}

/// The drift findings for layout imports from an already-parsed lock document — a moved
/// or unreadable import target, reported under `clause`'s label at `clause`'s declared
/// severity.
///
/// # Errors
///
/// Returns a [`DriftError`] if a present row is malformed.
pub fn layout_import_stale_from_doc(
    doc: &DocumentMut,
    harness_root: &Path,
    clause: &contract::Clause,
) -> Result<Vec<crate::check::Diagnostic>, DriftError> {
    source_dep_stale_from_doc(
        doc,
        harness_root,
        LAYOUT_IMPORT_FAMILY,
        "layout import",
        REEMIT_REMEDY,
        clause,
    )
}

/// The drift findings for a workspace's composed-prose includes — a moved or unreadable
/// include target, reported under `clause`'s label at `clause`'s declared severity.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock cannot be read/parsed or a present row is malformed.
pub fn include_stale(
    workspace_dir: &Path,
    clause: &contract::Clause,
) -> miette::Result<Vec<crate::check::Diagnostic>> {
    source_dep_stale(
        workspace_dir,
        INCLUDE_FAMILY,
        "prose include",
        REEMIT_REMEDY,
        clause,
    )
}

/// The drift findings for composed-prose includes from an already-parsed lock document —
/// a moved or unreadable include target, reported under `clause`'s label at `clause`'s
/// declared severity.
///
/// # Errors
///
/// Returns a [`DriftError`] if a present row is malformed.
pub fn include_stale_from_doc(
    doc: &DocumentMut,
    harness_root: &Path,
    clause: &contract::Clause,
) -> Result<Vec<crate::check::Diagnostic>, DriftError> {
    source_dep_stale_from_doc(
        doc,
        harness_root,
        INCLUDE_FAMILY,
        "prose include",
        REEMIT_REMEDY,
        clause,
    )
}

/// The drift findings for a workspace's declared inputs — an input whose bytes moved or
/// went unreadable, reported under `clause`'s label at `clause`'s declared severity. Its
/// remedy is its own — re-verify, then re-emit: no byte of the input was ever copied
/// anywhere, so re-emitting alone would re-baseline a claim nobody re-read.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock cannot be read/parsed or a present row is malformed.
pub fn input_stale(
    workspace_dir: &Path,
    clause: &contract::Clause,
) -> miette::Result<Vec<crate::check::Diagnostic>> {
    source_dep_stale(
        workspace_dir,
        INPUT_FAMILY,
        "declared input",
        INPUT_REMEDY,
        clause,
    )
}

/// The drift findings for declared inputs from an already-parsed lock document — a moved
/// or unreadable input, reported under `clause`'s label at `clause`'s declared severity
/// with the re-verify-then-re-emit remedy ([`input_stale`]).
///
/// # Errors
///
/// Returns a [`DriftError`] if a present row is malformed.
pub fn input_stale_from_doc(
    doc: &DocumentMut,
    harness_root: &Path,
    clause: &contract::Clause,
) -> Result<Vec<crate::check::Diagnostic>, DriftError> {
    source_dep_stale_from_doc(
        doc,
        harness_root,
        INPUT_FAMILY,
        "declared input",
        INPUT_REMEDY,
        clause,
    )
}

/// The drift findings for the program's loaded modules from an already-parsed lock
/// document — a module whose bytes moved or went unreadable, reported under `clause`'s
/// label at `clause`'s declared severity with the re-emit remedy: the program is a
/// function of its modules, so re-running it is the whole reconciliation.
///
/// # Errors
///
/// Returns a [`DriftError::LockRow`] if a present row is malformed.
pub fn module_stale_from_doc(
    doc: &DocumentMut,
    harness_root: &Path,
    clause: &contract::Clause,
) -> Result<Vec<crate::check::Diagnostic>, DriftError> {
    source_dep_stale_from_doc(
        doc,
        harness_root,
        MODULE_FAMILY,
        "program module",
        REEMIT_REMEDY,
        clause,
    )
}

// ---------------------------------------------------------------------------
// emit-owned paths — the lock-grounded basis for `install`'s guard/note/modeline
// placements
// ---------------------------------------------------------------------------

/// One member the lock declares **emit-owned** — a real projection, not a lifted
/// member's own authored file.
pub struct EmitOwnedEntry {
    /// The member's kind (bare name — `"skill"`, `"rule"`, `"memory"`).
    pub kind: String,
    /// The member's name.
    pub name: String,
    /// The projected artifact's path. A consumer reaching disk joins it onto the root it
    /// was aimed at; the guard compares it for equality against a `file_path` relativized
    /// against that same root (`install::matched_projection`).
    pub path: HarnessRelativePath,
}

/// Every path a lock at `workspace_dir` declares **emit-owned** — the constituency
/// `install`'s guard/note/modeline placements bind to, replacing the raw discovery
/// walk they once targeted. Every row the lock carries is emit-owned — whole
/// conversion means there is no other kind of row.
/// A missing or malformed lock yields no targets — the same "no lock, nothing to
/// bind" absence [`config_stale`] treats identically.
///
/// The one-read wrapper over [`emit_owned_targets_from_doc`]: it opens the lock once
/// and answers both halves off that document. A caller already holding the parsed lock
/// takes the `_from_doc` face instead of paying a read at all.
#[must_use]
pub fn emit_owned_targets(workspace_dir: &Path) -> Vec<EmitOwnedEntry> {
    // A lock that exists but will not parse is tolerated as empty — "no lock, nothing
    // to bind", as documented above.
    emit_owned_targets_from_doc(&read_lock_document(workspace_dir).unwrap_or_default())
}

/// The harness-relative paths of the lock's emit-owned constituency
/// ([`emit_owned_targets_from_doc`]), as the set a locus join looks paths up in.
#[must_use]
pub fn emit_owned_paths_from_doc(doc: &DocumentMut) -> BTreeSet<HarnessRelativePath> {
    emit_owned_targets_from_doc(doc)
        .into_iter()
        .map(|target| target.path)
        .collect()
}

/// Every emit-owned path an already-parsed lock declares ([`emit_owned_targets`]) — its
/// member rows' own projections, plus every **represented manifest** its registration rows
/// key inside: a manifest is a file [`emit`] regenerates whole, so the path is emit-owned
/// once anything registers in it, whether or not a container member gives it a row.
#[must_use]
pub fn emit_owned_targets_from_doc(doc: &DocumentMut) -> Vec<EmitOwnedEntry> {
    let rows = walk_lock_rows_from_doc(doc);
    let mut targets: Vec<EmitOwnedEntry> = rows
        .into_iter()
        .filter_map(|raw| {
            let (Some(name), Some(source_path)) = (raw.name, raw.source_path) else {
                return None;
            };
            Some(EmitOwnedEntry {
                kind: raw.kind,
                name,
                path: source_path,
            })
        })
        .collect();

    // The manifests this lock's registration rows compose into. Which path a row's
    // manifest names is the kind facts' answer, resolved through the same
    // `manifest_path_for`/`manifest_target_path` pair `emit` derives its own
    // represented-manifest set with — so every registration channel the program declares
    // is in the constituency, and no filename or kind name is spelled here.
    // A declaration family that will not lift leaves the member rows alone, the same
    // "no lock, nothing to bind" tolerance the read above takes.
    let Ok(declarations) = declarations_from_doc(doc) else {
        return targets;
    };
    let facts = kind_facts_over_floor(&declarations.kinds);
    let kind_facts: BTreeMap<&str, &KindFactRow> =
        facts.iter().map(|row| (row.name.as_str(), row)).collect();
    // Extended as the loop pushes: a container member's own row already owns its
    // manifest's path under its own identity, and a second entry for a path already
    // collected would double the path's `install` placement and let the synthetic label
    // outrank the member's real name in a path-keyed index.
    let mut collected: BTreeSet<HarnessRelativePath> =
        targets.iter().map(|target| target.path.clone()).collect();
    for registration in &declarations.registrations {
        let Some(manifest_path) = manifest_path_for(&registration.manifest, &kind_facts) else {
            continue;
        };
        if !collected.insert(manifest_path.clone()) {
            continue;
        }
        let (kind, name) = manifest_owner_label(&manifest_path, &kind_facts);
        targets.push(EmitOwnedEntry {
            kind,
            name,
            path: manifest_path,
        });
    }

    targets
}

// ---------------------------------------------------------------------------
// declaration rows — the program's erased declarations
// ---------------------------------------------------------------------------

/// The lock's **declaration-row family** — the composed program's erased declarations,
/// beside the per-member provenance and emit-fingerprint rows, one sub-family per field.
///
/// Written into the lock by [`emit`] off the SDK's own payload ([`Declarations::write_into`])
/// and read back here ([`read_declarations`]) for the gate's one disk-vs-lock comparison.
/// Each family's columns are owned scalars (or small owned collections for a set-scope
/// facet) so the read and write sides are the same shape: the lock is the vocabulary,
/// not a typed IR. `#[derive(Deserialize)]` doubles this shape as the SDK payload's own
/// wire format — the same rows, whether they arrive off disk or off the seam's JSON pipe.
///
/// Not `Eq`: its [`ClauseRow`]s may carry `f64` `range` bounds.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, ts_rs::TS)]
pub struct Declarations {
    /// The kind facts — one per kind in the program.
    pub kinds: Vec<KindFactRow>,
    /// The clauses of every kind's effective contract.
    pub clauses: Vec<ClauseRow>,
    /// The named requirements the assembly declares.
    pub requirements: Vec<RequirementRow>,
    /// The assembly-scope facts — the root member's declared enforcement `mode`, the
    /// declared-contract markers, edges.
    pub assembly: Vec<AssemblyFactRow>,
    /// The member→requirement fill edges — every imported member's `satisfies` keys,
    /// so the roster/coverage
    /// tiers ride the lock rather than re-importing the harness.
    pub satisfies: Vec<SatisfiesRow>,
    /// The authored `n` mention edges — every member's already-resolved prose
    /// mentions, so the reference graph carries them alongside every other declared
    /// edge locus.
    pub mentions: Vec<MentionRow>,
    /// The runner→tool edges — each member that runs a `tool` naming it, declared on the
    /// lock because the runner's projection (a settings handler entry) carries no key the
    /// edge could ride. `check` folds each onto its runner's [`RUNS_FIELD`], where the
    /// runner kind's `edge` fact resolves it like any other declared edge.
    #[serde(default)]
    pub runs: Vec<RunsRow>,
    /// The composed-prose includes — a seam-inbound family only: `emit` resolves each
    /// against disk, splices the target's bytes into the host's projection, and lowers
    /// it to a fingerprinted `include` source dependency (never written back into this
    /// declaration table, so a lock round-trip reads it empty).
    #[serde(default)]
    pub includes: Vec<IncludeRow>,
    /// The members' declared inputs — the files their claims rest on. Seam-inbound
    /// like `includes`: `emit` resolves and fingerprints each as an `input` source
    /// dependency without moving a byte into any projection, so a lock round-trip reads
    /// this family empty.
    #[serde(default)]
    pub inputs: Vec<InputRow>,
    /// The members' path claims — files a member claims by path alone, an invariant
    /// check's file among them. Seam-inbound like `inputs`: `emit` resolves each into the
    /// lock's `claim` family ([`PathClaimRow`]), so a lock round-trip reads this empty.
    #[serde(default)]
    pub path_claims: Vec<ClaimRow>,
    /// The real, absolute path of every local module the program's own run loaded — any
    /// `file:` module whose real path sits under no `node_modules` directory, since an
    /// installed package is its package lockfile's to pin. Seam-inbound like `inputs`:
    /// `emit` fingerprints each as a `module` source dependency owned by the root member,
    /// so a lock round-trip reads this family empty.
    #[serde(default)]
    pub modules: Vec<String>,
    /// The program's declared typecheck ([`TypecheckRow`]). Off the payload its project is
    /// the SDK-resolved absolute path; `emit` writes it into the lock as the single
    /// `[declaration.typecheck]` row with the project harness-relative, and the next
    /// `emit_program` runs that locked row before it runs the program at all.
    #[serde(default)]
    pub typecheck: Option<TypecheckRow>,
    /// The host members' declared embedded-member facts — captured as declaration
    /// rows rather than a second copy the engine reads back off the rendered fence.
    pub nested_members: Vec<NestedMemberRow>,
    /// The fields-only registration members the SDK erased for the manifest write face —
    /// seam-inbound carrying their folded fields, so `emit` routes each host manifest whole
    /// through the canonical write face. The lock's `registration` family records only each
    /// member's identity and collection address; the fields live in the projected manifest
    /// artifact, never a second copy read back, so a lock round-trip reads them
    /// fieldless.
    #[serde(default)]
    pub registrations: Vec<RegistrationRow>,
    /// The harness-level settings residue — seam-inbound opaque `settings.json` keys with
    /// no member home, folded into their manifest's residue at emit. Like `includes`, never
    /// written into this declaration table, so a lock round-trip reads none.
    #[serde(default)]
    pub settings: Vec<SettingsRow>,
    /// The playbook areas a guard or precondition attachment binds — what `temper guard`
    /// reads an edit's path against, recorded on the lock so the guard needs no program to run.
    #[serde(default)]
    pub areas: Vec<AreaRow>,
    /// The declared patterns — each unit a pattern constructor emitted, with the members it
    /// produced — so `explain` narrates a pattern without running the program.
    #[serde(default)]
    pub patterns: Vec<PatternRow>,
    /// The authored source that declares each member — off the payload an absolute path;
    /// `emit` writes it into the lock harness-relative, so `explain` names a member's
    /// declaring module without running the program.
    #[serde(default)]
    pub member_sources: Vec<MemberSourceRow>,
}

/// One kind's declaration row — its identity and declared runtime facts.
/// The optional facts are omitted from the lock when the kind declares none, so the row
/// round-trips to exactly what was written.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct KindFactRow {
    /// The bare kind name.
    pub name: String,
    /// The declared provider authority, when the kind qualifies by one.
    #[serde(default)]
    pub provider: Option<String>,
    /// The **base** kind's bare name, for a subkind: it keeps the base's facts and governs
    /// a locus within the base's, whose documents there are its members alone. Absent for
    /// every other kind — a relocation keeps its base's name, so it names none.
    #[serde(default)]
    pub base: Option<String>,
    /// The `at` locus root directory. Absent together with
    /// [`locus_glob`](KindFactRow::locus_glob) for a **nested file** kind: its members'
    /// paths compose from their host's unit and the host template's pattern, so it governs
    /// no glob of its own and two kinds still never share one.
    #[serde(default)]
    pub locus_root: Option<String>,
    /// The `at` locus **templates** under [`locus_root`](KindFactRow::locus_root) —
    /// one or more, a document at any of them governed by the kind; empty for a nested
    /// file kind (see [`locus_root`](KindFactRow::locus_root)). Written as an array;
    /// a bare string reads as the one template it means, the spelling a lock written
    /// before a locus took several carries.
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub locus_glob: Vec<String>,
    /// The file locus's declared **commitment class** label — `local` for a per-machine,
    /// uncommitted locus: the kind is declared and reviewed, its members' documents are
    /// not. Absent for the committed class every
    /// shipped kind takes, so an ordinary row stays byte-identical — the same tolerant
    /// round-trip the rest of the optional facts take.
    ///
    /// A local member's rows never enter the lock, so this column is the *whole* of a
    /// local kind's residue here: the row declares the kind, and the documents it governs
    /// derive at read time under it.
    #[serde(default)]
    pub commitment: Option<String>,
    /// The file locus's declared **excluded** paths — harness-relative, starless, each a
    /// path the locus template would otherwise govern, left ungoverned. Empty for a
    /// locus excluding nothing, the tolerant round-trip
    /// [`registration`](KindFactRow::registration) takes.
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub exclude: Vec<String>,
    /// The file locus's **absence gates** — each names one of the row's templates and the
    /// documents whose presence, in a governed document's own directory or any directory
    /// above it, closes that document's channels. Empty for a locus gating nothing, so
    /// an ordinary row stays byte-identical.
    #[serde(default)]
    #[ts(as = "Option<Vec<AbsenceGateRow>>", optional)]
    pub absence_gate: Vec<AbsenceGateRow>,
    /// The source malformations the kind's reader forgives, as wire labels
    /// (`malformed-yaml`). Empty for a kind forgiving none, the tolerant round-trip
    /// [`registration`](KindFactRow::registration) takes.
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub leniency: Vec<String>,
    /// The declared projection format label, when declared.
    #[serde(default)]
    pub format: Option<String>,
    /// The declared unit-shape label, when declared.
    #[serde(default)]
    pub unit_shape: Option<String>,
    /// The declared registration channel set's wire labels, in declaration order.
    /// Empty for a kind that declares none, the same tolerant round-trip
    /// [`templates`](KindFactRow::templates) takes.
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub registration: Vec<String>,
    /// The kind's declared nesting templates — one [`TemplateRow`] per inner layer of
    /// nested members it hosts. Empty for
    /// a kind that nests nothing, the tolerant round-trip a lockless/template-less
    /// kind takes.
    #[serde(default)]
    #[ts(as = "Option<Vec<TemplateRow>>", optional)]
    pub templates: Vec<TemplateRow>,
    /// The declared content: absent for a `file`-content kind (the default the whole
    /// built-in set takes, so those rows stay byte-identical), a [`LayoutRow`] for a
    /// kind whose body is a declared layout over its heading tree.
    #[serde(default)]
    pub content: Option<LayoutRow>,
    /// The **fields-only** body-shape marker — `fields` for a no-body-slot kind (a hook,
    /// an MCP server); absent for a body-bearing kind, whose body is `file` or a `content`
    /// layout. The tolerant `#[serde(default)]` round-trip the rest of the optional facts
    /// take, so a body-bearing kind's row stays byte-identical.
    #[serde(default)]
    pub shape: Option<String>,
    /// The kind's **leaf set** — the leaf names a member of it carries, derived at emit
    /// from the member value type the SDK knows, never authored twice.
    /// Empty for a kind whose declaration carries none, the same tolerant round-trip
    /// [`registration`](KindFactRow::registration) takes, so a committed lock written
    /// before the column existed re-reads byte-identically.
    ///
    /// The declaration a read verb renders where the surface holds no member yet: the
    /// type is the declaration, so a present set outranks the union of what members
    /// carry today.
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub leaves: Vec<String>,
    /// The declared **collection address** — for a registration member surfacing inside a
    /// host manifest, which manifest and which key path it keys at. Absent for a
    /// file-locus kind, so an ordinary row stays byte-identical.
    #[serde(default)]
    pub collection_address: Option<CollectionAddressRow>,
    /// Advisory authoring counsel for the kind as a whole, carrying no predicate or
    /// severity; it rides the kind's guidance rule over its locus.
    #[serde(default)]
    pub guidance: Option<String>,
    /// External-fact source backing the guidance — a doc URL plus retrieved date.
    #[serde(default)]
    pub cite: Option<String>,
    /// Advisory counsel per field, keyed by field name — the kind's fields' counsel beside
    /// its own [`guidance`](KindFactRow::guidance). Empty for a kind counselling no field.
    #[serde(default)]
    #[ts(as = "Option<BTreeMap<String, String>>", optional)]
    pub field_guidance: BTreeMap<String, String>,
    /// The **claim resolutions** this kind's locus cedes — each overlap where a more
    /// specific claim holds the document: a subkind's locus, a directory host's unit
    /// subtree its any-depth reach enters. Engine-derived at emit from the whole kind set
    /// ([`compose::resolved_kind_rows`]) and recorded here so placement reads the answer
    /// rather than re-deriving it; a row the program supplies is overwritten. Empty for a
    /// kind ceding nothing, so its row stays byte-identical.
    #[serde(default)]
    #[ts(as = "Option<Vec<CedeRow>>", optional)]
    pub ceded: Vec<CedeRow>,
}

/// One template's **absence gate** on a [`KindFactRow`]: a document at `template` opens
/// its channels only where none of `absent` — paths relative to a directory — sits in
/// its own directory or any directory above it, up to the harness root.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct AbsenceGateRow {
    /// The gated template, spelled exactly as one of the row's `locus_glob` entries.
    pub template: String,
    /// The documents whose presence at or above closes the gate (`CLAUDE.md`,
    /// `.claude/CLAUDE.md`).
    pub absent: Vec<String>,
}

/// One recorded **claim resolution** on a [`KindFactRow`]: the locus `pattern` the row's
/// kind cedes and the kind it cedes `to`, whose claim holds every document there.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct CedeRow {
    /// The kind holding the ceded documents — a subkind, or a directory-unit host.
    pub to: String,
    /// The ceded locus pattern ([`crate::kind::locus_pattern`] spelling, harness-relative).
    pub pattern: String,
}

/// A kind's declared **nesting template** row — one inner layer of nested members the
/// kind hosts: the child kind, plus the `path` pattern (relative to the parent's unit)
/// when that layer's children are files (`model/representation.md`, "kind"). The child
/// kind alone means an embedded layer: the children live in the host's own body, so no
/// path addresses them.
///
/// A declared template is the kind's own nesting *fact*, never a resolution rule: a
/// host's actual embedded members are resolved off [`Declarations::nested_members`] by
/// address, and nothing discovers a file child off its `path` pattern.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct TemplateRow {
    /// The child kind this layer templates — the `member.<kind>` an embedded child's
    /// fence info string carries, or the kind a file child's unit is read as.
    pub kind: String,
    /// The path pattern a file child's unit sits at, relative to the parent's unit
    /// (a skill's `*.md`). Absent for an embedded layer, whose children have no unit of
    /// their own.
    #[serde(default)]
    pub path: Option<String>,
}

/// A kind's declared **collection address** row — the key path a registration member
/// keys at and the shape its entry takes: the presence-coupled pair
/// [`KindFactRow::collection_address`] carries. The manifest it keys inside is the row's
/// own starless `locus_glob`, never a second column here. Absent from a [`KindFactRow`]
/// means the kind owns its own file locus.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct CollectionAddressRow {
    /// The manifest key path the registration keys at (`hooks.<Event>`, `mcpServers.*`), a
    /// closed vocabulary the engine's kind lift rejects an unknown value from.
    pub key_path: String,
    /// The entry's declared shape — `object`, `scalar(field)`, or
    /// `group-array(member_key;lifted_fields)`, a closed vocabulary the engine's kind lift
    /// rejects an unknown value from. Required: the shape is the kind's own declared fact,
    /// never derivable from the key path (two kinds keying at `hooks.<Event>` may lift
    /// different group fields).
    pub entry_shape: String,
}

/// A kind's declared **layout** — the ordered region rows a `layout`-content kind's body
/// is read as. Absent from a [`KindFactRow`] means the kind is `file`-content; a present
/// (even empty) layout means the body is a declared template.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct LayoutRow {
    /// The layout's regions, in declared document order.
    #[serde(default)]
    pub regions: Vec<LayoutRegionRow>,
}

/// One [`LayoutRow`] region — one of the three corpus primitives, flattened to a
/// discriminator plus each primitive's own optional columns (the same discriminator +
/// optional-columns shape [`AssemblyFactRow`] takes). `prose` carries an optional
/// `import`; `field` a `slot`; `collection` a `member_kind` and an optional `key`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct LayoutRegionRow {
    /// The primitive discriminator: `prose`, `field`, or `collection`.
    pub region: String,
    /// A `prose` region's import reference, when it imports a file's contents rather
    /// than carrying its own verbatim words.
    #[serde(default)]
    pub import: Option<String>,
    /// A `field` region's named field slot.
    #[serde(default)]
    pub slot: Option<String>,
    /// A `collection` region's child member kind.
    #[serde(default)]
    pub member_kind: Option<String>,
    /// A `collection` region's explicit identity key, when declared.
    #[serde(default)]
    pub key: Option<String>,
}

/// One clause of a kind's effective contract, reduced to the columns the lock records:
/// which kind owns it, the predicate's key, the field it targets (when it names one),
/// its declared severity, its guidance and cite — the clause's four channels
/// —
/// and, per predicate, its own argument: the node-set/edge-scope predicates
/// carry
/// their bounds/target, and the node-scope predicates that need more than
/// `field`/`severity` (`min-len`/`max-len`/`extent`'s bound, `extent`'s unit,
/// `allowed-chars`'s charset, `forbidden-keys`'s keys, `deny`'s values, `type`'s declared
/// kind) carry theirs too — so a kind's
/// own floor clause round-trips losslessly, not identity+severity alone.
/// `unique`'s field rides the shared `field`
/// column (the same slot `required`/`min-len`/… target); the rest carry their own
/// optional columns since a plain field/severity pair cannot express them.
///
/// Not `Eq`: the `range` column carries `f64` bounds ([`RangeBoundRow`]), so the
/// whole clause-row family it rides is `PartialEq`-only — the same trade
/// [`crate::contract::Predicate`] already makes for its own `Range` bounds.
#[derive(Debug, Clone, Deserialize, PartialEq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct ClauseRow {
    /// The clause's **address** — the deterministic, human-legible label
    /// [`crate::contract::clause_label`] derives from the row's identity columns, and
    /// the row's identity in the lock: every finding this clause produces prints it as
    /// the diagnostic `rule` id, `explain` narrates it, and the dial names a clause by
    /// it.
    ///
    /// `None` on a payload row and `Some` on a lock row: emit is the one writer
    /// ([`emit`]), stamping every row as it composes the lock, so the seam has no label
    /// to author and no way to author a wrong one.
    #[serde(default)]
    pub id: Option<String>,
    /// The kind whose contract carries the clause. `None` has two homes, distinguished
    /// by nesting rather than by a second column: inside a [`RequirementRow`]'s own
    /// [`clauses`](RequirementRow::clauses) it is the requirement's set-scope demand,
    /// ranging over whatever kind the requirement's own row already carries; at the top
    /// level it is the **root member's** clause, ranging over the whole governed forest.
    #[serde(default)]
    pub kind: Option<String>,
    /// The predicate's clause key (`required`, `max-len`, …).
    pub predicate: String,
    /// The clause's **compiled label** segment ([`crate::contract::clause_label`]) — the
    /// field the predicate constrains where it names one, and otherwise the identity the
    /// seam synthesizes from the arguments the row already carries (`section-contains`
    /// and `require-sections` name no field, so `clauseField` in
    /// `sdk/src/declarations.ts` lowers a `<heading>.<marker>` / joined-sections segment
    /// here instead). `None` where the predicate needs no segment to label uniquely. A
    /// synthesized segment labels only: those two predicates are reconstructed from
    /// their own `section`/`sections` columns, never round-tripped through this one.
    #[serde(default)]
    pub field: Option<String>,
    /// The clause's declared severity (`required` / `advisory`).
    pub severity: String,
    /// The just-in-time teaching channel — the best-practice prose the predicate
    /// cannot encode, quoted at the point of a failing finding.
    #[serde(default)]
    pub guidance: Option<String>,
    /// The external-fact source backing the clause — a doc URL plus retrieved date,
    /// carried as data.
    #[serde(default)]
    pub cite: Option<String>,
    /// The `count` clause's satisfier-set-size bound, when the predicate is `count`.
    #[serde(default)]
    pub count: Option<CountBoundRow>,
    /// The **requirement name** whose satisfiers a clause reads its second selection
    /// from — two owners, one naming scheme: `membership`'s allowed-set source and
    /// `reached-from`'s closure roots. Both ask the same question of the same column
    /// ("which requirement's satisfiers?"), so a second column would be the residue
    /// class ([`crate::contract::predicate_from_row`] decodes either from here).
    #[serde(default)]
    pub target: Option<String>,
    /// The `degree` clause's in/out edge-count bound, when the predicate is `degree`.
    #[serde(default)]
    pub degree: Option<DegreeBoundRow>,
    /// The **field set** a by-incidence clause filters its selection to — `degree`'s
    /// bound and `reached-from`'s via set — and the fields a
    /// `listing` clause lists. Shared rather
    /// than nested inside [`DegreeBoundRow`] because the filter is the *clause's*, not
    /// either direction's, and the two consumers name one concept: a lock spelling it
    /// twice would be the residue class.
    ///
    /// Absent ⇒ unfiltered, so no committed lock row moves when a clause declares no
    /// filter.
    #[serde(default)]
    pub fields: Option<Vec<String>>,
    /// The **target-side gate field**, when the predicate is `mention-reachable` or
    /// its converse `trigger-agrees`. The two predicates taking two field arguments: the
    /// source-side scope field rides the shared [`field`](ClauseRow::field) column, and
    /// this column carries the other end — the field read off the *mentioned* member,
    /// which `field` alone cannot express. A `listing` clause's withholding field rides
    /// it too: the field that, set `true`, gates a member out of the listing.
    #[serde(default)]
    pub gate: Option<String>,
    /// The `type` clause's declared source kinds, when the predicate is `type` — the
    /// lattice names (`string`/`integer`/`number`/`boolean`/`null`/`list`/`map`) that
    /// [`crate::extract::ValueType::from_name`] decodes. Carried as names rather than
    /// as [`crate::extract::ValueType`]s: the lattice is a feature-side type, and the
    /// row family decodes its arguments at the boundary.
    ///
    /// A **set**, since a `type` clause declares one: the column is an array of names
    /// in lattice order, and a one-element array is the single-kind clause. A lock
    /// written by an older engine spells that case as a bare string, which
    /// [`ClauseRow::from_table`] reads as the one-element set it means; the next `emit`
    /// rewrites the file whole in the array form, which is the upgrade — a committed
    /// lock is re-emitted from its source, never patched in place.
    #[serde(default)]
    pub value_type: Option<Vec<String>>,
    /// The `shape` clause's declared shape, when the predicate is `shape` — the closed
    /// set's own spelling (`hyphen-placement`/`no-xml-tags`) that
    /// [`crate::contract::Shape::from_name`] decodes. Carried as a name rather than as a
    /// [`crate::contract::Shape`], the trade `value_type` already makes: the row family
    /// carries its arguments as names and decodes them at the boundary.
    ///
    /// One name, never a set — a clause names exactly one shape — so this is a plain
    /// string column, and no read-side skew tolerance answers it.
    #[serde(default)]
    pub shape: Option<String>,
    /// The `min-len`/`max-len`/`extent` clause's scalar bound, when the predicate
    /// is one of those three.
    #[serde(default)]
    pub bound: Option<BoundRow>,
    /// The `extent` clause's declared unit (`lines`/`characters`), when the predicate is
    /// `extent` — the closed set [`crate::contract::ExtentUnit::from_name`] decodes, an
    /// unknown value refused at load. Carried as a name, the trade the whole row family
    /// makes for its closed-vocabulary arguments.
    #[serde(default)]
    pub unit: Option<String>,
    /// The `allowed-chars` clause's declared character class, when the predicate is
    /// `allowed-chars`.
    #[serde(default)]
    pub charset: Option<CharsetRow>,
    /// The `forbidden-keys` clause's forbidden key list, when the predicate is
    /// `forbidden-keys`.
    #[serde(default)]
    pub keys: Option<Vec<String>>,
    /// The `deny` clause's forbidden value list, when the predicate is `deny`.
    #[serde(default)]
    pub values: Option<Vec<String>>,
    /// The `range` clause's inclusive numeric bound, when the predicate is `range`.
    #[serde(default)]
    pub range: Option<RangeBoundRow>,
    /// The `section-contains` clause's heading prefix and required marker, when the
    /// predicate is `section-contains`.
    #[serde(default)]
    pub section: Option<SectionContainsRow>,
    /// The `require-sections` clause's required heading list, when the predicate is
    /// `require-sections`.
    #[serde(default)]
    pub sections: Option<Vec<String>>,
    /// The `when` clause's guard predicate key (`enum` or `type`), when the predicate
    /// is `when`. The guard predicate's own arguments (field, values, etc.) ride the
    /// shared columns as if it were a bare guard row.
    #[serde(default)]
    pub guard_predicate: Option<String>,
    /// The `when` clause's nested body rows, when the predicate is `when` — the
    /// clauses evaluated where the guard holds.
    #[serde(default)]
    pub body: Option<Vec<ClauseRow>>,
}

/// A `range` clause row's inclusive numeric bound — `f64` so one predicate spans both
/// integer and fractional fields. Not `Eq`: `f64` is only `PartialEq`, which is why
/// the whole clause-row family it rides is `PartialEq`-only.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, ts_rs::TS)]
pub struct RangeBoundRow {
    /// The inclusive lower bound.
    pub min: f64,
    /// The inclusive upper bound.
    pub max: f64,
}

/// A `section-contains` clause row's arguments — the heading-text prefix selecting the
/// governed sections and the marker every governed section's body must carry.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct SectionContainsRow {
    /// The heading-text prefix that selects the sections the clause governs.
    pub heading: String,
    /// The marker text every governed section's body must contain.
    pub marker: String,
}

/// A clause row's scalar bound — `min-len`'s `min`, `max-len`/`extent`/`listing`'s
/// `max`, `listing`'s per-entry cap, each optional so the row carries only what the predicate declared.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct BoundRow {
    /// The inclusive lower bound, when the predicate declares one (`min-len`).
    #[serde(default)]
    pub min: Option<usize>,
    /// The inclusive upper bound, when the predicate declares one
    /// (`max-len`/`extent`/`listing`).
    #[serde(default)]
    pub max: Option<usize>,
    /// The per-entry character cap, when the predicate declares one (`listing`).
    #[serde(default)]
    pub entry: Option<usize>,
}

/// An `allowed-chars` clause row's declared character class — the wire form of
/// [`crate::contract::Charset`]: inclusive `"<lo>-<hi>"` range specs plus a literal
/// string of individually listed characters, an optional negation, and an optional
/// governed position.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct CharsetRow {
    /// The inclusive character ranges, each a two-character `"<lo>-<hi>"` spec.
    #[serde(default)]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub ranges: Vec<String>,
    /// The individually listed characters, when any are declared.
    #[serde(default)]
    pub chars: Option<String>,
    /// Whether the class lists forbidden characters rather than permitted ones;
    /// absent is a permitted-characters class.
    #[serde(default)]
    pub negated: Option<bool>,
    /// The governed position — `leading` for the first character only; absent
    /// governs every character.
    #[serde(default)]
    pub position: Option<String>,
}

/// One named requirement's declaration row,
/// carrying the scalar facets plus the requirement's own **clause rows** — the
/// set-scope demands
/// the roster/graph checks range over. No facet columns: a demand's severity,
/// argument, and — for `unique`/`membership` — targeted field ride the nested
/// [`ClauseRow`], the identical row shape a kind's own floor clauses use.
///
/// Not `Eq`: its nested [`ClauseRow`]s may carry `f64` `range` bounds.
#[derive(Debug, Clone, Deserialize, PartialEq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct RequirementRow {
    /// The requirement's name.
    pub name: String,
    /// The kind that may fill it, when typed by one.
    #[serde(default)]
    pub kind: Option<String>,
    /// Whether an unfilled requirement blocks the gate. Absent ⇒ `true`: the
    /// corpus default (at least one satisfier, at error), the one the SDK lowers —
    /// a row read without the column inherits it, never re-decides it.
    #[serde(default = "required_by_default")]
    pub required: bool,
    /// The requirement's set-/edge-scope demands, in declaration order — a
    /// `count`/`unique`/`membership`/`degree` [`ClauseRow`] per clause, each
    /// carrying its own severity. Empty ⇒ no set-scope demand.
    #[serde(default)]
    pub clauses: Vec<ClauseRow>,
    /// The typed verifier for the behavioral remainder, when declared — a
    /// species-tagged [`Verifier`](crate::compose::Verifier), resolved at admissibility, never run.
    #[serde(default)]
    pub verifier: Option<crate::compose::Verifier>,
    /// The authored intent the requirement exists to carry, when declared —
    /// carried verbatim, never interpreted.
    #[serde(default)]
    pub prose: Option<String>,
}

/// The corpus default for a requirement row's absent `required` column, the one
/// default both readers (serde over the seam, [`RequirementRow`]'s lock-table
/// reader) share.
fn required_by_default() -> bool {
    true
}

/// A requirement row's `count` bound — the satisfier-set size's inclusive `[min, max]`.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct CountBoundRow {
    /// The inclusive lower bound on the satisfier-set size.
    pub min: usize,
    /// The inclusive upper bound on the satisfier-set size.
    pub max: usize,
}

/// A requirement row's `degree` bound — the in/out edge-count bound every satisfier
/// must land in.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct DegreeBoundRow {
    /// The bound on a satisfier's incoming edge count, when constrained.
    #[serde(default)]
    pub incoming: Option<EdgeBoundRow>,
    /// The bound on a satisfier's outgoing edge count, when constrained.
    #[serde(default)]
    pub outgoing: Option<EdgeBoundRow>,
}

/// One direction's inclusive `[min, max]` edge-count bound, each endpoint optional.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct EdgeBoundRow {
    /// The inclusive lower bound. `None` ⇒ no lower bound.
    #[serde(default)]
    pub min: Option<usize>,
    /// The inclusive upper bound. `None` ⇒ unbounded above.
    #[serde(default)]
    pub max: Option<usize>,
}

/// One member→requirement fill edge's declaration row — the `satisfies` join the
/// roster/coverage tiers need, carried on the lock rather than re-imported.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct SatisfiesRow {
    /// The filling member's own `kind:name` address — the same qualified label a
    /// [`MentionRow`] carries, so a same-named member of another kind never collides.
    pub member: String,
    /// The requirement key the member opts into filling.
    pub requirement: String,
}

/// One authored `n` mention edge's declaration row — the citing member's own
/// `kind:name` address and the address its mention names (another member's
/// `kind:name`, or a bare requirement name). Recorded unconditionally, carrying no
/// resolution state of its own: `emit` refuses a mention naming no declared kind
/// before a byte is written, while a mention naming a declared kind with no composed
/// member defers — its row rides the lock for `check` to resolve against the
/// discovered corpus.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct MentionRow {
    /// The citing member's own `kind:name` address.
    pub member: String,
    /// The address the mention names.
    pub target: String,
}

/// The edge field a runner's [`RunsRow`]s fold onto — the field a runner kind's `edge`
/// fact declares into `tool`, so the declared edge resolves on the reference graph and a
/// tool's incoming `degree` counts it.
pub const RUNS_FIELD: &str = "runs";

/// One **runner→tool** edge's declaration row — the running member's own address (a hook
/// handler's `<hook-address>/handler/<position>`) and the address of the `tool` it runs
/// (`root/tool/<name>`). Declared, never mined: the runner's command string is the
/// harness's to parse, not temper's (intent invariant 1), so the program states which
/// tool a command runs and the row carries that statement onto the lock.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct RunsRow {
    /// The running member's own address.
    pub member: String,
    /// The address of the tool it runs.
    pub tool: String,
}

/// One playbook area a guard or precondition attachment binds: the globs naming the area's
/// files, the address of the rule holding its standing facts, and what `temper guard` does
/// with an edit there. A row carries a `mode`, a `precondition`, or both.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct AreaRow {
    /// The address of the area's rule — `rule:<name>`.
    pub rule: String,
    /// The area's globs, relative to the harness root.
    pub paths: Vec<String>,
    /// Whether the guard points an edit on the area at its rule or refuses it; absent when
    /// the area declares only a precondition.
    #[serde(default)]
    pub mode: Option<AreaMode>,
    /// The address of the skill the area's file tools require in context first —
    /// `skill:<name>`; absent when the area declares no precondition.
    #[serde(default)]
    pub precondition: Option<String>,
}

/// One declared pattern: its identity, its area, and the members it produced, each with the
/// surface it fills there.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct PatternRow {
    /// The pattern's identity — `playbook-deploy`, `gate-hooks`.
    pub id: String,
    /// How a reader names it — "the `deploy` playbook".
    pub title: String,
    /// The pattern's declared area, one line per axis; empty when it declares none.
    #[serde(default)]
    pub area: Vec<String>,
    /// The members it produced, in the order the pattern emitted them.
    pub members: Vec<PatternMemberRow>,
}

/// One member a pattern produced, and the surface it fills there.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct PatternMemberRow {
    /// The member's address — `rule:deploy`.
    pub member: String,
    /// The surface it fills — "the rule — the area's standing facts".
    pub surface: String,
}

/// The authored module that declares one member.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct MemberSourceRow {
    /// The member's address — `rule:deploy`.
    pub member: String,
    /// The declaring module's path — absolute off the payload, harness-relative in the lock.
    pub source_path: String,
}

/// What `temper guard` does with an edit on a playbook area: `point` allows it and sends
/// the session to the area's rule, `refuse` denies it naming the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
#[ts(rename_all = "lowercase")]
pub enum AreaMode {
    /// Allow the edit and name the rule in-band.
    Point,
    /// Deny the edit, naming the rule.
    Refuse,
}

impl AreaMode {
    /// The mode's lock spelling.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Point => "point",
            Self::Refuse => "refuse",
        }
    }
}

/// One composed-prose include the SDK declares — the host member's own `kind:name`
/// address and the include target's path, resolved by the SDK against the stating
/// module (never the workspace) to an absolute path. A seam-inbound row only: `emit`
/// resolves it against disk ([`resolve_source_dependency`]), splices the target's bytes
/// into the host projection at the body's include slot, and lowers it to a fingerprinted
/// `include` source dependency — this row itself never reaches the lock.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct IncludeRow {
    /// The host member's own `kind:name` address.
    pub member: String,
    /// The include target's SDK-resolved absolute path.
    pub source_path: String,
}

/// One **declared input** the SDK declares — a file the member's claims rest on, and the
/// member that rests on it. Its own type, not a reuse of [`IncludeRow`]: an include's
/// path pairs positionally with a body slot, an input's moves nothing, and two concepts
/// sharing two columns are still two concepts.
///
/// A seam-inbound row only, the same posture an include takes: `emit` resolves it against
/// disk ([`resolve_source_dependency`]) and lowers it to a fingerprinted `input` source
/// dependency — this row itself never reaches the lock. Nothing is spliced and no byte
/// moves, so the target is never decoded and a binary input is legal.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct InputRow {
    /// The declaring member's own `kind:name` address.
    pub member: String,
    /// The input's SDK-resolved absolute path.
    pub source_path: String,
}

/// One **path claim** the SDK declares — a file the member claims by path alone, and the
/// member claiming it. Seam-inbound only: `emit` resolves it ([`resolve_path_claim`]) into
/// the lock's [`PathClaimRow`], recording where the file is and never its bytes.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct ClaimRow {
    /// The claiming member's own `kind:name` address.
    pub member: String,
    /// The claimed file's SDK-resolved absolute path.
    pub source_path: String,
}

/// The program's declared **typecheck** — the `tool` that runs its compiler and the
/// project file the compiler checks. `emit` lowers the project to a root-owned `input`
/// source dependency and records the row itself in the lock, the project spelled
/// harness-relative; `emit_program` runs the locked row before running the program (so
/// a program too broken to run still receives the compiler's diagnostics), and the
/// payload's own row right after the run only when the lock records none. Declared,
/// never guessed: the compiler is the consumer's own toolchain, run through the tool the
/// program names.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct TypecheckRow {
    /// The address of the tool that runs the compiler (`root/tool/<name>`).
    pub tool: String,
    /// The project file's SDK-resolved absolute path.
    pub project: String,
}

/// One fields-only registration member the SDK erased for the manifest write face — a
/// hook, an MCP server — carried across the seam so `emit` routes its host manifest whole
/// through the canonical write face ([`crate::json_manifest::write_manifest`]) rather than
/// the unrepresented in-place splice. `kind`/`key` are the member's identity; `manifest`/
/// `key_path` name the collection address it surfaces at; `fields` are its folded typed
/// fields — the entry value the write face places under `key`.
///
/// **Seam-inbound with `fields`.** The lock's `registration` declaration family records
/// only the identity and address: the fields live in the projected manifest artifact, never
/// a second copy the engine reads back, so a
/// row read back off the lock carries an empty `fields`.
#[derive(Debug, Clone, Deserialize, PartialEq, ts_rs::TS)]
pub struct RegistrationRow {
    /// The registration kind's bare name — `hook`, `mcp-server` — joining `declarations.kinds`.
    pub kind: String,
    /// The member's key among its collection's entries — a hook's event, a server's name.
    pub key: String,
    /// The host manifest the registration surfaces in (`settings.json`, `.mcp.json`).
    pub manifest: String,
    /// The manifest key-path label the registration keys at (`hooks.<Event>`, `mcpServers.*`).
    pub key_path: String,
    /// The member's folded typed fields — seam-inbound only, dropped from the lock row.
    #[serde(default)]
    #[ts(type = "Array<[string, unknown]>")]
    pub fields: Vec<(String, JsonValue)>,
    /// The byte hash of the entry emit rendered for this row into a manifest no member
    /// owns — the provenance a re-emit compares the on-disk entry against. Lock-only, never
    /// seam-carried; `None` for a container-owned manifest, whose whole file is
    /// fingerprinted instead, and for an older lock that wrote none (read as unknown).
    #[serde(skip)]
    #[ts(skip)]
    pub emit_hash: Option<String>,
}

/// One harness-level settings-residue key the SDK erased for the manifest write face — an
/// opaque top-level key of the manifest it names (Claude Code's `settings.json`) with no
/// typed member kind of its own yet. Carried across the seam so `emit` folds it into that
/// manifest's opaque residue beside the collection segments its registration members build.
///
/// **Seam-inbound with `value`.** Like a composed-prose include, this row is consumed at
/// emit and never written into the lock's declaration table: the value lives in the
/// projected manifest artifact, never a second copy the engine reads back, so a lock
/// round-trip carries none.
#[derive(Debug, Clone, Deserialize, PartialEq, ts_rs::TS)]
pub struct SettingsRow {
    /// The host manifest the residue key surfaces in (`settings.json`).
    pub manifest: String,
    /// The residue key — an opaque top-level manifest key with no member home.
    pub key: String,
    /// The key's opaque JSON value, placed verbatim into the manifest's residue.
    #[ts(type = "unknown")]
    pub value: JsonValue,
}

/// One host member's declared embedded-member value's declaration row — its
/// identity (the host's own `kind:name` address, the embedded child kind, and its
/// key) plus its leaves and sibling collections: the same composed value
/// `blocks()` renders into the host's `member.<kind> <key>` fence. The sole fact
/// source the read side consumes (`crate::builtin_kind::features`, matched by
/// `host` address) — never a second copy of a value the engine reads back off its
/// own rendering.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
pub struct NestedMemberRow {
    /// The host member's own `kind:name` address.
    pub host: String,
    /// The embedded child kind this value instantiates.
    pub kind: String,
    /// The value's key — the identity a leaf address carries.
    pub key: String,
    /// Leaves, keyed by field name: authored text, or a many edge field's ordered
    /// address list ([`crate::extract::Leaf`]).
    #[serde(default)]
    pub leaves: BTreeMap<String, crate::extract::Leaf>,
    /// Sibling collections, one row per entry, in authored order — the SDK's
    /// collection-name-keyed wire shape flattened by [`deserialize_collections`].
    /// The Rust side flattens the map to a `Vec`; the seam type carries the wire
    /// shape the flatten reads, a map of collection name to its ordered entries.
    #[serde(default, deserialize_with = "deserialize_collections")]
    #[ts(as = "std::collections::BTreeMap<String, Vec<CollectionEntryWire>>")]
    pub collections: Vec<CollectionEntryRow>,
    /// The declared edge fields this value's **format placed** — which of them the
    /// format selected while `emit` rendered the value, sorted. The engine never sees
    /// a format and never reads a rendering back, so an edge's placement reaches it
    /// here or not at all; the declared set it is measured against is the `assembly`
    /// family's `edge` facts for [`kind`](Self::kind).
    ///
    /// `None` and `Some(vec![])` are distinct, and the distinction is the whole point:
    /// `Some(vec![])` is a format that placed no edge (a `format-places-edges` finding
    /// per declared edge), while `None` is a value **no format rendered** — a member
    /// embedded in a layout document is read off its host's declared layout, so it has
    /// no format to omit anything and the clause has nothing to decide. Absent from a
    /// row whose value no format rendered, so an ordinary row stays byte-identical.
    #[serde(default)]
    #[ts(optional)]
    pub placed_edges: Option<Vec<String>>,
    /// The value's **rendered extent** in lines — the line count of the block `emit`
    /// projected for this member, captured off the same render, so an `extent` clause bound
    /// to the embedded kind budgets real data instead of a hardcoded zero.
    ///
    /// `None` is a member **no format rendered** — one embedded in a layout document, read
    /// off its host's declared layout rather than projected — which has no rendered span to
    /// measure, so its `extent` stays undecidable. Absent from such a row, so an ordinary
    /// row stays byte-identical (the [`placed_edges`](Self::placed_edges) precedent).
    #[serde(default)]
    #[ts(optional)]
    pub rendered_lines: Option<usize>,
    /// The value's **rendered extent** in characters — the second unit an `extent` clause
    /// measures in, captured off the same render. `None` on the same terms as
    /// [`rendered_lines`](Self::rendered_lines).
    #[serde(default)]
    #[ts(optional)]
    pub rendered_chars: Option<usize>,
}

/// One entry belonging to one of a [`NestedMemberRow`]'s sibling collections: the
/// collection name, the entry's own key, and its leaf fields — the row's
/// flattened, order-preserving shape (`to_table`/`from_table` serialize the whole
/// column as one array, the discipline every other array-shaped declaration
/// family gets from `toml_edit`).
#[derive(Debug, Clone, PartialEq, Eq, ts_rs::TS)]
pub struct CollectionEntryRow {
    /// The collection this entry belongs to.
    pub collection: String,
    /// The entry's key among its collection's siblings.
    pub key: String,
    /// The entry's own leaf fields, field name → authored string.
    pub leaves: BTreeMap<String, String>,
}

/// One collection entry's wire shape as the SDK payload carries it, nested under
/// its owning collection name — [`deserialize_collections`] copies the collection
/// name onto each entry it flattens into a [`CollectionEntryRow`].
#[derive(Debug, Clone, Deserialize, ts_rs::TS)]
pub struct CollectionEntryWire {
    /// The entry's key among its collection's siblings.
    pub key: String,
    /// The entry's own leaf fields, field name → resolved string.
    #[serde(default)]
    pub leaves: BTreeMap<String, String>,
}

/// Deserialize a [`NestedMemberRow`]'s `collections` column off the SDK payload's
/// wire shape: a map of collection name to an authored-order array of `{key,
/// leaves}` entries. A hand-written visitor rather than an intermediate `Map`
/// type, so the entries' authored order survives untouched by any incidental
/// reordering a keyed map's own iteration would introduce.
fn deserialize_collections<'de, D>(deserializer: D) -> Result<Vec<CollectionEntryRow>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    struct CollectionsVisitor;

    impl<'de> serde::de::Visitor<'de> for CollectionsVisitor {
        type Value = Vec<CollectionEntryRow>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("a map of collection name to an ordered array of entries")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
            A: serde::de::MapAccess<'de>,
        {
            let mut rows = Vec::new();
            while let Some((collection, entries)) =
                map.next_entry::<String, Vec<CollectionEntryWire>>()?
            {
                for entry in entries {
                    rows.push(CollectionEntryRow {
                        collection: collection.clone(),
                        key: entry.key,
                        leaves: entry.leaves,
                    });
                }
            }
            Ok(rows)
        }
    }

    deserializer.deserialize_map(CollectionsVisitor)
}

/// One assembly-scope fact — the root member's own declarations plus the
/// graph edges the harness binds: a `fact` discriminator (`mode`, `contract`,
/// `edge`) plus the columns that fact carries. Absent columns are omitted from
/// the lock, so each row round-trips to exactly what its producer wrote.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq, ts_rs::TS)]
#[ts(optional_fields)]
pub struct AssemblyFactRow {
    /// The fact discriminator: `mode`, `contract` or `edge`.
    pub fact: String,
    /// The scalar value a `mode` fact carries (the enforcement mode the root, a kind or
    /// a member declares).
    #[serde(default)]
    pub value: Option<String>,
    /// An `edge` fact's source kind, or the kind a `contract` or `mode` fact binds —
    /// absent on a `contract` or `mode` fact, which makes it the root's, the same
    /// kind-absent-means-root discriminator a top-level clause row uses.
    #[serde(default)]
    pub from: Option<String>,
    /// An `edge` fact's reference field.
    #[serde(default)]
    pub field: Option<String>,
    /// An `edge` fact's target kinds — the non-empty set the field may resolve into.
    #[serde(default)]
    pub to: Option<Vec<String>>,
    /// An `edge` fact's **runtime-provided** names: the values the runtime itself answers
    /// at the far end with no member behind them (a settings `outputStyle` naming one of
    /// Claude Code's built-in styles). Such a value resolves to no member and dangles
    /// never. Absent when the runtime supplies none, the common case.
    #[serde(default)]
    pub provided: Option<Vec<String>>,
    /// The member address a `mode` fact overrides the enforcement mode for. A `mode`
    /// fact carrying neither this nor `from` is the root's; one carrying `from` alone is
    /// that kind's.
    #[serde(default)]
    pub member: Option<String>,
}

impl Declarations {
    /// Serialize the declaration families into `doc` under an implicit `[declaration]`
    /// table — `[[declaration.kind]]`, `[[declaration.clause]]`, `[[declaration.requirement]]`,
    /// `[[declaration.assembly]]`, `[[declaration.satisfies]]`, `[[declaration.mention]]`,
    /// `[[declaration.runs]]`, `[[declaration.nested_member]]` —
    /// each family in its producer's order so a re-emit is
    /// byte-identical. An empty family writes no array (an empty `ArrayOfTables`
    /// vanishes on the toml round-trip, so omitting it keeps write and re-parse symmetric),
    /// and an all-empty set writes no `[declaration]` table at all.
    pub(crate) fn write_into(&self, doc: &mut DocumentMut) {
        let mut table = Table::new();
        // Implicit: only the `[[declaration.<family>]]` sub-headers render, never a bare
        // `[declaration]` line.
        table.set_implicit(true);
        insert_family(
            &mut table,
            "kind",
            self.kinds.iter().map(KindFactRow::to_table),
        );
        insert_family(
            &mut table,
            "clause",
            self.clauses.iter().map(ClauseRow::to_table),
        );
        insert_family(
            &mut table,
            "requirement",
            self.requirements.iter().map(RequirementRow::to_table),
        );
        insert_family(
            &mut table,
            "assembly",
            self.assembly.iter().map(AssemblyFactRow::to_table),
        );
        insert_family(
            &mut table,
            "satisfies",
            self.satisfies.iter().map(SatisfiesRow::to_table),
        );
        insert_family(
            &mut table,
            "mention",
            self.mentions.iter().map(MentionRow::to_table),
        );
        insert_family(&mut table, "runs", self.runs.iter().map(RunsRow::to_table));
        insert_family(
            &mut table,
            "nested_member",
            self.nested_members.iter().map(NestedMemberRow::to_table),
        );
        insert_family(
            &mut table,
            "registration",
            self.registrations.iter().map(RegistrationRow::to_table),
        );
        insert_family(
            &mut table,
            AREA_FAMILY,
            self.areas.iter().map(AreaRow::to_table),
        );
        insert_family(
            &mut table,
            PATTERN_FAMILY,
            self.patterns.iter().map(PatternRow::to_table),
        );
        insert_family(
            &mut table,
            MEMBER_SOURCE_FAMILY,
            self.member_sources.iter().map(MemberSourceRow::to_table),
        );
        if let Some(typecheck) = &self.typecheck {
            table.insert(TYPECHECK_FAMILY, Item::Table(typecheck.to_table()));
        }
        if !table.is_empty() {
            doc[DECLARATION_TABLE] = Item::Table(table);
        }
    }
}

/// Read and parse a workspace's lock.toml, incrementing the read/parse counters to pin
/// hoisting (once per run, shared across all call sites). A missing lock yields an empty
/// document; a malformed lock is an error. The parsed document can be passed to
/// `*_from_doc` functions to avoid re-reading the lock.
///
/// The one door onto the lock file, so a lookup costs the same count whatever the file's
/// state. A caller that tolerates a malformed lock spells that at its own call site
/// (`.unwrap_or_default()`), rather than owning a second read-and-count body.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock exists but cannot be read or parsed as TOML.
pub fn read_lock_document(workspace_dir: &Path) -> miette::Result<DocumentMut> {
    let path = workspace_dir.join(crate::LOCK_FILENAME);
    let text = match crate::bytes::open_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            increment_lock_reads();
            increment_lock_parses();
            return Ok(DocumentMut::new());
        }
        Err(source) => return Err(DriftError::LockRead { path, source }.into()),
    };
    increment_lock_reads();
    let doc = text
        .parse::<DocumentMut>()
        .map_err(|source| DriftError::LockParse {
            path: path.clone(),
            source,
        })?;
    increment_lock_parses();
    Ok(doc)
}

/// Read the lock's declaration-row family back into a typed [`Declarations`]:
/// the gate's read side over the
/// rows the extraction wrote. A missing lock, or one with no `[declaration]`
/// table (any pre-recut lock), yields an empty set rather than an error — absent evidence
/// forges no finding, the same tolerance
/// [`config_stale`] takes.
///
/// Reads through the counted door ([`read_lock_document`]), so a caller that takes this
/// face is visible to the `lock_read_count`/`lock_parse_count` pins rather than slipping
/// past them; a caller that already holds the parsed document uses
/// [`declarations_from_doc`] instead of paying a second read.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock exists but cannot be read or parsed as TOML.
pub fn read_declarations(workspace_dir: &Path) -> miette::Result<Declarations> {
    let doc = read_lock_document(workspace_dir)?;
    Ok(declarations_from_doc(&doc)?)
}

/// Read the engine version that wrote a workspace's lock — the stamp [`write_rollup`]
/// lays down at the document root. `None` is *unknown*, never a verdict: a harness with no lock, and a lock written before the
/// stamp existed, both read unknown, and the one consumer says so rather than reporting
/// a mismatch it cannot substantiate.
///
/// Reads through the counted door ([`read_lock_document`]), so this face is visible to
/// the `lock_read_count`/`lock_parse_count` pins; a caller already holding the parsed
/// document takes [`engine_from_doc`] instead of paying a second read.
///
/// # Errors
///
/// Returns a [`DriftError`] if the lock exists but cannot be read or parsed as TOML.
pub fn read_engine(workspace_dir: &Path) -> miette::Result<Option<String>> {
    Ok(engine_from_doc(&read_lock_document(workspace_dir)?))
}

/// Lift the engine stamp off an already-parsed lock. The robust read an upgraded engine
/// owes a committed lock: an absent key reads unknown, and so does a *present* key of the wrong
/// TOML type — the stamp is one opaque string the engine only ever compares, so a
/// malformed one carries no less information than none, and refusing the whole lock over
/// it would turn an older or hand-corrupted spelling into a dead gate. The file is never
/// patched; the next emit rewrites it whole in canonical form.
pub(crate) fn engine_from_doc(doc: &DocumentMut) -> Option<String> {
    Some(doc.get(ENGINE_KEY)?.as_str()?.to_string())
}

/// Parse a lock document's declaration-row family off already-read `text` — the face for
/// a lock that never came off a workspace's disk: the embedded built-in lock
/// ([`crate::builtin_lock`]) and a joined layer's already-loaded bytes
/// ([`crate::compose`]). A lock read from a workspace takes [`read_declarations`]
/// instead, which routes through the counted door. `path`
/// labels the diagnostic only; the embedded lock has no on-disk workspace to root
/// it at, so it passes its own module path as a stand-in.
///
/// # Errors
///
/// Returns a [`DriftError::LockParse`] if `text` is not valid TOML, or a
/// [`DriftError::LockRow`] if a present declaration row is malformed.
pub fn parse_declarations(path: &Path, text: &str) -> Result<Declarations, DriftError> {
    Ok(declarations_from_doc(&parse_lock_text(path, text)?)?)
}

/// One top-level member a lock records: its kind and name, the identity a same-name
/// collision across two scopes is read on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockMemberRow {
    /// The member's bare kind name.
    pub kind: String,
    /// The member's name within its kind.
    pub name: String,
}

/// Parse a lock off already-read `text` into its declaration rows and its top-level
/// member rows — the read a joined layer takes, whose members stand beside the host's.
/// A nested child is left out: its identity is its host's, never a name of its own.
///
/// # Errors
///
/// As [`parse_declarations`], and a [`DriftError::LockRow`] for a member row with no
/// string `name`: a joined layer that cannot be read whole refuses rather than
/// reporting on part of itself.
pub fn parse_lock(
    path: &Path,
    text: &str,
) -> Result<(Declarations, Vec<LockMemberRow>), DriftError> {
    let doc = parse_lock_text(path, text)?;
    let declarations = declarations_from_doc(&doc)?;
    let mut members = Vec::new();
    for row in walk_lock_rows_from_doc(&doc) {
        if row.host.is_some() {
            continue;
        }
        let Some(name) = row.name else {
            return Err(LockRowError::MissingColumn {
                family: row.kind,
                column: "name".to_string(),
            }
            .into());
        };
        members.push(LockMemberRow {
            kind: row.kind,
            name,
        });
    }
    Ok((declarations, members))
}

/// Parse lock `text` as TOML, labelling a failure with `path`.
fn parse_lock_text(path: &Path, text: &str) -> Result<DocumentMut, DriftError> {
    text.parse::<DocumentMut>()
        .map_err(|source| DriftError::LockParse {
            path: path.to_path_buf(),
            source,
        })
}

/// Extract the declaration families off a parsed lock's `[declaration]` table. A
/// present row that fails its lift — a required column absent, a column the wrong type,
/// a malformed nested element — is a [`LockRowError`]; an absent family or an absent
/// optional column is legitimate absence.
///
/// The face a caller holding a parsed lock takes instead of re-reading it:
/// [`crate::gate`] derives its committed declarations off the one document
/// [`read_lock_document`] handed it.
///
/// # Errors
///
/// Returns a [`LockRowError`] naming the family of the first present-but-malformed row.
pub(crate) fn declarations_from_doc(doc: &DocumentMut) -> Result<Declarations, LockRowError> {
    let Some(table) = doc.get(DECLARATION_TABLE).and_then(Item::as_table_like) else {
        return Ok(Declarations::default());
    };
    Ok(Declarations {
        kinds: family(table, "kind", KindFactRow::from_table)?,
        clauses: family(table, "clause", ClauseRow::from_table)?,
        requirements: family(table, "requirement", RequirementRow::from_table)?,
        assembly: family(table, "assembly", AssemblyFactRow::from_table)?,
        satisfies: family(table, "satisfies", SatisfiesRow::from_table)?,
        mentions: family(table, "mention", MentionRow::from_table)?,
        runs: family(table, "runs", RunsRow::from_table)?,
        // Includes are seam-inbound only — lowered to the fingerprinted `include` source
        // dependency at emit, never written into this declaration table, so a lock
        // round-trip reads none.
        includes: Vec::new(),
        // Declared inputs are seam-inbound only — lowered to the fingerprinted `input`
        // source dependency at emit, never written into this declaration table, so a lock
        // round-trip reads none.
        inputs: Vec::new(),
        // Path claims ride the lock's own `claim` family, never this seam-inbound one.
        path_claims: Vec::new(),
        // Loaded modules are seam-inbound only, lowered to the `module` source dependency.
        modules: Vec::new(),
        typecheck: typecheck_from_table(table)?,
        nested_members: family(table, "nested_member", NestedMemberRow::from_table)?,
        registrations: family(table, "registration", RegistrationRow::from_table)?,
        // Settings residue is seam-inbound only — folded into its manifest's opaque residue
        // at emit, never written into this declaration table, so a lock round-trip reads none.
        settings: Vec::new(),
        areas: family(table, AREA_FAMILY, AreaRow::from_table)?,
        patterns: family(table, PATTERN_FAMILY, PatternRow::from_table)?,
        member_sources: family(table, MEMBER_SOURCE_FAMILY, MemberSourceRow::from_table)?,
    })
}

/// The single-row family carrying the program's declared typecheck —
/// `[declaration.typecheck]`, one table, since a program declares one typecheck.
const TYPECHECK_FAMILY: &str = "typecheck";

/// Read the locked `[declaration.typecheck]` row — absent is `None`, a present value that
/// is not a table, or a table missing a column, is a [`LockRowError`].
fn typecheck_from_table(table: &dyn TableLike) -> Result<Option<TypecheckRow>, LockRowError> {
    let Some(item) = table.get(TYPECHECK_FAMILY) else {
        return Ok(None);
    };
    let row = item.as_table().ok_or_else(|| LockRowError::RowShape {
        family: TYPECHECK_FAMILY.to_string(),
    })?;
    Ok(Some(TypecheckRow {
        tool: req_str(row, "tool").map_err(|err| err.at(TYPECHECK_FAMILY))?,
        project: req_str(row, "project").map_err(|err| err.at(TYPECHECK_FAMILY))?,
    }))
}

impl TypecheckRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("tool", value(self.tool.clone()));
        table.insert("project", value(self.project.clone()));
        table
    }
}

/// Push a family's rows as an `[[declaration.<key>]]` array-of-tables, but only when
/// non-empty (an empty array vanishes on the toml round-trip).
fn insert_family(table: &mut Table, key: &str, rows: impl Iterator<Item = Table>) {
    let mut array = ArrayOfTables::new();
    for row in rows {
        array.push(row);
    }
    if !array.is_empty() {
        table.insert(key, Item::ArrayOfTables(array));
    }
}

/// Read one `[[declaration.<key>]]` family off the lock's declaration table, parsing each
/// present row through `parse`. An absent family is empty; a present family that is not
/// an array of tables, or one whose row fails its lift, is a [`LockRowError`] naming the
/// family.
fn family<T>(
    table: &dyn TableLike,
    key: &str,
    parse: impl Fn(&Table) -> Result<T, RowError>,
) -> Result<Vec<T>, LockRowError> {
    let Some(item) = table.get(key) else {
        return Ok(Vec::new());
    };
    let array = item
        .as_array_of_tables()
        .ok_or_else(|| LockRowError::FamilyShape {
            family: key.to_string(),
        })?;
    array
        .iter()
        .map(|row| parse(row).map_err(|err| err.at(key)))
        .collect()
}

/// A required string column — absent or non-string is a [`RowError`].
fn req_str(table: &dyn TableLike, column: &str) -> Result<String, RowError> {
    opt_str(table, column)?.ok_or_else(|| RowError::missing(column))
}

/// An optional string column — absent is `Ok(None)`, a present non-string is a [`RowError`].
fn opt_str(table: &dyn TableLike, column: &str) -> Result<Option<String>, RowError> {
    match table.get(column) {
        None => Ok(None),
        Some(item) => item
            .as_str()
            .map(|text| Some(text.to_string()))
            .ok_or_else(|| RowError::wrong(column, "string")),
    }
}

/// An optional boolean column — absent is `Ok(None)`, a present non-boolean is a [`RowError`].
fn opt_bool(table: &dyn TableLike, column: &str) -> Result<Option<bool>, RowError> {
    match table.get(column) {
        None => Ok(None),
        Some(item) => item
            .as_bool()
            .map(Some)
            .ok_or_else(|| RowError::wrong(column, "boolean")),
    }
}

/// An optional array-of-strings column — absent is `Ok(None)`; a present non-array, or one
/// carrying a non-string element, is a [`RowError`] (a tolerant row, never a tolerant element).
fn opt_str_array(table: &dyn TableLike, column: &str) -> Result<Option<Vec<String>>, RowError> {
    let Some(item) = table.get(column) else {
        return Ok(None);
    };
    let array = item
        .as_array()
        .ok_or_else(|| RowError::wrong(column, "array"))?;
    let mut out = Vec::with_capacity(array.len());
    for element in array.iter() {
        out.push(
            element
                .as_str()
                .ok_or_else(|| RowError::wrong(column, "array of strings"))?
                .to_string(),
        );
    }
    Ok(Some(out))
}

/// An optional string-array column that also reads a bare string as the one-element
/// array it means — absent is `Ok(None)`, any other shape a [`RowError`].
///
/// Two columns read this way, `value_type` and `locus_glob`, and the tolerance is a
/// version skew, not a spelling choice: an engine that predates the `type` predicate's
/// set widening wrote one lattice name as a bare string, and one that predates a locus
/// taking several templates wrote its one template so; either row means exactly the
/// one-element set. Reading it is what an upgraded engine owes a lock a prior version committed;
/// the next `emit` writes the file whole in the canonical array form, so the tolerance
/// never becomes a second spelling temper itself emits.
fn opt_str_or_str_array(
    table: &dyn TableLike,
    column: &str,
) -> Result<Option<Vec<String>>, RowError> {
    match table.get(column).and_then(Item::as_str) {
        Some(one) => Ok(Some(vec![one.to_string()])),
        None => opt_str_array(table, column),
    }
}

/// An optional nested table column — absent is `Ok(None)`, a present non-table is a [`RowError`].
fn opt_table<'a>(
    table: &'a dyn TableLike,
    column: &str,
) -> Result<Option<&'a dyn TableLike>, RowError> {
    match table.get(column) {
        None => Ok(None),
        Some(item) => item
            .as_table_like()
            .map(Some)
            .ok_or_else(|| RowError::wrong(column, "table")),
    }
}

/// The column names a lock written before the locus columns took the locus's own name
/// spelled them in. Read-only, a version skew exactly like [`opt_str_or_str_array`]'s:
/// an upgraded engine still reads the lock a prior version committed, and the next
/// `emit` writes `locus_root`/`locus_glob` whole, so the prior names are never a second
/// spelling temper itself writes.
const PRIOR_LOCUS_ROOT: &str = "governs_root";
/// See [`PRIOR_LOCUS_ROOT`].
const PRIOR_LOCUS_GLOB: &str = "governs_glob";

impl KindFactRow {
    /// The row's one `governs` template, when it declares exactly one — the shape a locus
    /// naming a single file (a registration kind's manifest) has.
    #[must_use]
    pub fn sole_glob(&self) -> Option<&str> {
        match self.locus_glob.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("name", value(self.name.clone()));
        if let Some(provider) = &self.provider {
            table.insert("provider", value(provider.clone()));
        }
        if let Some(base) = &self.base {
            table.insert("base", value(base.clone()));
        }
        if let Some(root) = &self.locus_root {
            table.insert("locus_root", value(root.clone()));
        }
        if !self.locus_glob.is_empty() {
            table.insert("locus_glob", value(string_array(&self.locus_glob)));
        }
        if let Some(commitment) = &self.commitment {
            table.insert("commitment", value(commitment.clone()));
        }
        if !self.exclude.is_empty() {
            table.insert("exclude", value(string_array(&self.exclude)));
        }
        if !self.absence_gate.is_empty() {
            table.insert(
                "absence_gate",
                value(absence_gate_array(&self.absence_gate)),
            );
        }
        if !self.leniency.is_empty() {
            table.insert("leniency", value(string_array(&self.leniency)));
        }
        if let Some(format) = &self.format {
            table.insert("format", value(format.clone()));
        }
        if let Some(unit_shape) = &self.unit_shape {
            table.insert("unit_shape", value(unit_shape.clone()));
        }
        if !self.registration.is_empty() {
            table.insert("registration", value(string_array(&self.registration)));
        }
        if !self.templates.is_empty() {
            table.insert("templates", value(template_array(&self.templates)));
        }
        if let Some(content) = &self.content {
            table.insert("content", value(content_table(content)));
        }
        if let Some(shape) = &self.shape {
            table.insert("shape", value(shape.clone()));
        }
        if !self.leaves.is_empty() {
            table.insert("leaves", value(string_array(&self.leaves)));
        }
        if let Some(address) = &self.collection_address {
            table.insert(
                "collection_address",
                value(collection_address_table(address)),
            );
        }
        if let Some(guidance) = &self.guidance {
            table.insert("guidance", value(guidance.clone()));
        }
        if let Some(cite) = &self.cite {
            table.insert("cite", value(cite.clone()));
        }
        if !self.field_guidance.is_empty() {
            let mut counsel = InlineTable::new();
            for (field, guidance) in &self.field_guidance {
                counsel.insert(field, Value::from(guidance.clone()));
            }
            table.insert("field_guidance", value(counsel));
        }
        if !self.ceded.is_empty() {
            table.insert("ceded", value(cede_array(&self.ceded)));
        }
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            name: req_str(table, "name")?,
            provider: opt_str(table, "provider")?,
            base: opt_str(table, "base")?,
            locus_root: match opt_str(table, "locus_root")? {
                Some(root) => Some(root),
                None => opt_str(table, PRIOR_LOCUS_ROOT)?,
            },
            locus_glob: match opt_str_or_str_array(table, "locus_glob")? {
                Some(globs) => globs,
                None => opt_str_or_str_array(table, PRIOR_LOCUS_GLOB)?.unwrap_or_default(),
            },
            commitment: opt_str(table, "commitment")?,
            exclude: opt_str_array(table, "exclude")?.unwrap_or_default(),
            absence_gate: absence_gates_from_table(table)?,
            leniency: opt_str_array(table, "leniency")?.unwrap_or_default(),
            format: opt_str(table, "format")?,
            unit_shape: opt_str(table, "unit_shape")?,
            registration: opt_str_array(table, "registration")?.unwrap_or_default(),
            templates: templates_from_table(table)?,
            content: match opt_table(table, "content")? {
                Some(content) => Some(content_from_table(content)?),
                None => None,
            },
            shape: opt_str(table, "shape")?,
            leaves: opt_str_array(table, "leaves")?.unwrap_or_default(),
            collection_address: match opt_table(table, "collection_address")? {
                Some(address) => Some(collection_address_from_table(address)?),
                None => None,
            },
            guidance: opt_str(table, "guidance")?,
            cite: opt_str(table, "cite")?,
            field_guidance: field_guidance_from_table(table)?,
            ceded: cedes_from_table(table)?,
        })
    }

    #[cfg(test)]
    fn round_trip_through_table(&self) -> Result<Self, RowError> {
        let table = self.to_table();
        Self::from_table(&table)
    }
}

/// Build a [`KindFactRow`]'s `templates` column's wire form: an array carrying one
/// inline table per declared template — the child `kind`, plus a file layer's `path`
/// pattern when declared — the same array-of-inline-tables discipline the `content`
/// column's regions take.
fn template_array(templates: &[TemplateRow]) -> Array {
    let mut array = Array::new();
    for template in templates {
        let mut inline = InlineTable::new();
        inline.insert("kind", Value::from(template.kind.clone()));
        if let Some(path) = &template.path {
            inline.insert("path", Value::from(path.clone()));
        }
        array.push(Value::InlineTable(inline));
    }
    array
}

/// Build a [`KindFactRow`]'s `absence_gate` column's wire form: one
/// `{ template, absent }` inline table per gate, in declared order.
fn absence_gate_array(gates: &[AbsenceGateRow]) -> Array {
    let mut array = Array::new();
    for gate in gates {
        let mut inline = InlineTable::new();
        inline.insert("template", Value::from(gate.template.clone()));
        inline.insert("absent", Value::Array(string_array(&gate.absent)));
        array.push(Value::InlineTable(inline));
    }
    array
}

/// Read an `absence_gate` column back off its array — absent is no gate; a present
/// non-array, a non-table element, or an element missing either column is a [`RowError`].
fn absence_gates_from_table(table: &dyn TableLike) -> Result<Vec<AbsenceGateRow>, RowError> {
    let Some(item) = table.get("absence_gate") else {
        return Ok(Vec::new());
    };
    let array = item
        .as_array()
        .ok_or_else(|| RowError::wrong("absence_gate", "array"))?;
    array
        .iter()
        .map(|element| {
            let inline = element
                .as_inline_table()
                .ok_or_else(|| RowError::wrong("absence_gate", "array of tables"))?;
            Ok(AbsenceGateRow {
                template: req_str(inline, "template")?,
                absent: opt_str_array(inline, "absent")?
                    .ok_or_else(|| RowError::wrong("absent", "array of strings"))?,
            })
        })
        .collect()
}

/// Build a [`KindFactRow`]'s `ceded` column's wire form: one `{ to, pattern }` inline
/// table per recorded resolution, in resolution order.
fn cede_array(cedes: &[CedeRow]) -> Array {
    let mut array = Array::new();
    for cede in cedes {
        let mut inline = InlineTable::new();
        inline.insert("to", Value::from(cede.to.clone()));
        inline.insert("pattern", Value::from(cede.pattern.clone()));
        array.push(Value::InlineTable(inline));
    }
    array
}

/// Read a `ceded` column back off its array — absent is no resolution; a present
/// non-array, a non-table element, or an element missing either column is a [`RowError`].
fn cedes_from_table(table: &dyn TableLike) -> Result<Vec<CedeRow>, RowError> {
    let Some(item) = table.get("ceded") else {
        return Ok(Vec::new());
    };
    let array = item
        .as_array()
        .ok_or_else(|| RowError::wrong("ceded", "array"))?;
    array
        .iter()
        .map(|element| {
            let inline = element
                .as_inline_table()
                .ok_or_else(|| RowError::wrong("ceded", "array of tables"))?;
            Ok(CedeRow {
                to: req_str(inline, "to")?,
                pattern: req_str(inline, "pattern")?,
            })
        })
        .collect()
}

/// Read a `field_guidance` column back off its table — an absent column counsels no
/// field; a present non-table or a non-string counsel is a [`RowError`].
fn field_guidance_from_table(table: &dyn TableLike) -> Result<BTreeMap<String, String>, RowError> {
    let Some(item) = table.get("field_guidance") else {
        return Ok(BTreeMap::new());
    };
    let counsel = item
        .as_table_like()
        .ok_or_else(|| RowError::wrong("field_guidance", "table"))?;
    counsel
        .iter()
        .map(|(field, guidance)| {
            guidance
                .as_str()
                .map(|text| (field.to_string(), text.to_string()))
                .ok_or_else(|| RowError::wrong("field_guidance", "table of strings"))
        })
        .collect()
}

/// Read a `templates` column back off its array — an absent column is an empty set; a
/// present non-array, an element outside both spellings, or a template missing its
/// required `kind` is a [`RowError`], the required-column discipline the rest of the row
/// family holds.
///
/// Two spellings read: the canonical `{ kind = "…", path = "…" }` inline table, and a
/// bare `"…"` string an older engine wrote for a path-less template. The string is the
/// same fact, losslessly — a path-less template is exactly what an admitted embedded
/// kind mints — so it normalizes at read and the next emit rewrites the column
/// canonically; the committed file is never patched in place. An element that is
/// neither is a row no SDK version could have emitted, and still refuses loud.
fn templates_from_table(table: &dyn TableLike) -> Result<Vec<TemplateRow>, RowError> {
    let Some(item) = table.get("templates") else {
        return Ok(Vec::new());
    };
    let array = item
        .as_array()
        .ok_or_else(|| RowError::wrong("templates", "array"))?;
    let mut out = Vec::with_capacity(array.len());
    for element in array.iter() {
        if let Some(kind) = element.as_str() {
            out.push(TemplateRow {
                kind: kind.to_string(),
                path: None,
            });
            continue;
        }
        let inline = element
            .as_inline_table()
            .ok_or_else(|| RowError::wrong("templates", "array of tables or strings"))?;
        out.push(TemplateRow {
            kind: req_str(inline, "kind")?,
            path: opt_str(inline, "path")?,
        });
    }
    Ok(out)
}

/// An `edge` fact's `to` column, read across both spellings a committed lock can carry:
/// the array a current emit writes, and the bare string a pre-set lock wrote — the
/// lossless spelling of the one-element set, read as `["<kind>"]`. The file is never
/// patched; the next emit rewrites it whole in the canonical array form.
///
/// Absent is `Ok(None)` — the column stays optional on the row, and an `edge` fact that
/// omits it is `crate::main`'s required-column refusal, not this reader's. A present
/// `to` that is neither a string nor an array of strings is a [`RowError`], so the gate
/// stays tight against a genuinely corrupt lock rather than tolerant of any shape.
fn edge_to_from_table(table: &dyn TableLike) -> Result<Option<Vec<String>>, RowError> {
    let Some(item) = table.get("to") else {
        return Ok(None);
    };
    if let Some(kind) = item.as_str() {
        return Ok(Some(vec![kind.to_string()]));
    }
    opt_str_array(table, "to")
}

/// Build a [`KindFactRow`]'s `collection_address` column's wire form: a `{ key_path =
/// "…", entry_shape = "…" }` inline table, both columns written whenever the address is
/// declared.
fn collection_address_table(address: &CollectionAddressRow) -> InlineTable {
    let mut table = InlineTable::new();
    table.insert("key_path", Value::from(address.key_path.clone()));
    table.insert("entry_shape", Value::from(address.entry_shape.clone()));
    table
}

/// Read a `collection_address` column back off its inline table — a missing `key_path` or
/// `entry_shape` is a [`RowError`], the same required-column discipline the rest of the row
/// family holds.
fn collection_address_from_table(table: &dyn TableLike) -> Result<CollectionAddressRow, RowError> {
    Ok(CollectionAddressRow {
        key_path: req_str(table, "key_path")?,
        entry_shape: req_str(table, "entry_shape")?,
    })
}

/// Build a [`KindFactRow`]'s `content` column's wire form: a `{ regions = [...] }` inline
/// table whose array carries one inline table per region, each an order-preserving
/// discriminator + optional columns — the same array-of-inline-tables discipline a
/// [`NestedMemberRow`]'s `collections` column takes.
fn content_table(content: &LayoutRow) -> InlineTable {
    let mut regions = Array::new();
    for region in &content.regions {
        let mut inline = InlineTable::new();
        inline.insert("region", Value::from(region.region.clone()));
        if let Some(import) = &region.import {
            inline.insert("import", Value::from(import.clone()));
        }
        if let Some(slot) = &region.slot {
            inline.insert("slot", Value::from(slot.clone()));
        }
        if let Some(member_kind) = &region.member_kind {
            inline.insert("member_kind", Value::from(member_kind.clone()));
        }
        if let Some(key) = &region.key {
            inline.insert("key", Value::from(key.clone()));
        }
        regions.push(Value::InlineTable(inline));
    }
    let mut table = InlineTable::new();
    table.insert("regions", Value::Array(regions));
    table
}

/// Read a `content` column back off its inline table — an absent `regions` array is
/// empty; a present non-array, a non-inline-table element, or a region missing its
/// required `region` discriminator is a [`RowError`].
fn content_from_table(table: &dyn TableLike) -> Result<LayoutRow, RowError> {
    let regions = match table.get("regions") {
        None => Vec::new(),
        Some(item) => {
            let array = item
                .as_array()
                .ok_or_else(|| RowError::wrong("regions", "array"))?;
            let mut out = Vec::with_capacity(array.len());
            for element in array.iter() {
                let inline = element
                    .as_inline_table()
                    .ok_or_else(|| RowError::wrong("regions", "array of tables"))?;
                out.push(LayoutRegionRow {
                    region: req_str(inline, "region")?,
                    import: opt_str(inline, "import")?,
                    slot: opt_str(inline, "slot")?,
                    member_kind: opt_str(inline, "member_kind")?,
                    key: opt_str(inline, "key")?,
                });
            }
            out
        }
    };
    Ok(LayoutRow { regions })
}

impl ClauseRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        if let Some(id) = &self.id {
            table.insert("id", value(id.clone()));
        }
        if let Some(kind) = &self.kind {
            table.insert("kind", value(kind.clone()));
        }
        table.insert("predicate", value(self.predicate.clone()));
        if let Some(field) = &self.field {
            table.insert("field", value(field.clone()));
        }
        table.insert("severity", value(self.severity.clone()));
        if let Some(guidance) = &self.guidance {
            table.insert("guidance", value(guidance.clone()));
        }
        if let Some(cite) = &self.cite {
            table.insert("cite", value(cite.clone()));
        }
        if let Some(count) = &self.count {
            table.insert("count", value(count_bound_table(count)));
        }
        if let Some(target) = &self.target {
            table.insert("target", value(target.clone()));
        }
        if let Some(degree) = &self.degree {
            table.insert("degree", value(degree_bound_table(degree)));
        }
        if let Some(fields) = &self.fields {
            table.insert("fields", value(string_array(fields)));
        }
        if let Some(gate) = &self.gate {
            table.insert("gate", value(gate.clone()));
        }
        if let Some(value_type) = &self.value_type {
            table.insert("value_type", value(string_array(value_type)));
        }
        if let Some(shape) = &self.shape {
            table.insert("shape", value(shape.clone()));
        }
        if let Some(bound) = &self.bound {
            table.insert("bound", value(bound_table(bound)));
        }
        if let Some(unit) = &self.unit {
            table.insert("unit", value(unit.clone()));
        }
        if let Some(charset) = &self.charset {
            table.insert("charset", value(charset_table(charset)));
        }
        if let Some(keys) = &self.keys {
            table.insert("keys", value(string_array(keys)));
        }
        if let Some(values) = &self.values {
            table.insert("values", value(string_array(values)));
        }
        if let Some(range) = &self.range {
            table.insert("range", value(range_bound_table(range)));
        }
        if let Some(section) = &self.section {
            table.insert("section", value(section_contains_table(section)));
        }
        if let Some(sections) = &self.sections {
            table.insert("sections", value(string_array(sections)));
        }
        if let Some(guard_predicate) = &self.guard_predicate {
            table.insert("guard_predicate", value(guard_predicate.clone()));
        }
        if let Some(body) = &self.body {
            let mut array = ArrayOfTables::new();
            for row in body {
                array.push(row.to_table());
            }
            table.insert("body", Item::ArrayOfTables(array));
        }
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            // Required on the way in: emit stamps every row it writes, so a committed
            // row with no id is a corrupt lock, never a row to judge unaddressably. A
            // lock an older engine wrote spells the same column `label`; it reads as the
            // same fact and the next emit rewrites it as `id`.
            id: Some(match opt_str(table, "id")? {
                Some(id) => id,
                None => opt_str(table, "label")?.ok_or_else(|| RowError::missing("id"))?,
            }),
            kind: opt_str(table, "kind")?,
            predicate: req_str(table, "predicate")?,
            field: opt_str(table, "field")?,
            severity: req_str(table, "severity")?,
            guidance: opt_str(table, "guidance")?,
            cite: opt_str(table, "cite")?,
            count: match opt_table(table, "count")? {
                Some(count) => Some(count_bound_from_table(count)?),
                None => None,
            },
            target: opt_str(table, "target")?,
            degree: match opt_table(table, "degree")? {
                Some(degree) => Some(degree_bound_from_table(degree)?),
                None => None,
            },
            fields: opt_str_array(table, "fields")?,
            gate: opt_str(table, "gate")?,
            value_type: opt_str_or_str_array(table, "value_type")?,
            shape: opt_str(table, "shape")?,
            bound: match opt_table(table, "bound")? {
                Some(bound) => Some(bound_from_table(bound)?),
                None => None,
            },
            unit: opt_str(table, "unit")?,
            charset: match opt_table(table, "charset")? {
                Some(charset) => Some(charset_from_table(charset)?),
                None => None,
            },
            keys: opt_str_array(table, "keys")?,
            values: opt_str_array(table, "values")?,
            range: match opt_table(table, "range")? {
                Some(range) => Some(range_bound_from_table(range)?),
                None => None,
            },
            section: match opt_table(table, "section")? {
                Some(section) => Some(section_contains_from_table(section)?),
                None => None,
            },
            sections: opt_str_array(table, "sections")?,
            guard_predicate: opt_str(table, "guard_predicate")?,
            body: match table.get("body") {
                None => None,
                Some(item) => {
                    let array = item
                        .as_array_of_tables()
                        .ok_or_else(|| RowError::wrong("body", "array of tables"))?;
                    Some(
                        array
                            .iter()
                            .map(ClauseRow::from_table)
                            .collect::<Result<Vec<_>, _>>()?,
                    )
                }
            },
        })
    }
}

impl RequirementRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("name", value(self.name.clone()));
        if let Some(kind) = &self.kind {
            table.insert("kind", value(kind.clone()));
        }
        table.insert("required", value(self.required));
        if !self.clauses.is_empty() {
            let mut array = ArrayOfTables::new();
            for clause in &self.clauses {
                array.push(clause.to_table());
            }
            table.insert("clauses", Item::ArrayOfTables(array));
        }
        if let Some(verifier) = &self.verifier {
            table.insert("verifier", value(verifier_table(verifier)));
        }
        if let Some(prose) = &self.prose {
            table.insert("prose", value(prose.clone()));
        }
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            name: req_str(table, "name")?,
            kind: opt_str(table, "kind")?,
            required: opt_bool(table, "required")?.unwrap_or_else(required_by_default),
            clauses: match table.get("clauses") {
                None => Vec::new(),
                Some(item) => {
                    let array = item
                        .as_array_of_tables()
                        .ok_or_else(|| RowError::wrong("clauses", "array of tables"))?;
                    array
                        .iter()
                        .map(ClauseRow::from_table)
                        .collect::<Result<Vec<_>, _>>()?
                }
            },
            verifier: match opt_table(table, "verifier")? {
                Some(verifier) => Some(verifier_from_table(verifier)?),
                None => None,
            },
            prose: opt_str(table, "prose")?,
        })
    }
}

/// Serialize a requirement's typed verifier to its species sub-table — `species`
/// tags the variant, then the variant's own payload column (`path` / `events` / `prose`). The
/// same spelling the serde reader lifts the SDK-emitted JSON through, so the lock and
/// the seam agree byte-for-byte.
fn verifier_table(verifier: &crate::compose::Verifier) -> InlineTable {
    use crate::compose::Verifier;
    let mut table = InlineTable::new();
    match verifier {
        Verifier::Script { path } => {
            table.insert("species", Value::from("script"));
            table.insert("path", Value::from(path.clone()));
        }
        Verifier::Telemetry { events } => {
            table.insert("species", Value::from("telemetry"));
            table.insert("events", Value::Array(string_array(events)));
        }
        Verifier::Review { prose } => {
            table.insert("species", Value::from("review"));
            table.insert("prose", Value::from(prose.clone()));
        }
    }
    table
}

/// Read a verifier back off its species sub-table — an absent or unknown `species`,
/// or a variant missing its payload column, is a [`RowError`] (the lock is
/// tool-written, so a shape the closed species set cannot admit is a corrupt lock).
fn verifier_from_table(table: &dyn TableLike) -> Result<crate::compose::Verifier, RowError> {
    use crate::compose::Verifier;
    match req_str(table, "species")?.as_str() {
        "script" => Ok(Verifier::Script {
            path: req_str(table, "path")?,
        }),
        "telemetry" => Ok(Verifier::Telemetry {
            events: opt_str_array(table, "events")?.unwrap_or_default(),
        }),
        "review" => Ok(Verifier::Review {
            prose: req_str(table, "prose")?,
        }),
        _ => Err(RowError::wrong(
            "species",
            "`script`, `telemetry`, or `review`",
        )),
    }
}

/// An optional integer column as a `usize` — absent is `Ok(None)`; a present non-integer
/// or negative value is a [`RowError`].
fn opt_usize(table: &dyn TableLike, column: &str) -> Result<Option<usize>, RowError> {
    let Some(item) = table.get(column) else {
        return Ok(None);
    };
    let raw = item
        .as_integer()
        .ok_or_else(|| RowError::wrong(column, "integer"))?;
    let n = usize::try_from(raw).map_err(|_| RowError::wrong(column, "non-negative integer"))?;
    Ok(Some(n))
}

/// A required integer column as a `usize` — absent is a missing-column [`RowError`].
fn req_usize(table: &dyn TableLike, column: &str) -> Result<usize, RowError> {
    opt_usize(table, column)?.ok_or_else(|| RowError::missing(column))
}

/// A required numeric column as an `f64` — a TOML integer widens to float so an authored
/// `1` reads the same as `1.0`. Absent is a missing-column [`RowError`]; a present
/// non-numeric value is a wrong-type one.
fn req_f64(table: &dyn TableLike, column: &str) -> Result<f64, RowError> {
    let item = table.get(column).ok_or_else(|| RowError::missing(column))?;
    if let Some(float) = item.as_float() {
        Ok(float)
    } else if let Some(int) = item.as_integer() {
        Ok(int as f64)
    } else {
        Err(RowError::wrong(column, "number"))
    }
}

fn range_bound_table(range: &RangeBoundRow) -> InlineTable {
    let mut table = InlineTable::new();
    table.insert("min", Value::from(range.min));
    table.insert("max", Value::from(range.max));
    table
}

fn range_bound_from_table(table: &dyn TableLike) -> Result<RangeBoundRow, RowError> {
    Ok(RangeBoundRow {
        min: req_f64(table, "min")?,
        max: req_f64(table, "max")?,
    })
}

fn section_contains_table(section: &SectionContainsRow) -> InlineTable {
    let mut table = InlineTable::new();
    table.insert("heading", Value::from(section.heading.clone()));
    table.insert("marker", Value::from(section.marker.clone()));
    table
}

fn section_contains_from_table(table: &dyn TableLike) -> Result<SectionContainsRow, RowError> {
    Ok(SectionContainsRow {
        heading: req_str(table, "heading")?,
        marker: req_str(table, "marker")?,
    })
}

fn count_bound_table(count: &CountBoundRow) -> InlineTable {
    let mut table = InlineTable::new();
    table.insert(
        "min",
        Value::from(i64::try_from(count.min).unwrap_or(i64::MAX)),
    );
    table.insert(
        "max",
        Value::from(i64::try_from(count.max).unwrap_or(i64::MAX)),
    );
    table
}

fn count_bound_from_table(table: &dyn TableLike) -> Result<CountBoundRow, RowError> {
    Ok(CountBoundRow {
        min: req_usize(table, "min")?,
        max: req_usize(table, "max")?,
    })
}

fn degree_bound_table(degree: &DegreeBoundRow) -> InlineTable {
    let mut table = InlineTable::new();
    if let Some(incoming) = &degree.incoming {
        table.insert("incoming", Value::InlineTable(edge_bound_table(incoming)));
    }
    if let Some(outgoing) = &degree.outgoing {
        table.insert("outgoing", Value::InlineTable(edge_bound_table(outgoing)));
    }
    table
}

fn degree_bound_from_table(table: &dyn TableLike) -> Result<DegreeBoundRow, RowError> {
    Ok(DegreeBoundRow {
        incoming: match opt_table(table, "incoming")? {
            Some(incoming) => Some(edge_bound_from_table(incoming)?),
            None => None,
        },
        outgoing: match opt_table(table, "outgoing")? {
            Some(outgoing) => Some(edge_bound_from_table(outgoing)?),
            None => None,
        },
    })
}

fn edge_bound_table(bound: &EdgeBoundRow) -> InlineTable {
    let mut table = InlineTable::new();
    if let Some(min) = bound.min {
        table.insert("min", Value::from(i64::try_from(min).unwrap_or(i64::MAX)));
    }
    if let Some(max) = bound.max {
        table.insert("max", Value::from(i64::try_from(max).unwrap_or(i64::MAX)));
    }
    table
}

fn edge_bound_from_table(table: &dyn TableLike) -> Result<EdgeBoundRow, RowError> {
    Ok(EdgeBoundRow {
        min: opt_usize(table, "min")?,
        max: opt_usize(table, "max")?,
    })
}

fn bound_table(bound: &BoundRow) -> InlineTable {
    let mut table = InlineTable::new();
    if let Some(min) = bound.min {
        table.insert("min", Value::from(i64::try_from(min).unwrap_or(i64::MAX)));
    }
    if let Some(max) = bound.max {
        table.insert("max", Value::from(i64::try_from(max).unwrap_or(i64::MAX)));
    }
    if let Some(entry) = bound.entry {
        table.insert(
            "entry",
            Value::from(i64::try_from(entry).unwrap_or(i64::MAX)),
        );
    }
    table
}

fn bound_from_table(table: &dyn TableLike) -> Result<BoundRow, RowError> {
    Ok(BoundRow {
        min: opt_usize(table, "min")?,
        max: opt_usize(table, "max")?,
        entry: opt_usize(table, "entry")?,
    })
}

fn charset_table(charset: &CharsetRow) -> InlineTable {
    let mut table = InlineTable::new();
    if !charset.ranges.is_empty() {
        table.insert("ranges", Value::Array(string_array(&charset.ranges)));
    }
    if let Some(chars) = &charset.chars {
        table.insert("chars", Value::from(chars.clone()));
    }
    if let Some(negated) = charset.negated {
        table.insert("negated", Value::from(negated));
    }
    if let Some(position) = &charset.position {
        table.insert("position", Value::from(position.clone()));
    }
    table
}

fn charset_from_table(table: &dyn TableLike) -> Result<CharsetRow, RowError> {
    Ok(CharsetRow {
        ranges: opt_str_array(table, "ranges")?.unwrap_or_default(),
        chars: opt_str(table, "chars")?,
        negated: opt_bool(table, "negated")?,
        position: opt_str(table, "position")?,
    })
}

/// Build a TOML array off owned strings — the `keys`/`values`/charset-`ranges`
/// columns' wire form.
fn string_array(values: &[String]) -> Array {
    let mut array = Array::new();
    for value in values {
        array.push(value.clone());
    }
    array
}

impl AssemblyFactRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("fact", value(self.fact.clone()));
        if let Some(value_col) = &self.value {
            table.insert("value", value(value_col.clone()));
        }
        if let Some(from) = &self.from {
            table.insert("from", value(from.clone()));
        }
        if let Some(field) = &self.field {
            table.insert("field", value(field.clone()));
        }
        if let Some(to) = &self.to {
            table.insert("to", value(Array::from_iter(to.iter().cloned())));
        }
        if let Some(provided) = &self.provided {
            table.insert(
                "provided",
                value(Array::from_iter(provided.iter().cloned())),
            );
        }
        if let Some(member) = &self.member {
            table.insert("member", value(member.clone()));
        }
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            fact: req_str(table, "fact")?,
            value: opt_str(table, "value")?,
            from: opt_str(table, "from")?,
            field: opt_str(table, "field")?,
            to: edge_to_from_table(table)?,
            provided: opt_str_array(table, "provided")?,
            member: opt_str(table, "member")?,
        })
    }
}

impl SatisfiesRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("member", value(self.member.clone()));
        table.insert("requirement", value(self.requirement.clone()));
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            member: req_str(table, "member")?,
            requirement: req_str(table, "requirement")?,
        })
    }
}

impl MentionRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("member", value(self.member.clone()));
        table.insert("target", value(self.target.clone()));
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            member: req_str(table, "member")?,
            target: req_str(table, "target")?,
        })
    }
}

/// The lock family carrying the playbook areas — `[[declaration.area]]`.
const AREA_FAMILY: &str = "area";

impl AreaRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("rule", value(self.rule.clone()));
        table.insert("paths", value(string_array(&self.paths)));
        if let Some(mode) = self.mode {
            table.insert("mode", value(mode.as_str()));
        }
        if let Some(skill) = &self.precondition {
            table.insert("precondition", value(skill.clone()));
        }
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        let mode = match opt_str(table, "mode")? {
            None => None,
            Some(mode) => Some(match mode.as_str() {
                "point" => AreaMode::Point,
                "refuse" => AreaMode::Refuse,
                _ => return Err(RowError::vocabulary("mode", mode)),
            }),
        };
        let precondition = opt_str(table, "precondition")?;
        // An area binds an edit only through one of the two, so a row naming neither is
        // malformed rather than an area that does nothing.
        if mode.is_none() && precondition.is_none() {
            return Err(RowError::missing("mode"));
        }
        Ok(Self {
            rule: req_str(table, "rule")?,
            paths: opt_str_array(table, "paths")?.ok_or_else(|| RowError::missing("paths"))?,
            mode,
            precondition,
        })
    }
}

/// The lock family carrying the declared patterns — `[[declaration.pattern]]`.
const PATTERN_FAMILY: &str = "pattern";

impl PatternRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("id", value(self.id.clone()));
        table.insert("title", value(self.title.clone()));
        if !self.area.is_empty() {
            table.insert("area", value(string_array(&self.area)));
        }
        let mut members = ArrayOfTables::new();
        for row in &self.members {
            let mut member = Table::new();
            member.insert("member", value(row.member.clone()));
            member.insert("surface", value(row.surface.clone()));
            members.push(member);
        }
        table.insert("members", Item::ArrayOfTables(members));
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        let members = table
            .get("members")
            .ok_or_else(|| RowError::missing("members"))?
            .as_array_of_tables()
            .ok_or_else(|| RowError::wrong("members", "array of tables"))?
            .iter()
            .map(|member| {
                Ok(PatternMemberRow {
                    member: req_str(member, "member")?,
                    surface: req_str(member, "surface")?,
                })
            })
            .collect::<Result<Vec<_>, RowError>>()?;
        Ok(Self {
            id: req_str(table, "id")?,
            title: req_str(table, "title")?,
            area: opt_str_array(table, "area")?.unwrap_or_default(),
            members,
        })
    }
}

/// The lock family carrying each member's declaring source — `[[declaration.member_source]]`.
const MEMBER_SOURCE_FAMILY: &str = "member_source";

impl MemberSourceRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("member", value(self.member.clone()));
        table.insert("source_path", value(self.source_path.clone()));
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            member: req_str(table, "member")?,
            source_path: req_str(table, "source_path")?,
        })
    }
}

impl RunsRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("member", value(self.member.clone()));
        table.insert("tool", value(self.tool.clone()));
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            member: req_str(table, "member")?,
            tool: req_str(table, "tool")?,
        })
    }
}

impl RegistrationRow {
    /// The lock row records identity and collection address only — the folded `fields` are
    /// the projected manifest artifact, never a second copy the engine reads back.
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("kind", value(self.kind.clone()));
        table.insert("key", value(self.key.clone()));
        table.insert("manifest", value(self.manifest.clone()));
        table.insert("key_path", value(self.key_path.clone()));
        if let Some(hash) = &self.emit_hash {
            table.insert("emit_hash", value(hash.clone()));
        }
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            kind: req_str(table, "kind")?,
            key: req_str(table, "key")?,
            manifest: req_str(table, "manifest")?,
            key_path: req_str(table, "key_path")?,
            // The fields live in the projected manifest artifact, so a lock row carries none.
            fields: Vec::new(),
            emit_hash: opt_str(table, "emit_hash")?,
        })
    }
}

impl NestedMemberRow {
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.insert("host", value(self.host.clone()));
        table.insert("kind", value(self.kind.clone()));
        table.insert("key", value(self.key.clone()));
        if !self.leaves.is_empty() {
            table.insert("leaves", value(leaf_map_table(&self.leaves)));
        }
        if !self.collections.is_empty() {
            table.insert("collections", value(collections_array(&self.collections)));
        }
        if let Some(placed) = &self.placed_edges {
            table.insert("placed_edges", value(string_array(placed)));
        }
        if let Some(lines) = self.rendered_lines {
            table.insert(
                "rendered_lines",
                value(i64::try_from(lines).unwrap_or(i64::MAX)),
            );
        }
        if let Some(chars) = self.rendered_chars {
            table.insert(
                "rendered_chars",
                value(i64::try_from(chars).unwrap_or(i64::MAX)),
            );
        }
        table
    }

    fn from_table(table: &Table) -> Result<Self, RowError> {
        Ok(Self {
            host: req_str(table, "host")?,
            kind: req_str(table, "kind")?,
            key: req_str(table, "key")?,
            placed_edges: opt_str_array(table, "placed_edges")?,
            rendered_lines: opt_usize(table, "rendered_lines")?,
            rendered_chars: opt_usize(table, "rendered_chars")?,
            leaves: match opt_table(table, "leaves")? {
                Some(leaves) => leaf_map_from_table(leaves)?,
                None => BTreeMap::new(),
            },
            collections: match table.get("collections") {
                None => Vec::new(),
                Some(item) => {
                    let array = item
                        .as_array()
                        .ok_or_else(|| RowError::wrong("collections", "array"))?;
                    collections_from_array(array)?
                }
            },
        })
    }
}

/// Build an inline table off an owned string map — a [`NestedMemberRow`]'s `leaves`
/// column's wire form.
fn string_map_table(map: &BTreeMap<String, String>) -> InlineTable {
    let mut table = InlineTable::new();
    for (key, text) in map {
        table.insert(key.as_str(), Value::from(text.clone()));
    }
    table
}

/// Build the inline table a [`NestedMemberRow`]'s `leaves` column writes: text as a
/// string, a many edge field's addresses as an array in authored order.
fn leaf_map_table(map: &BTreeMap<String, crate::extract::Leaf>) -> InlineTable {
    let mut table = InlineTable::new();
    for (key, leaf) in map {
        let item = match leaf {
            crate::extract::Leaf::Text(text) => Value::from(text.clone()),
            crate::extract::Leaf::Addresses(addresses) => {
                Value::Array(addresses.iter().map(|a| Value::from(a.clone())).collect())
            }
        };
        table.insert(key.as_str(), item);
    }
    table
}

/// Read a [`NestedMemberRow`]'s `leaves` column back: a string is text, an array of
/// strings an address list, and anything else a [`RowError`] naming the key.
fn leaf_map_from_table(
    table: &dyn TableLike,
) -> Result<BTreeMap<String, crate::extract::Leaf>, RowError> {
    let mut out = BTreeMap::new();
    for (key, item) in table.iter() {
        let leaf = if let Some(text) = item.as_str() {
            crate::extract::Leaf::Text(text.to_string())
        } else if let Some(array) = item.as_array() {
            let addresses = array
                .iter()
                .map(|element| element.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| RowError::wrong(key, "array of strings"))?;
            crate::extract::Leaf::Addresses(addresses)
        } else {
            return Err(RowError::wrong(key, "string or array of strings"));
        };
        out.insert(key.to_string(), leaf);
    }
    Ok(out)
}

/// Read a string map back off a declaration row column — a non-string value under any
/// key is a [`RowError`] naming that key.
fn string_map_from_table(table: &dyn TableLike) -> Result<BTreeMap<String, String>, RowError> {
    let mut out = BTreeMap::new();
    for (key, item) in table.iter() {
        let text = item
            .as_str()
            .ok_or_else(|| RowError::wrong(key, "string"))?;
        out.insert(key.to_string(), text.to_string());
    }
    Ok(out)
}

/// Build a [`NestedMemberRow`]'s `collections` column's wire form: an
/// order-preserving array of `{collection, key, leaves}` inline tables, one per
/// entry — the same array-shaped discipline the other declaration families get
/// from an `[[declaration.<family>]]` array-of-tables, one level further in since
/// this column lives inside a single row rather than at the top of the lock.
fn collections_array(collections: &[CollectionEntryRow]) -> Array {
    let mut array = Array::new();
    for entry in collections {
        let mut inline = InlineTable::new();
        inline.insert("collection", Value::from(entry.collection.clone()));
        inline.insert("key", Value::from(entry.key.clone()));
        inline.insert(
            "leaves",
            Value::InlineTable(string_map_table(&entry.leaves)),
        );
        array.push(Value::InlineTable(inline));
    }
    array
}

/// Read a `collections` column back off its order-preserving array — a non-inline-table
/// element, or one missing its required `collection`/`key` column, is a [`RowError`].
fn collections_from_array(array: &Array) -> Result<Vec<CollectionEntryRow>, RowError> {
    let mut out = Vec::with_capacity(array.len());
    for element in array.iter() {
        let inline = element
            .as_inline_table()
            .ok_or_else(|| RowError::wrong("collections", "array of tables"))?;
        out.push(CollectionEntryRow {
            collection: req_str(inline, "collection")?,
            key: req_str(inline, "key")?,
            leaves: match opt_table(inline, "leaves")? {
                Some(leaves) => string_map_from_table(leaves)?,
                None => BTreeMap::new(),
            },
        });
    }
    Ok(out)
}

/// Lift [`NestedMemberRow`]s into typed [`crate::extract::EmbeddedMember`]s that match
/// a given host address. Filters rows to the host's address and applies
/// `embedded_member_from_row` to each, expanding one-layer-deep collection nesting and
/// projecting to the typed member shape. The projection mirrors the retired fence fold:
/// a row's flat, ordered `collections` column expands into nested members, one per
/// entry, in order.
///
/// A row can only be read off the lock file, which is written by code under our
/// control (the `emit` crate). Row data never enters from user input — the address
/// match admits only rows a prior harness authored (never hand-edited,
/// "not the database"): a row exists only because an SDK program declared it, so the
/// address match is the whole admissibility check, no declared-template leniency layer
/// on top.
#[must_use]
pub(crate) fn nested_members_from_rows(
    host: &str,
    rows: &[NestedMemberRow],
) -> Vec<crate::extract::EmbeddedMember> {
    rows.iter()
        .filter(|row| row.host == host)
        .map(embedded_member_from_row)
        .collect()
}

/// Lift one [`NestedMemberRow`] into its typed
/// [`crate::extract::EmbeddedMember`]: the row's flat, ordered `collections` column expands one
/// layer deep into nested `EmbeddedMember`s, one per entry, in the row's own
/// order — the same one-layer shape the retired fence fold produced.
fn embedded_member_from_row(row: &NestedMemberRow) -> crate::extract::EmbeddedMember {
    use crate::extract::EmbeddedMember;
    EmbeddedMember {
        kind: row.kind.clone(),
        key: row.key.clone(),
        leaves: row.leaves.clone(),
        members: row
            .collections
            .iter()
            .map(|entry| crate::extract::EmbeddedMemberCollectionEntry {
                collection: entry.collection.clone(),
                key: entry.key.clone(),
                member: EmbeddedMember {
                    kind: entry.collection.clone(),
                    key: entry.key.clone(),
                    leaves: entry
                        .leaves
                        .iter()
                        .map(|(field, text)| {
                            (field.clone(), crate::extract::Leaf::Text(text.clone()))
                        })
                        .collect(),
                    members: Vec::new(),
                },
            })
            .collect(),
    }
}

pub fn requirement_from_row(
    row: &RequirementRow,
) -> Result<compose::Requirement, compose::ClauseRowError> {
    Ok(compose::Requirement {
        name: row.name.clone(),
        prose: row.prose.clone(),
        kind: row.kind.clone(),
        required: row.required,
        clauses: row
            .clauses
            .iter()
            .map(clause_from_row)
            .collect::<Result<Vec<_>, _>>()?,
        verifier: row.verifier.clone(),
    })
}

/// Lift one of a requirement row's nested [`ClauseRow`]s into a
/// [`contract::Clause`] — the mirror of [`requirement_from_row`] for the set-/edge-scope
/// demand it carries, via the shared [`compose::clause_from_row`] lift. A
/// requirement-nested row's guidance/source isn't carried the same way as a
/// kind-level clause's, so both are overwritten to `None` on success rather than
/// passed through.
///
/// # Errors
///
/// Propagates the [`compose::ClauseRowError`] the shared lift raises for a row the
/// closed vocabulary cannot admit — rejected loud, never a silently dropped clause.
pub fn clause_from_row(row: &ClauseRow) -> Result<contract::Clause, compose::ClauseRowError> {
    compose::clause_from_row(row).map(|clause| contract::Clause {
        guidance: None,
        source: None,
        ..clause
    })
}

/// The declaration family the assembly's edges are read off: the lock family where
/// `workspace` commits a lock, else the embedded built-in lock — a lockless harness is
/// gated by the default program's edges, never by none.
#[must_use]
pub fn edge_declarations<'a>(declarations: &'a Declarations, workspace: &Path) -> &'a Declarations {
    if workspace.join(crate::LOCK_FILENAME).is_file() {
        declarations
    } else {
        crate::builtin_lock::declarations()
    }
}

/// The assembly's declared edges off the lock's `assembly` fact family — every
/// `fact = "edge"` row. A present edge row missing a required `field`/`from`/`to` column
/// is a load error naming the assembly family, never a silently absent edge — as is a
/// `to` that names no kind at all.
///
/// # Errors
///
/// Returns a [`LockRowError`] when a present edge fact omits a required column or
/// declares an empty target set.
pub fn edges_from_declarations(
    declarations: &Declarations,
) -> Result<Vec<compose::Edge>, LockRowError> {
    declarations
        .assembly
        .iter()
        .filter(|fact| fact.fact == "edge")
        .map(|fact| {
            let to: Vec<String> = edge_column(fact.to.clone(), "to")?;
            // An edge declaring no target kind can never resolve — loading it would
            // silently narrow the gate to a route it can never judge.
            if to.is_empty() {
                return Err(LockRowError::WrongType {
                    family: "assembly".to_string(),
                    column: "to".to_string(),
                    want: "non-empty set of target kinds".to_string(),
                });
            }
            Ok(compose::Edge {
                field: edge_column(fact.field.clone(), "field")?,
                from: edge_column(fact.from.clone(), "from")?,
                to,
                provided: fact.provided.clone().unwrap_or_default(),
            })
        })
        .collect()
}

/// One required column off a present `edge` assembly fact — an absent one is a load error
/// naming the assembly family, the same reject a malformed row takes at load.
fn edge_column<T>(value: Option<T>, column: &str) -> Result<T, LockRowError> {
    value.ok_or_else(|| LockRowError::MissingColumn {
        family: "assembly".to_string(),
        column: column.to_string(),
    })
}

/// The lock's already-resolved `mention` rows, lifted into [`graph::ResolvedEdge`]s —
/// the mention-family mirror of [`edges_from_declarations`]: no field lookup (a mention
/// is resolved once, at emit), just the address parse [`graph::resolved_mention_edges`]
/// runs.
pub fn mention_edges_from_declarations(declarations: &Declarations) -> Vec<graph::ResolvedEdge> {
    let mentions: Vec<graph::MentionDeclaration> = declarations
        .mentions
        .iter()
        .map(|row| graph::MentionDeclaration {
            member: row.member.clone(),
            target: row.target.clone(),
        })
        .collect();
    graph::resolved_mention_edges(&mentions)
}

/// The lock's `runs` rows whose runner is the harness root or a requirement it hosts (the
/// typecheck's tool, a telemetry tap's or script verifier's), lifted into [`graph::ResolvedEdge`]s
/// ([`graph::root_runs_edges`]). Every other runner's row folds onto its own member's
/// fields instead.
pub fn root_runs_edges_from_declarations(declarations: &Declarations) -> Vec<graph::ResolvedEdge> {
    graph::root_runs_edges(
        declarations
            .runs
            .iter()
            .map(|row| (row.member.as_str(), row.tool.as_str())),
    )
}

/// Extract import edges from an already-parsed lock document, avoiding redundant
/// reads/parses.
///
/// # Errors
///
/// Returns a [`DriftError`] when a present source-dependency row is malformed.
pub fn import_edges_from_doc(doc: &DocumentMut) -> miette::Result<Vec<graph::ResolvedEdge>> {
    let layouts = layout_imports_from_doc(doc)?;
    let includes = includes_from_doc(doc)?;
    let imports: Vec<graph::ImportDeclaration> = layouts
        .into_iter()
        .chain(includes)
        .filter(|row| !row.target.is_empty())
        .map(|row| graph::ImportDeclaration {
            member: row.member,
            target: row.target,
        })
        .collect();
    Ok(graph::resolved_import_edges(&imports))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytes::Bytes;
    use crate::test_support::tmpdir;

    #[test]
    fn a_member_places_whole_through_the_template_whose_filename_is_its_name() {
        let row = KindFactRow {
            locus_root: Some(".".to_string()),
            locus_glob: vec!["**/CLAUDE.md".to_string(), "**/AGENTS.md".to_string()],
            unit_shape: Some("file".to_string()),
            ..crate::test_support::kind_fact_row("memory")
        };
        let facts = BTreeMap::new();
        let none = BTreeMap::new();
        let place = |name: &str| member_projection_path(&row, name, None, &facts, &none);
        assert_eq!(place("AGENTS").unwrap(), PathBuf::from("AGENTS.md"));
        assert_eq!(place("CLAUDE").unwrap(), PathBuf::from("CLAUDE.md"));
        assert!(matches!(
            place("README"),
            Err(DriftError::UnplacedMember { .. })
        ));
    }

    #[test]
    fn project_bytes_heads_a_frontmatterless_body_with_its_preserved_banner() {
        let banner =
            "<!-- temper: managed projection — edit the owning .temper/ module. -->".to_string();
        let body = "# Project\n\nMemory body.\n";

        // With no placements a frontmatterless projection is its body alone; with
        // install's banner it heads the body, one blank line between — the bytes
        // install placed, so a re-emit reports Unchanged instead of stripping it.
        assert_eq!(project_bytes(None, &[], body, &[]).as_deref(), Some(body));
        assert_eq!(
            project_bytes(None, &[], body, std::slice::from_ref(&banner)),
            Some(format!("{banner}\n\n{body}"))
        );
    }

    #[test]
    fn project_bytes_renders_nothing_for_a_read_only_format() {
        // The write dispatch's floor: a `toml-document` member has no write face, and the
        // fall-through below this arm would otherwise hand it a frontmatter block — a
        // member's fields on disk in a format its author never declared. `None` is what
        // makes each caller raise its own refusal instead.
        assert_eq!(
            project_bytes(
                Some(Format::TomlDocument),
                &[("name".to_string(), JsonValue::from("dial"))],
                "",
                &[]
            ),
            None
        );
    }

    #[test]
    fn place_creates_an_absent_target() {
        let dir = tmpdir("place-absent");
        let target = dir.join("nested").join("settings.json");

        // Absent target: written (creating parent dirs) and reported Applied.
        let outcome = place(&Bytes::new(), &target, "{}\n", None, false).unwrap();
        assert_eq!(outcome, ApplyOutcome::Applied);
        assert_eq!(fs::read_to_string(&target).unwrap(), "{}\n");
    }

    #[test]
    fn place_is_idempotent_and_dry_run_writes_nothing() {
        let dir = tmpdir("place-idem");
        let target = dir.join("workflow.yml");
        place(&Bytes::new(), &target, "name: temper\n", None, false).unwrap();

        // A re-place of the same bytes is the idempotent no-op.
        assert_eq!(
            place(&Bytes::new(), &target, "name: temper\n", None, false).unwrap(),
            ApplyOutcome::Unchanged
        );

        // A dry run of a differing projection reports Applied but writes nothing.
        let outcome = place(&Bytes::new(), &target, "name: changed\n", None, true).unwrap();
        assert_eq!(outcome, ApplyOutcome::Applied);
        assert_eq!(fs::read_to_string(&target).unwrap(), "name: temper\n");
    }

    #[test]
    fn place_conflicts_only_against_a_recorded_baseline() {
        let dir = tmpdir("place-conflict");
        let target = dir.join("file.txt");
        fs::write(&target, "human wrote this").unwrap();
        let baseline = sha256_hex(b"temper last wrote this");

        // The on-disk bytes no longer hash to the recorded baseline, and desired
        // differs too: a genuine world drift, surfaced rather than clobbered.
        let outcome = place(
            &Bytes::new(),
            &target,
            "temper wants this",
            Some(&baseline),
            false,
        )
        .unwrap();
        assert_eq!(outcome, ApplyOutcome::Conflicted);
        assert_eq!(fs::read_to_string(&target).unwrap(), "human wrote this");

        // With no baseline the same differing projection is a clean merge target.
        let outcome = place(&Bytes::new(), &target, "temper wants this", None, false).unwrap();
        assert_eq!(outcome, ApplyOutcome::Applied);
        assert_eq!(fs::read_to_string(&target).unwrap(), "temper wants this");
    }

    #[test]
    fn place_ignores_eol_only_changes_against_a_baseline() {
        let dir = tmpdir("place-eol");
        let target = dir.join("file.txt");
        let lf_body = "line one\nline two\n";
        let crlf_body = "line one\r\nline two\r\n";

        // Baseline is hashed from LF content.
        let baseline = sha256_hex(lf_body.as_bytes());
        fs::write(&target, crlf_body).unwrap();

        // The on-disk CRLF bytes, when canonicalized to LF, match the baseline:
        // no conflict, clean apply.
        let outcome = place(&Bytes::new(), &target, lf_body, Some(&baseline), false).unwrap();
        assert_eq!(outcome, ApplyOutcome::Applied);
        assert_eq!(fs::read_to_string(&target).unwrap(), lf_body);

        // A genuine (non-EOL) edit still conflicts.
        fs::write(&target, "human edited this").unwrap();
        let outcome = place(&Bytes::new(), &target, lf_body, Some(&baseline), false).unwrap();
        assert_eq!(outcome, ApplyOutcome::Conflicted);
        assert_eq!(fs::read_to_string(&target).unwrap(), "human edited this");
    }

    #[test]
    fn strip_verbatim_prefix_strips_the_windows_disk_form() {
        let stripped = strip_verbatim_prefix(Path::new(r"\\?\C:\repo\.temper\harness.ts"));
        assert_eq!(stripped, PathBuf::from(r"C:\repo\.temper\harness.ts"));
    }

    #[test]
    fn strip_verbatim_prefix_strips_the_windows_unc_form() {
        let stripped = strip_verbatim_prefix(Path::new(r"\\?\UNC\server\share\harness.ts"));
        assert_eq!(stripped, PathBuf::from(r"\\server\share\harness.ts"));
    }

    #[test]
    fn strip_verbatim_prefix_leaves_a_non_verbatim_path_untouched() {
        let stripped = strip_verbatim_prefix(Path::new("/repo/.temper/harness.ts"));
        assert_eq!(stripped, PathBuf::from("/repo/.temper/harness.ts"));
    }

    fn decision_row() -> NestedMemberRow {
        NestedMemberRow {
            host: "decision:05-surface-authority".to_string(),
            kind: "decision".to_string(),
            key: "surface-authority".to_string(),
            leaves: BTreeMap::from([(
                "chosen".to_string(),
                "the composition surface is canonical".into(),
            )]),
            collections: vec![CollectionEntryRow {
                collection: "rejected".to_string(),
                key: "baked-projection".to_string(),
                leaves: BTreeMap::from([(
                    "because".to_string(),
                    "a stamping projector breaks law 5".to_string(),
                )]),
            }],
            placed_edges: None,
            rendered_lines: None,
            rendered_chars: None,
        }
    }

    #[test]
    fn nested_members_from_rows_matches_only_the_named_host_address() {
        let rows = vec![decision_row()];

        let matched = nested_members_from_rows("decision:05-surface-authority", &rows);
        assert_eq!(matched.len(), 1);
        assert!(nested_members_from_rows("decision:some-other", &rows).is_empty());
    }

    #[test]
    fn nested_members_from_rows_lifts_leaves_and_one_layer_of_collections() {
        let rows = vec![decision_row()];
        let members = nested_members_from_rows("decision:05-surface-authority", &rows);

        let member = &members[0];
        assert_eq!(member.kind, "decision");
        assert_eq!(member.key, "surface-authority");
        assert_eq!(
            member
                .leaves
                .get("chosen")
                .and_then(crate::extract::Leaf::text),
            Some("the composition surface is canonical")
        );

        let entry = member
            .members
            .iter()
            .find(|entry| entry.collection == "rejected" && entry.key == "baked-projection")
            .expect("the collection entry is lifted");
        assert_eq!(
            entry
                .member
                .leaves
                .get("because")
                .and_then(crate::extract::Leaf::text),
            Some("a stamping projector breaks law 5")
        );
    }

    #[test]
    fn a_nested_skill_places_at_its_declared_location() {
        let row = KindFactRow {
            locus_root: Some(".".to_string()),
            locus_glob: vec!["**/.claude/skills/*/SKILL.md".to_string()],
            format: Some("yaml-frontmatter".to_string()),
            unit_shape: Some("directory".to_string()),
            ..crate::test_support::kind_fact_row("skill")
        };
        let facts = BTreeMap::new();
        let place = |name: &str, location: Option<&str>| {
            let locations: BTreeMap<String, &str> = location
                .map(|location| (member_address_under(None, &row.name, name), location))
                .into_iter()
                .collect();
            crate::path::normalize_path(
                &member_projection_path(&row, name, None, &facts, &locations).unwrap(),
            )
            .to_string_lossy()
            .into_owned()
        };

        assert_eq!(place("deploy", None), ".claude/skills/deploy/SKILL.md");
        assert_eq!(
            place(
                "apps:web:deploy",
                Some("apps/web/.claude/skills/deploy/SKILL.md")
            ),
            "apps/web/.claude/skills/deploy/SKILL.md"
        );
    }

    #[test]
    fn a_nested_output_style_places_at_its_declared_location() {
        let row = KindFactRow {
            locus_root: Some(".".to_string()),
            locus_glob: vec!["**/.claude/output-styles/*.md".to_string()],
            format: Some("yaml-frontmatter".to_string()),
            unit_shape: Some("named-field-or-file(name)".to_string()),
            ..crate::test_support::kind_fact_row("output-style")
        };
        let facts = BTreeMap::new();
        let place = |name: &str, location: Option<&str>| {
            let locations: BTreeMap<String, &str> = location
                .map(|location| (member_address_under(None, &row.name, name), location))
                .into_iter()
                .collect();
            crate::path::normalize_path(
                &member_projection_path(&row, name, None, &facts, &locations).unwrap(),
            )
            .to_string_lossy()
            .into_owned()
        };

        assert_eq!(place("terse", None), ".claude/output-styles/terse.md");
        assert_eq!(
            place(
                "apps:web:terse",
                Some("apps/web/.claude/output-styles/terse.md")
            ),
            "apps/web/.claude/output-styles/terse.md"
        );
    }

    #[test]
    fn a_path_shaped_member_places_at_its_declared_location() {
        let row = KindFactRow {
            locus_root: Some(".claude/commands".to_string()),
            locus_glob: vec!["**/*.md".to_string()],
            format: Some("yaml-frontmatter".to_string()),
            unit_shape: Some("path".to_string()),
            ..crate::test_support::kind_fact_row("command")
        };
        let facts = BTreeMap::new();
        let place = |name: &str, location: Option<&str>| {
            let locations: BTreeMap<String, &str> = location
                .map(|location| (member_address_under(None, &row.name, name), location))
                .into_iter()
                .collect();
            crate::path::normalize_path(
                &member_projection_path(&row, name, None, &facts, &locations).unwrap(),
            )
            .to_string_lossy()
            .into_owned()
        };

        assert_eq!(place("deploy", None), ".claude/commands/deploy.md");
        assert_eq!(
            place("frontend:component", Some("frontend/component.md")),
            ".claude/commands/frontend/component.md"
        );
    }

    #[test]
    fn kind_fact_row_with_guidance_and_cite_round_trips_unchanged() {
        let row = KindFactRow {
            locus_root: Some(".claude/rules".to_string()),
            locus_glob: vec!["*.md".to_string()],
            format: Some("yaml-frontmatter".to_string()),
            unit_shape: Some("file".to_string()),
            registration: vec!["paths-match(paths)".to_string()],
            guidance: Some("Best practices for authoring rules.".to_string()),
            cite: Some("code.claude.com/docs/rules, retrieved 2026-07-20".to_string()),
            ..crate::test_support::kind_fact_row("rule")
        };

        let round_tripped = row
            .round_trip_through_table()
            .expect("round-trip succeeded");
        assert_eq!(row, round_tripped);
    }

    #[test]
    fn kind_fact_row_omits_absent_guidance_and_cite_columns() {
        let row = KindFactRow {
            locus_root: Some(".claude/rules".to_string()),
            locus_glob: vec!["*.md".to_string()],
            format: Some("yaml-frontmatter".to_string()),
            unit_shape: Some("file".to_string()),
            registration: vec!["paths-match(paths)".to_string()],
            ..crate::test_support::kind_fact_row("rule")
        };

        let table = row.to_table();
        assert!(!table.contains_key("guidance"));
        assert!(!table.contains_key("cite"));

        let round_tripped = row
            .round_trip_through_table()
            .expect("round-trip succeeded");
        assert_eq!(row, round_tripped);
    }

    #[test]
    fn kind_fact_row_round_trips_a_leaf_set_in_declaration_order() {
        let row = KindFactRow {
            leaves: vec!["chosen".to_string(), "because".to_string()],
            ..crate::test_support::kind_fact_row("decision")
        };

        let round_tripped = row
            .round_trip_through_table()
            .expect("round-trip succeeded");
        assert_eq!(row, round_tripped);
    }

    #[test]
    fn kind_fact_row_omits_an_absent_leaves_column() {
        let row = crate::test_support::kind_fact_row("rule");

        let table = row.to_table();
        assert!(!table.contains_key("leaves"));

        let round_tripped = row
            .round_trip_through_table()
            .expect("round-trip succeeded");
        assert_eq!(row, round_tripped);
    }

    #[test]
    fn peek_and_validate_seam_version_accepts_matching_version() {
        let json = r#"{"version": 2, "declarations": {}, "members": []}"#;
        assert!(peek_and_validate_seam_version(json, Path::new("harness.ts")).is_ok());
    }

    #[test]
    fn peek_and_validate_seam_version_rejects_mismatched_version() {
        let json = r#"{"version": 999, "declarations": {}, "members": []}"#;
        let err = peek_and_validate_seam_version(json, Path::new("harness.ts")).unwrap_err();
        assert!(format!("{err}").contains("999"));
        assert!(format!("{err}").contains(&SEAM_VERSION.to_string()));
    }

    #[test]
    fn peek_and_validate_seam_version_rejects_mismatched_version_with_incompatible_shape() {
        let json = r#"{"version": 999, "invalid": "shape"}"#;
        let err = peek_and_validate_seam_version(json, Path::new("harness.ts")).unwrap_err();
        assert!(format!("{err}").contains("999"));
        assert!(format!("{err}").contains(&SEAM_VERSION.to_string()));
    }

    #[test]
    fn reserved_root_keys_are_exactly_what_the_real_writer_writes_beside_the_rollups() {
        // The set `admissibility::reserved_kind_name_diagnostics` refuses kind names
        // against is derived from the writer, never hand-listed: drive the real
        // `write_rollup` over an empty roll-up map — so every root key it lands is one
        // written *outside* the per-kind loop — with every other family non-empty so each
        // writer fires, then re-parse and compare. A future root key that joins the lock
        // without joining `RESERVED_LOCK_ROOT_KEYS` fails here.
        let dir = tmpdir("reserved-root-keys");
        let import = [LayoutImportRow {
            member: "spec:intent".to_string(),
            target: String::new(),
            source_path: HarnessRelativePath::new("specs/intent.md".to_string()),
            import_hash: "abc".to_string(),
        }];
        write_rollup(
            &dir,
            &BTreeMap::new(),
            &Declarations {
                kinds: vec![crate::test_support::kind_fact_row("skill")],
                ..Declarations::default()
            },
            &SourceDeps {
                layout_imports: &import,
                includes: &import,
                inputs: &import,
                modules: &import,
                claims: &[],
            },
            &[LayoutProseRow {
                member: "spec:intent".to_string(),
                region_index: 0,
                prose: "Body.".to_string(),
            }],
            &[LayoutSourceRow {
                member: "spec:intent".to_string(),
                source_path: HarnessRelativePath::new("specs/intent.md".to_string()),
            }],
        )
        .unwrap();

        let doc: DocumentMut = fs::read_to_string(dir.join(crate::LOCK_FILENAME))
            .unwrap()
            .parse()
            .unwrap();
        let written: Vec<&str> = doc.as_table().iter().map(|(key, _)| key).collect();
        let mut reserved: Vec<&str> = RESERVED_LOCK_ROOT_KEYS
            .iter()
            .map(|(key, _)| *key)
            .collect();
        reserved.sort_unstable();
        let mut written_sorted = written.clone();
        written_sorted.sort_unstable();
        assert_eq!(
            written_sorted, reserved,
            "every root key the writer lands beside the roll-ups must be reserved, got: {written:?}"
        );
    }
}
