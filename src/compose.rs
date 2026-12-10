//! The harness assembly's domain types — [`Requirement`], [`Edge`], [`EnforcementMode`]
//! — and the lock-row lift [`default_contract_from_rows`], which builds a kind's whole
//! default contract from the clause rows naming it. A requirement's
//! set-/edge-scope demands ride ordinary [`contract::Clause`] values;
//! their predicate payloads ([`contract::EdgeBound`] and
//! friends) live in [`crate::contract`], not here.
//!
//! Member composition functions that resolve kinds and units live here too:
//! [`resolve_kind_units`], [`manifest_units`], [`kind_units_and_features`],
//! [`assemble_lock_family`] and [`assemble_by_kind`], along with their supporting
//! functions. These are the corpus-assembly functions that discover and resolve a
//! harness's members off disk.
//!
//! There is no reader in this module: every value here is populated from the lock's
//! declaration rows (`crate::drift::Declarations`), the sole producer since `emit`
//! compiles the SDK program. These are the shared shapes the gate lifts lock rows
//! into and [`crate::roster`]/[`crate::graph`]/[`crate::coverage`] range over.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::builtin_kind;
use crate::contract::{self, Contract};
use crate::dial;
use crate::document;
use crate::drift::{self, AssemblyFactRow, ClauseRow, KindFactRow};
use crate::extract;
use crate::frontmatter;
use crate::graph;
use crate::import;
use crate::json_manifest;
use crate::kind::{self, CollectionAddress, CustomKind, Unit};
use crate::layout::{Layout, LayoutError};
use crate::member_address;
use crate::toml_document;
use walkdir;

thread_local! {
    static RESOLVE_KIND_UNITS_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static OVERLAY_BUILTIN_KIND_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static REPO_FILE_SET_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static REPO_FILE_SET_ENTRIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static DECLARED_KINDS_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// This thread's cumulative count of `resolve_kind_units` invocations.
#[must_use]
pub fn resolve_kind_units_count() -> usize {
    RESOLVE_KIND_UNITS_COUNT.with(std::cell::Cell::get)
}

/// This thread's cumulative count of `overlay_builtin_kind` invocations.
#[must_use]
pub fn overlay_builtin_kind_count() -> usize {
    OVERLAY_BUILTIN_KIND_COUNT.with(std::cell::Cell::get)
}

/// This thread's cumulative count of `repo_file_set` invocations.
#[must_use]
pub fn repo_file_set_count() -> usize {
    REPO_FILE_SET_COUNT.with(std::cell::Cell::get)
}

/// This thread's cumulative count of directory entries `repo_file_set` walks have read —
/// files and directories alike, so a subtree the walk descends shows however few files
/// it holds.
#[must_use]
pub fn repo_file_set_entries_read() -> usize {
    REPO_FILE_SET_ENTRIES.with(std::cell::Cell::get)
}

/// This thread's cumulative count of `declared_kinds_with_overlaid` derivations — the
/// effective kind set's own hoist pin ([`LockFamily::declared_kinds`]).
#[must_use]
pub fn declared_kinds_count() -> usize {
    DECLARED_KINDS_COUNT.with(std::cell::Cell::get)
}

/// A cache of manifest files read during one gate()/explain() invocation: one read per
/// manifest file path, shared across all kinds that govern it. Keys are manifest paths
/// (e.g., ".claude/settings.json"), values are the parsed manifest and its opaque fields.
pub type ManifestCache =
    BTreeMap<PathBuf, (json_manifest::Manifest, BTreeMap<String, serde_json::Value>)>;

/// A registered custom kind as the corpus construction carries it: its loaded
/// [`CustomKind`] definition (identity travels on `.name` — no separate borrowed name
/// column) and its computed member [`extract::Features`]. Named so the
/// shared corpus helpers keep a legible signature (`clippy::type_complexity`).
pub type CustomKindEntry = (CustomKind, Vec<extract::Features>);

/// The harness's declared **enforcement mode** — how firmly the guard binds a tool
/// call, split by where the finding goes: a closed vocabulary the author declares on
/// the root member, never a stance temper bakes in.
/// Defaults to [`Warn`](EnforcementMode::Warn).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EnforcementMode {
    /// Allows the call and records the finding out-of-band only — the next report,
    /// never the live session. The newly expressible tier; unreachable until an
    /// author declares it.
    Note,
    /// Allows the call and surfaces the finding in-band, into the live context. The
    /// default: enforcement mode is author-declared per placement, never assumed.
    #[default]
    Warn,
    /// Denies the call.
    Block,
}

/// A declared **edge relationship** — a kind capability declared on the owning kind's
/// members. The owning kind is the edge *source*
/// (the implicit `from`); the relationship names its reference `field` and the target
/// `to` kind. [`crate::graph`] reads the field off each source artifact into edges,
/// then flags any route that resolves to no artifact of the target kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    /// The reference field read off each source artifact's frontmatter (via the
    /// `extra` catch-all). Its scalar value (or each element of a list value) names
    /// the target artifact.
    pub field: String,
    /// The artifact kind that owns the reference field — the edge *source*. A `from`
    /// naming an unmodeled kind yields no source artifacts, so the edge is inert.
    pub from: String,
    /// The non-empty set of artifact kinds the reference may resolve into — the edge
    /// *targets*. A one-element set resolves a bare address within its one kind; a
    /// multi-element set resolves only the kind-qualified `kind:name` address, whose
    /// kind names which member of the set. Every declared kind must be one `temper`
    /// models, else that element's routes can never resolve (a graph-admissibility
    /// concern, [`crate::graph`]).
    pub to: Vec<String>,
    /// The names the **runtime itself** answers at the far end, with no member behind
    /// them — Claude Code's built-in output styles for a settings `outputStyle`. A value
    /// naming one resolves to no member and is no dangling route either: the runtime
    /// loads what it names. A member of the same name still wins the
    /// resolution, so the set only ever silences a finding. Empty for most edges.
    pub provided: Vec<String>,
}

/// The shipped kind every declared requirement is a member of — embedded, hosted by the
/// root member. A requirement member reaches the lock as its [`crate::drift::RequirementRow`]
/// alone, whatever subkind of this kind the program minted it from.
pub const REQUIREMENT_KIND: &str = "requirement";

/// A requirement's **typed verifier** — the declared delegate that judges the
/// behavioral remainder, resolved at admissibility and never run. Three species; a
/// probe stays a documented pattern until a consumer types its transcript
/// surface. One shared shape: [`crate::drift::RequirementRow`] carries it on the
/// wire and [`crate::roster`] resolves over it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, ts_rs::TS)]
#[serde(tag = "species", rename_all = "snake_case")]
pub enum Verifier {
    /// A path-resolved reference to the test or CI job that executes the judgment —
    /// resolved by whether its `path` exists under the harness root.
    Script {
        /// The test/CI path, relative to the harness root.
        path: String,
    },
    /// Named documented harness events the emitted tap records to a local-locus log —
    /// resolved by whether each name is a documented harness event.
    Telemetry {
        /// The harness lifecycle event names this verifier reads the tap for.
        events: Vec<String>,
    },
    /// The reader whose judgment holds the requirement, named in prose — the author as
    /// it writes, a reviewer at the diff. Carried verbatim, never interpreted: nothing
    /// resolves beyond its presence, so it is admissible as declared.
    Review {
        /// Who reviews, and at what point — the authored statement of the judge.
        prose: String,
    },
}

/// A named **requirement** — the harness's named obligation, declared in the
/// assembly's `[requirement.<name>]`. **Every facet is optional
/// except the name.** Fill is by the artifact's opt-in `satisfies` alone — there is
/// no name-`match` selector.
///
/// `temper` **carries `prose` verbatim, never interprets it** — it is authored
/// intent the surface carries, never a thing the engine judges. The decidable
/// shadow is what `check` gates: [`crate::coverage`] over the `satisfies` edges,
/// [`crate::roster`]/[`crate::graph`] over the **satisfier set** (the artifacts of
/// its `kind` that opt in via `satisfies`).
#[derive(Debug, Clone, PartialEq)]
pub struct Requirement {
    /// The requirement's name.
    pub name: String,
    /// The authored *intent*, stated in meaning not predicates. Carried verbatim and
    /// **never interpreted**.
    pub prose: Option<String>,
    /// The requirement's declared satisfier kind. Unlike the old name-`match`
    /// selector, this never narrows *which* opt-in artifacts are candidates —
    /// [`crate::roster`]/[`crate::graph`] draw the satisfier set kind-blind from
    /// every modeled kind, the opt-in `satisfies` join the sole filter.
    /// Present, it instead
    /// *sources* the shipped each-grain "every satisfier is kind K" clause
    /// [`crate::engine::judge`] evaluates over that kind-blind set — a satisfier of
    /// a different kind is a finding, never a silent exclusion. Absent ⇒
    /// **kind-blind**: any artifact that opts in fills it, and no narrowing clause
    /// attaches at all.
    pub kind: Option<String>,
    /// Whether an unfilled requirement is a gate-blocking violation. Absent ⇒ `true`:
    /// the corpus default (at least one satisfier, at error) — declaring the
    /// requirement *is* declaring the gate; `required: false` is the advisory
    /// override. Never cardinality — posture and the set-scope `count` clause in
    /// [`clauses`](Requirement::clauses) are different kinds of thing.
    pub required: bool,
    /// The requirement's set-/edge-scope demands — ordinary [`contract::Clause`]
    /// values whose predicates range over the satisfier set and its graph
    /// neighborhood. Each carries its own severity/guidance/cite; empty ⇒ no set-scope
    /// demand at all. `count`/`unique`/`membership` are checked in
    /// [`crate::roster`]; `degree` ranges over the *edge* graph, so it is checked in
    /// [`crate::graph`] instead.
    pub clauses: Vec<contract::Clause>,
    /// The typed verifier for the behavioral remainder, when declared. Stored as its
    /// declared species; whether it *resolves* — a script's path, a telemetry event's
    /// documented name — is an admissibility check ([`crate::roster`]).
    pub verifier: Option<Verifier>,
}

/// A kind's whole default [`Contract`], built directly from the clause rows naming it
/// in the committed lock — the one lift both a custom kind (which carries no embedded
/// default: its committed rows **are** its contract) and a built-in kind whose lock
/// declares rows run through. A built-in kind the lock names no row for falls back to
/// its embedded default instead ([`crate::builtin::contract`]); either way rows-or-
/// default, never a severity-flip layer over the embedded default. This is the same
/// lift [`crate::builtin::contract`] runs over the *embedded* lock's own rows, run here
/// over the committed lock's.
///
/// # Errors
///
/// A row naming a predicate outside the closed vocabulary, or missing an argument its
/// predicate requires, is a [`ClauseRowError`] — the lock is tool-written, never
/// hand-patched (`specs/model/pipeline.md`), so a row the closed vocabulary cannot
/// admit is a corrupt lock rejected loud, never a clause silently dropped.
pub fn default_contract_from_rows(
    clauses: &[ClauseRow],
    kinds: &[KindFactRow],
    kind: &str,
) -> Result<Contract, ClauseRowError> {
    let contract_clauses = clauses
        .iter()
        .filter(|row| row.kind.as_deref() == Some(kind))
        .map(clause_from_row)
        .collect::<Result<Vec<_>, _>>()?;
    let guidance = kinds
        .iter()
        .find(|row| row.name == kind)
        .and_then(|row| row.guidance.clone());
    Ok(Contract {
        name: kind.to_string(),
        clauses: contract_clauses,
        guidance,
    })
}

/// The **root member's** whole [`Contract`], built from the top-level clause rows that
/// name no kind — the sibling of [`default_contract_from_rows`], filtering
/// `row.kind.is_none()` where that one filters `== Some(kind)`.
///
/// The discriminator is nesting, not a column: a row absent a `kind` *inside* a
/// [`drift::RequirementRow`] is that requirement's, and one absent a `kind` at the top
/// level is the root's. Only the top-level slice reaches here, so the two never collide.
/// The root names no kind fact row, so the contract carries no kind guidance — a root
/// clause's own `guidance` is the channel it teaches through.
///
/// # Errors
///
/// As [`default_contract_from_rows`]: a row the closed vocabulary cannot admit is a
/// corrupt lock, refused rather than dropped.
pub fn root_contract_from_rows(clauses: &[ClauseRow]) -> Result<Contract, ClauseRowError> {
    let contract_clauses = clauses
        .iter()
        .filter(|row| row.kind.is_none())
        .map(clause_from_row)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Contract {
        name: contract::ROOT_OWNER.to_string(),
        clauses: contract_clauses,
        guidance: None,
    })
}

/// Whether the lock declares a contract for this owner — a kind by name, or the root
/// member as `None`. Two sources answer yes, and their disjunction is what makes the
/// upgrade lossless: the `contract` assembly marker every emit now writes, or any clause
/// row of the owner's. An authored empty clause array writes the marker and no row, so
/// the marker alone distinguishes it from silence; a lock compiled before the marker
/// existed carries rows without one, so its rows alone keep its contract. A lock with
/// neither declares nothing, and the embedded default applies.
fn contract_declared(
    assembly: &[AssemblyFactRow],
    clauses: &[ClauseRow],
    kind: Option<&str>,
) -> bool {
    assembly
        .iter()
        .any(|fact| fact.fact == "contract" && fact.from.as_deref() == kind)
        || clauses.iter().any(|row| row.kind.as_deref() == kind)
}

/// The root member's effective [`Contract`]: the committed lock's own kind-less
/// top-level rows when it declares a root contract, else the embedded default
/// ([`crate::builtin::root_contract`]). The rows-or-default rule
/// [`builtin_contract`] states per kind, over the one member that is the whole forest —
/// so a lock committed before the root contract shipped still gets the shipped default
/// rather than silence.
///
/// Declaredness is [`contract_declared`]'s call, not a row count's: an authored
/// `contract: []` is a declared contract with no clauses, and no row can carry that.
///
/// # Errors
///
/// Propagates the [`ClauseRowError`] the row lift raises for a row the closed vocabulary
/// cannot admit.
pub fn root_contract(
    clauses: &[ClauseRow],
    assembly: &[AssemblyFactRow],
) -> Result<Contract, ClauseRowError> {
    if contract_declared(assembly, clauses, None) {
        root_contract_from_rows(clauses)
    } else {
        Ok(crate::builtin::root_contract())
    }
}

/// A contract with the clause rows of the invocation's joined locks naming `kind`
/// appended to it — the host's own contract, hardened.
///
/// The joined rows are lifted by the same [`clause_from_row`] the host's are: whatever
/// lock carried a row, it composes into the host corpus's selection for the kind it
/// names, and nothing downstream can tell the two apart. Appending is the whole
/// operation, and it is what bounds a layer to hardening: a joined row never replaces,
/// reorders, or deletes a host clause, so the host's reviewed contract still judges
/// every member it judged before. A joined row that would weaken a host clause simply
/// reports beside the one it cannot displace — visible, and inert on the verdict.
///
/// # Errors
///
/// As [`default_contract_from_rows`]: a joined row the closed vocabulary cannot admit
/// is a corrupt lock, refused rather than dropped.
pub fn with_joined_clauses(
    mut contract: Contract,
    joined: &[ClauseRow],
    kind: &str,
) -> Result<Contract, ClauseRowError> {
    for row in joined
        .iter()
        .filter(|row| row.kind.as_deref() == Some(kind))
    {
        contract.clauses.push(clause_from_row(row)?);
    }
    Ok(contract)
}

/// A lock clause row the closed predicate vocabulary cannot admit — an unknown
/// predicate or one missing its required argument, or an out-of-vocabulary severity.
/// Surfaced as a load error rather than a silent skip: the lock is tool-written, so a
/// row the SDK could not have emitted is corruption, not a tolerable hand-edit
/// (`specs/model/contract.md`, "clause": an unknown predicate is rejected at load).
#[derive(Debug, Clone, thiserror::Error, miette::Diagnostic)]
pub enum ClauseRowError {
    /// The row names a predicate outside the closed vocabulary, or omits an argument
    /// its predicate requires — either way no clause can be built.
    #[error(
        "lock clause row names predicate `{predicate}`, which is not in the closed \
         vocabulary or is missing a required argument"
    )]
    Predicate {
        /// The offending row's predicate key.
        predicate: String,
    },
    /// The row's severity label is outside the closed `required`/`advisory` vocabulary.
    #[error(
        "lock clause row for predicate `{predicate}` declares severity `{severity}`, \
         outside the closed `required`/`advisory` vocabulary"
    )]
    Severity {
        /// The offending row's predicate key.
        predicate: String,
        /// The unrecognized severity label.
        severity: String,
    },
    /// The row carries no address. Emit stamps one onto every row it writes, so a row
    /// without one never came from an emit.
    #[error(
        "lock clause row for predicate `{predicate}` carries no `label` — every emitted \
         clause row is stamped with its address, so a row without one is not a row emit wrote"
    )]
    Label {
        /// The offending row's predicate key.
        predicate: String,
    },
}

/// A duplicate identity key in an identity-indexed map — a row or value whose
/// key is already present. Surfaced as a load error rather than silently keeping
/// the last insert: the caller forbids duplicate keys, so a collision is corruption
/// rejected loud.
#[derive(Debug, Clone, thiserror::Error, miette::Diagnostic)]
#[error("duplicate identity key `{key}`")]
pub struct IdentityMapError {
    /// The colliding key.
    pub key: String,
}

/// Build a `BTreeMap<K, V>` from an iterator of key-value pairs, refusing on
/// duplicate identity keys. A map the caller builds must have unique keys; a
/// duplicate is corruption, not a shadowing rule.
///
/// # Errors
///
/// Returns [`IdentityMapError`] when a key appears more than once in the iterator.
pub fn collect_to_btree_refusing_duplicates<K, V, I>(
    iter: I,
) -> Result<BTreeMap<K, V>, IdentityMapError>
where
    K: Ord + std::fmt::Display + Clone,
    I: IntoIterator<Item = (K, V)>,
{
    let mut map = BTreeMap::new();
    for (key, value) in iter {
        if map.insert(key.clone(), value).is_some() {
            return Err(IdentityMapError {
                key: key.to_string(),
            });
        }
    }
    Ok(map)
}

/// Lift one clause row into its typed [`contract::Clause`] — its address, predicate,
/// severity, guidance, and cite.
/// `pub` (not `pub(crate)`): the `main` binary is a separate crate from this
/// library, so its requirement-nested lift needs this visible across the crate
/// boundary to wrap it, as `crate::builtin`'s embedded-lock lift also does.
///
/// # Errors
///
/// A row naming a predicate outside the closed vocabulary, missing a required
/// argument, carrying no address, or declaring an out-of-vocabulary severity is a
/// [`ClauseRowError`] — rejected loud, never a silently dropped clause (see
/// [`default_contract_from_rows`]).
pub fn clause_from_row(row: &ClauseRow) -> Result<contract::Clause, ClauseRowError> {
    let severity = severity_from_label(&row.severity).ok_or_else(|| ClauseRowError::Severity {
        predicate: row.predicate.clone(),
        severity: row.severity.clone(),
    })?;
    let predicate = contract::predicate_from_row(row).ok_or_else(|| ClauseRowError::Predicate {
        predicate: row.predicate.clone(),
    })?;
    // Lifted verbatim, never re-derived: the label the lock committed is the label
    // every finding prints, so the two cannot drift apart on a grammar change.
    let label = row.id.clone().ok_or_else(|| ClauseRowError::Label {
        predicate: row.predicate.clone(),
    })?;
    Ok(contract::Clause {
        label,
        severity,
        predicate,
        guidance: row.guidance.clone(),
        source: row.cite.clone(),
    })
}

/// Parse a severity label into the typed [`contract::Severity`] — the closed
/// `required`/`advisory` vocabulary a bare contract's own clauses declare. An
/// out-of-vocabulary label is `None`. `pub(crate)` so [`crate::dial`]'s
/// read-time severity parse reuses the identical vocabulary parse, never a
/// second copy.
pub(crate) fn severity_from_label(label: &str) -> Option<contract::Severity> {
    match label {
        "required" => Some(contract::Severity::Required),
        "advisory" => Some(contract::Severity::Advisory),
        _ => None,
    }
}

/// The shipped each-grain clause a typed requirement's `kind` facet sources —
/// "every satisfier is kind K" at `required` severity. The mechanism — the predicate shape and its `required`
/// severity — ships fixed with the requirement facet; only `kind` is
/// per-requirement author data, so [`crate::roster::selections`] calls this to
/// synthesize the clause fresh from [`Requirement::kind`] every run
/// rather than storing it on the requirement.
///
/// Synthesized rather than lifted, so its address is derived here from the same grammar
/// emit stamps a written row with — `requirement` is the owner, since the clause is the
/// requirement's demand and not the narrowed kind's.
#[must_use]
pub fn kind_narrowing_clause(requirement: &str, kind: &str) -> contract::Clause {
    let predicate = contract::Predicate::Kind {
        kind: kind.to_string(),
    };
    contract::Clause {
        label: contract::clause_label(
            Some(&contract::requirement_owner(requirement)),
            predicate.key(),
            None,
        ),
        severity: contract::Severity::Required,
        predicate,
        guidance: None,
        source: None,
    }
}

/// A kind's resolved units, the load faults its read collected, and the declaration rows
/// its layout members' documents declared — everything one [`resolve_kind_units`] pass
/// produces, returned together because it all comes off the one read of the one document
/// set. The rows are the layout reading's half that is not the unit's: a caller deriving
/// them from the returned units instead would parse every document a second time.
struct KindUnits {
    /// The kind's members resolved live off disk, in member-id order.
    units: Vec<Unit>,
    /// Frontmatter load faults collected during member discovery, rather than aborting.
    load_faults: Vec<crate::check::Diagnostic>,
    /// The rows the members' documents declare, in the same member-id order — empty for
    /// every kind but a layout one, whose members' collections, verbatim prose regions and
    /// `satisfies` claims lower here ([`drift::lower_layout_reading`]).
    layout_rows: drift::LayoutDocumentRows,
    /// The embedded members this kind's own read composed — a hook matcher group's
    /// handlers, keyed under the child kind this kind's `templates` column names. Empty for
    /// every kind whose members carry no nested entry of their own.
    composed_embedded: Vec<ComposedEmbeddedMember>,
}

/// One embedded member composed off its **host's own read**, rather than lifted from a
/// `nested_member` lock row: a hook matcher group's handler, read back out of the manifest
/// the group was read from.
///
/// The two sources are two, not one, because a registration row drops its `fields` at the
/// lock: a handler's values live in the
/// projected `settings.json` and nowhere else, exactly as its host hook's own fields
/// already do, so the manifest read is the only place they can come from. What the two
/// sources share is where they land — the one by-kind embedded corpus
/// ([`embedded_features_by_kind`]) every clause and edge ranges over.
#[derive(Debug, Clone, PartialEq)]
pub struct ComposedEmbeddedMember {
    /// The embedded kind these fields are a member of — the child kind the host kind's
    /// `templates` column names, the one place that fact lives.
    pub kind: String,
    /// The member's identity: its `<host-address>/<kind>/<key>` nested address
    /// ([`member_address::nested_address`]).
    pub address: String,
    /// The member's own fields, **raw** JSON as the host's read surfaced them — never
    /// stringified, so a handler's `timeout`, `args` and `headers` keep the types a `type`
    /// clause over them needs.
    pub fields: BTreeMap<String, serde_json::Value>,
}

/// A kind's resolved units and their extracted features — the corpus of members every
/// validator and reader consumes. Paired together to hoist the single `resolve_kind_units`
/// call per kind: both gate/explain and collect_directive_members use this data, and
/// computing it once per kind per run avoids a second disk read and parse pass.
pub struct KindUnitsAndFeatures {
    /// The kind's members resolved live off disk.
    pub units: Vec<Unit>,
    /// Each unit's extracted features in parallel order.
    pub features: Vec<extract::Features>,
    /// Frontmatter load faults collected during member discovery, rather than aborting.
    pub load_faults: Vec<crate::check::Diagnostic>,
    /// The embedded members this kind's own read composed ([`ComposedEmbeddedMember`]),
    /// carried out beside the units so the by-kind embedded corpus is assembled from the
    /// one read that produced the hosts rather than a second walk of the same manifests.
    pub composed_embedded: Vec<ComposedEmbeddedMember>,
}

impl KindUnitsAndFeatures {
    /// The ids of the units whose frontmatter the kind's leniency forgave.
    #[must_use]
    pub fn forgiven_ids(&self) -> BTreeSet<String> {
        self.units
            .iter()
            .filter(|unit| unit.forgiven)
            .map(|unit| unit.id.clone())
            .collect()
    }
}

/// The run's whole declaration family, assembled once for every consumer below.
pub struct LockFamily {
    /// The committed lock's rows, joined with every local-locus kind's read-time derived
    /// ones — the corpus's own declarations, the set that decides which kinds and members
    /// exist here.
    pub declarations: drift::Declarations,
    /// The clause rows of the locks this invocation joins, each already addressed under
    /// the layer that carried it ([`qualify_layer_label`]). Kept beside the corpus's own
    /// rows rather than merged into them: these declare nothing about what this harness
    /// *is* — they only add checks over what it already declares — and a consumer that
    /// reads them as the corpus's own would let a layer redefine the corpus.
    pub joined_clauses: Vec<drift::ClauseRow>,
    /// The requirement rows of the locks this invocation joins, each marked by the layer
    /// that declared it. Kept apart from the corpus's own roster for `joined_clauses`'
    /// reason: a joined requirement is another scope's demand, so nothing here judges its
    /// fill — the gate reads it only beside the host's own.
    pub joined_requirements: Vec<JoinedRequirement>,
    /// The top-level members the locks this invocation joins record, each marked by the
    /// layer that carried it — read only beside the host's own members, never as members
    /// of this corpus.
    pub joined_members: Vec<JoinedMember>,
    /// The patterns the locks this invocation joins declare, each marked by the layer that
    /// declared it — narrated beside the host's own, never resolved as this corpus's.
    pub joined_patterns: Vec<JoinedPattern>,
    /// Every lock this invocation joined, as `--layer` spelled it — the locks the rows
    /// above came off, kept beside them because a lock that carried no clause joined the
    /// run just the same and the announcement names the lock, never its contents.
    pub joined_locks: Vec<String>,
    /// Every local member the assembly read, by `<kind>:<id>` address, retained here
    /// beside the rows its read produced: the documents are uncommitted, so no consumer
    /// below can find them again short of re-walking the kind's glob — a second read that
    /// could disagree with this one about which members exist.
    pub local_members: Vec<String>,
    /// What every local member's verbatim prose regions captured, in the same read that
    /// produced the rows above — retained here for `local_members`' own reason: the
    /// documents are uncommitted, so these spans reach no lock and no consumer below can
    /// find them again short of a second walk that could disagree with this read about
    /// what the document says. The committed face's twin rows ride the lock
    /// ([`drift::layout_prose`]); `explain` reads the two as one set.
    pub local_layout_prose: Vec<drift::LayoutProseRow>,
    /// This machine's own dial: the severities it re-reads the clauses above at. Read
    /// with the rest of the family for the same one-read reason, and kept apart from both
    /// row sets for the joined clauses': a dial declares nothing about what this harness
    /// is, and adds no check to it either — it only re-weighs the checks the rows above
    /// already carry.
    pub dial: dial::Dial,
    /// Every embedded built-in kind with any lock-declared overlay applied, keyed by bare
    /// kind name. Computed once per invocation and shared with every consumer —
    /// [`kind_units_and_features`], [`admissibility::local_locus_admissibility`](crate::admissibility::local_locus_admissibility),
    /// [`admissibility::locus_collision_diagnostics`](crate::admissibility::locus_collision_diagnostics) — to hoist the computation cost
    /// per the cost doctrine.
    pub overlaid_builtin_kinds: BTreeMap<String, CustomKind>,
    /// The run's **effective kind set**: every kind this harness declares, keyed by bare
    /// name — the overlaid built-ins above merged with every custom kind the lock's own
    /// rows declare ([`declared_kinds_with_overlaid`]). Derived once per invocation here
    /// and shared with every consumer below — [`build_manifest_cache`] and
    /// [`resolve_kind_units`]'s nested-file scan — for `overlaid_builtin_kinds`' own
    /// reason: the derivation partitions every kind row and lifts every custom one, so it
    /// is whole-lock work, which the cost doctrine binds to one home with one invalidation,
    /// pinned at run granularity by [`declared_kinds_count`].
    ///
    /// Kept **beside** the overlaid map, never in place of it: a consumer that must tell a
    /// built-in from a custom kind — [`builtin_units_and_features_by_kind`], `gate`'s own
    /// `committed_member_sites` — reads a split this merged map does not carry.
    pub declared_kinds: BTreeMap<String, CustomKind>,
}

/// This kind's effective declaration: the committed lock's own kind-fact row when the
/// lock declares one that qualifies for overlay — matched by bare name, the kind's
/// whole identity — overlaid onto `kind`'s embedded declaration, or `kind` unchanged
/// when it doesn't: the **built-in lock**, the same declaration shape the engine
/// carries compiled-in for an unadopted harness. The `governs` locus — with its
/// exclusions and absence gates — overlays whenever the row declares one (a relocation
/// may declare no other diverging fact at all), `templates` only when the row declares
/// at least one, and `content` only when the row declares a layout — an empty row column
/// defers to `kind`'s own (always empty templates and a `File` body for a built-in),
/// never blanking a nonexistent override.
///
/// # Errors
///
/// Propagates errors from reading the kind-fact row.
pub fn overlay_builtin_kind(
    kind: &CustomKind,
    declarations: &drift::Declarations,
) -> Result<CustomKind, drift::LockRowError> {
    OVERLAY_BUILTIN_KIND_COUNT.with(|c| c.set(c.get() + 1));
    let mut matched = None;
    for row in &declarations.kinds {
        if row.name == kind.name && row_relocates_builtin(row, kind)? {
            matched = Some(row);
            break;
        }
    }
    let Some(row) = matched else {
        return Ok(kind.clone());
    };
    let mut overlaid = kind.clone();
    if let Some(root) = row
        .locus_root
        .clone()
        .filter(|_| !row.locus_glob.is_empty())
    {
        overlaid.governs = Some(kind::Governs {
            root,
            globs: row.locus_glob.clone(),
        });
        // The row's exclude belongs to the locus it rides beside: a relocation row
        // carries the built-in's exclusions its template still reaches, the rest
        // dropped by the author's emit, then any the author added — an exclude-only
        // relocation's included, whose row repeats the built-in's own root and glob —
        // so the row's column is the whole set.
        overlaid.excluded = row.exclude.clone();
        overlaid.absence_gates = kind::absence_gates_from_row(row)?;
    }
    if !row.templates.is_empty() {
        overlaid = overlaid.overlay_templates(&row.templates);
    }
    overlaid = overlaid.overlay_content(row.content.as_ref())?;
    Ok(overlaid)
}

/// Read one layout-content document at `file` into a [`Unit`] **and the declaration rows
/// it declares**, off the kind's declared `layout`: the frontmatter reads as on a
/// `file`-content kind, the body after it is the heading tree, the field sections fill the unit's fields (each slot's verbatim span, so a clause
/// ranges over it as a field). A declared-relationship edge slot is the exception: its
/// entries are addresses, folded onto the unit as a list field the reference graph resolves
/// live off the host's features — like a file member's frontmatter reference list — while
/// `satisfies` reaches the unit off the lock's own family, keyed by member id, not off the
/// document here. The id is the kind's unit shape over the file, exactly as a file-content
/// member's is. A document that does not fit the layout — a section missing,
/// structure no primitive admits — refuses loud through [`crate::layout::LayoutError`],
/// naming the file and heading.
///
/// The rows ride out beside the unit because they are the *other half of the one reading*:
/// a member's collections, prose regions and fill claims come off the same parse its fields
/// do, and a caller that wanted them separately would have to hand the text back to
/// [`crate::layout::Layout::read`] a second time. [`assemble_lock_family`] derives a
/// local-locus kind's rows from here, and a committed kind's collection entries too,
/// replacing the lock's stored ones.
///
/// # Errors
///
/// Returns a [`LayoutError`] if the document is unreadable, is not UTF-8, or does not fit
/// its declared layout, and the frontmatter adapter's refusal if its frontmatter is
/// malformed or names no id.
#[allow(clippy::too_many_arguments)]
fn layout_unit(
    bytes: &crate::bytes::Bytes,
    kind: &CustomKind,
    layout: &Layout,
    file: &Path,
    base: &Path,
    edge_fields: &BTreeSet<String>,
    host: Option<&str>,
    advisories: &mut Vec<crate::check::Diagnostic>,
) -> miette::Result<(Unit, drift::LayoutDocumentRows)> {
    // Through the counted door: this and the row derivation's own reach are the two sites
    // that load a layout document, and a count taken at one of them would pin a share of
    // the cost rather than the cost. The door reads the frontmatter as any file member's
    // and hands the read fault back unmapped, so it takes this adapter's own vocabulary.
    let document = drift::read_layout_document_member(bytes, kind, file, base).map_err(
        |fault| match fault {
            drift::LayoutDocumentFault::Read(err) => miette::Report::new(LayoutError::from(err)),
            drift::LayoutDocumentFault::Frontmatter(err) => miette::Report::new(err),
        },
    )?;
    advisories.extend(forgiven_yaml_advisory(&document));
    let forgiven = document.forgiven.is_some();
    let mut reading = layout.read(&document.body, file, edge_fields)?;
    let id = host_qualified(host, &kind.name, document.id);
    // The key every row below lowers under, spelled off the id just folded through the
    // grammar's one home: a top-level member's `<kind>:<name>`, a file child's whole
    // host-qualified address, which its id already is.
    let address = member_address::address_of(&kind.name, &id);
    // The one parse, split **by move** between its two consumers: the unit takes the
    // reading's field half, the rows take its member/prose/`satisfies` half. Neither copies
    // what the other holds, and neither goes back through `Layout::read` for it.
    let fields = std::mem::take(&mut reading.fields);
    let mut unit_edges = std::mem::take(&mut reading.edges);
    // `satisfies` is no unit field — it reaches the unit off the run's assembled family,
    // keyed by member id — so its entries stay with the half the rows lower from.
    if let Some(entries) = unit_edges.remove(kind::SATISFIES_EDGE_FIELD) {
        reading
            .edges
            .insert(kind::SATISFIES_EDGE_FIELD.to_string(), entries);
    }
    // The frontmatter's own fields first, then the layout's slots over them: a slot is the
    // body's declared structure, so where an author spells one name in both, the section
    // the layout reads wins.
    let mut frontmatter: BTreeMap<String, serde_json::Value> =
        document.fields.into_iter().collect();
    frontmatter.extend(
        fields
            .into_iter()
            .map(|(slot, span)| (slot, serde_json::Value::String(span))),
    );
    for (slot, entries) in unit_edges {
        frontmatter.insert(
            slot,
            serde_json::Value::Array(entries.into_iter().map(serde_json::Value::String).collect()),
        );
    }
    let rows = drift::lower_layout_reading(layout, &address, reading);
    Ok((
        Unit {
            id,
            frontmatter,
            body: document.body,
            source_path: file.to_path_buf(),
            satisfies: Vec::new(),
            satisfies_clauses: Vec::new(),
            forgiven,
        },
        rows,
    ))
}

/// One discovered source file as a raw [`Unit`], its id folded against `base` — the read
/// both file loci share, so a nested file child and a `governs`-scanned member differ only
/// in the base each composes under. **The one adapter dispatch**: a layout kind's document
/// is read under its declared layout — its field sections fill the unit's fields and its
/// remaining regions lower into the declaration rows returned beside it, a non-fitting
/// document refusing loud; a kind declaring the `json-document` or `toml-document` format
/// reads its whole artifact as one structured document through that grammar's adapter;
/// every other file kind reads through the generic frontmatter adapter. Only the layout
/// adapter declares rows — every other document's are the lock's — so the rest return none.
///
/// # Errors
///
/// Returns an error if the file is unreadable, malformed, or does not fit its declared
/// layout or format.
fn read_file_unit(
    bytes: &crate::bytes::Bytes,
    kind: &CustomKind,
    file: &Path,
    base: &Path,
    edge_fields: &BTreeSet<String>,
    host: Option<&str>,
    advisories: &mut Vec<crate::check::Diagnostic>,
) -> miette::Result<(Unit, drift::LayoutDocumentRows)> {
    // The layout adapter qualifies its own id: the rows it lowers beside the unit key by
    // the member's address, so the host must be in hand before the lowering, not folded on
    // after it. Every other adapter yields the unit alone and qualifies below.
    if let kind::Content::Layout(layout) = &kind.content {
        return layout_unit(
            bytes,
            kind,
            layout,
            file,
            base,
            edge_fields,
            host,
            advisories,
        );
    }
    let mut unit = match &kind.format {
        // Both document faces fold against the very base the frontmatter arm below receives
        // — the `drift::fold_base`-descended locus this function already holds — so a
        // file-shaped document's id is a fact about its placement, never about which grammar
        // its author declared.
        Some(kind::Format::JsonDocument) => {
            let raw = bytes
                .read_utf8(file)
                .map_err(json_manifest::JsonManifestError::from)?;
            json_manifest::DocumentMember::parse(kind, file, base, &raw)?.to_unit()
        }
        Some(kind::Format::TomlDocument) => {
            let raw = bytes
                .read_utf8(file)
                .map_err(toml_document::TomlDocumentError::from)?;
            toml_document::parse(kind, file, base, &raw)?.to_unit()
        }
        Some(kind::Format::YamlFrontmatter) | None => {
            let raw = bytes
                .read_utf8(file)
                .map_err(frontmatter::FrontmatterError::from)?;
            let source = frontmatter::Member::from_text_rooted(kind, &raw, file, base)?;
            advisories.extend(forgiven_yaml_advisory(&source));
            Unit {
                id: source.id.clone(),
                frontmatter: source.fields.iter().cloned().collect(),
                body: source.body.clone(),
                source_path: source.provenance.source_path.clone(),
                satisfies: Vec::new(),
                satisfies_clauses: Vec::new(),
                forgiven: source.forgiven.is_some(),
            }
        }
    };
    unit.id = host_qualified(host, &kind.name, unit.id);
    Ok((unit, drift::LayoutDocumentRows::default()))
}

/// The advisory a member draws when its kind's leniency forgave frontmatter YAML that does
/// not parse: the member loads with no fields set, so its field clauses stay silent and
/// this one finding names the keys its author wrote, which the runtime reads as unset.
fn forgiven_yaml_advisory(member: &frontmatter::Member) -> Option<crate::check::Diagnostic> {
    let forgiven = member.forgiven.as_ref()?;
    let unset = if forgiven.unset.is_empty() {
        "the member loads with no fields set".to_string()
    } else {
        let names: Vec<String> = forgiven
            .unset
            .iter()
            .map(|key| format!("`{key}`"))
            .collect();
        format!(
            "the member loads with no fields set, so {} read as unset",
            names.join(", ")
        )
    };
    Some(
        crate::check::Diagnostic::warn(
            "member.non-portable-yaml",
            member.provenance.source_path.display().to_string(),
            format!(
                "{}; {unset}, and none of its field clauses is checked",
                forgiven.detail
            ),
        )
        .with_guidance(Some(NON_PORTABLE_YAML_GUIDANCE.to_string())),
    )
}

/// The teaching [`forgiven_yaml_advisory`] carries: what each reader does with the block.
const NON_PORTABLE_YAML_GUIDANCE: &str = "Claude Code still loads a skill or command whose \
     frontmatter is not valid YAML: its docs say it loads with no fields set \
     (code.claude.com/docs/en/skills, retrieved 2026-11-25), and in the lab Claude Code 2.1.x \
     lists such a skill with its `description` verbatim (2026-11-25) — which of the two a \
     given release does is not settled. A strict YAML parser, as other harnesses use, \
     rejects the file. The usual cause is an unquoted value holding `: ` — quote it \
     (`description: \"Use when: …\"`) so every reader sees the same fields.";

/// This unit's **identity**: the whole `<host-address>/<kind>/<key>` address when the file
/// composed under a host's unit, the folded id itself when it is its own kind's top-level
/// member.
///
/// A nested member's identity *is* its address, and the file-child grain is no exception —
/// two hosts may each carry a `checklist`, and only the host segment tells them apart. The
/// key is the id the child's placement under its host's unit folded, so the template
/// pattern's shape is what keys the child, exactly as a `governs` scan's placement keys a
/// top-level member.
fn host_qualified(host: Option<&str>, kind: &str, id: String) -> String {
    match host {
        Some(host) => member_address::nested_address(host, kind, &id),
        None => id,
    }
}

/// Every kind this harness declares, keyed by bare name, using pre-overlaid builtin kinds
/// to avoid re-deriving the overlay. The `overlaid_builtin_kinds` should come from
/// [`LockFamily::overlaid_builtin_kinds`].
///
/// The **one** derivation of the effective kind set: [`assemble_lock_family`] runs it once
/// per invocation and publishes the result as [`LockFamily::declared_kinds`], which every
/// consumer takes instead. A second call site is a rebuild of whole-lock work, the shape
/// the cost doctrine forbids.
///
/// # Errors
///
/// Returns an error if the embedded kind set fails to load or a lock row falls outside a
/// closed vocabulary.
fn declared_kinds_with_overlaid(
    overlaid_builtin_kinds: &BTreeMap<String, CustomKind>,
    declarations: &drift::Declarations,
) -> miette::Result<BTreeMap<String, CustomKind>> {
    DECLARED_KINDS_COUNT.with(|c| c.set(c.get() + 1));
    let builtin_defs = builtin_kind::definitions();
    let mut kinds = overlaid_builtin_kinds.clone();
    let (custom_rows, _collisions) = partition_kind_rows(declarations, &builtin_defs)?;
    for row in custom_rows {
        kinds.insert(row.name.clone(), CustomKind::from_kind_fact_row(row)?);
    }
    resolve_subkinds(&mut kinds)?;
    cede_host_units(&mut kinds);
    Ok(kinds)
}

/// Cede each directory-unit host's unit subtree from the any-depth reaches that overlap
/// it: a kind — built-in or custom alike, ownership never privilege — whose unit is a
/// directory and whose template names a child kind holds every file under a member's
/// directory at any depth ([`kind::unit_subtree_pattern`]) over a locus whose `**` reaches
/// into that directory from outside it ([`kind::reaches_into_at_any_depth`]), so a
/// `CLAUDE.md` inside a nested skill's directory is the skill's and never `memory`'s, with
/// no exclusion pattern on `memory`'s row. The more specific claim holds the document: a
/// fixed-depth locus, or one whose reach starts inside the host's unit, claims there
/// deliberately and keeps its documents. Derived off the host's effective — overlaid —
/// locus, so a relocated host cedes where it now lives. The host's own subkinds keep its
/// subtree: their documents lie in it by construction.
fn cede_host_units(kinds: &mut BTreeMap<String, CustomKind>) {
    cede_folder_claims(kinds);
    let subtrees: Vec<(String, String)> = kinds
        .iter()
        .filter(|(_, host)| {
            host.unit_shape == Some(kind::UnitShape::Directory) && !host.templates.is_empty()
        })
        .filter_map(|(name, host)| Some((name, host.governs.as_ref()?)))
        .flat_map(|(name, governs)| {
            governs
                .patterns()
                .into_iter()
                .filter_map(|pattern| Some((name.clone(), kind::unit_subtree_pattern(&pattern)?)))
        })
        .collect();
    if subtrees.is_empty() {
        return;
    }
    let descends = |kinds: &BTreeMap<String, CustomKind>, name: &str, host: &str| {
        let mut seen = BTreeSet::new();
        let mut at = name;
        while seen.insert(at) {
            if at == host {
                return true;
            }
            match kinds.get(at).and_then(|kind| kind.base.as_deref()) {
                Some(base) => at = base,
                None => break,
            }
        }
        false
    };
    let names: Vec<String> = kinds.keys().cloned().collect();
    for name in names {
        let Some(patterns) = kinds
            .get(&name)
            .and_then(|kind| kind.governs.as_ref())
            .map(kind::Governs::patterns)
        else {
            continue;
        };
        let cedes: Vec<drift::CedeRow> = subtrees
            .iter()
            .filter(|(host, subtree)| {
                !descends(kinds, &name, host)
                    && patterns
                        .iter()
                        .any(|pattern| kind::reaches_into_at_any_depth(pattern, subtree))
            })
            .map(|(host, subtree)| drift::CedeRow {
                to: host.clone(),
                pattern: subtree.clone(),
            })
            .collect();
        let Some(kind) = kinds.get_mut(&name) else {
            continue;
        };
        for subtree in cedes {
            if !kind.ceded.contains(&subtree) {
                kind.ceded.push(subtree);
            }
        }
    }
}

/// Cede each any-depth folder claim's documents from the bare any-depth file reaches that
/// overlap it ([`kind::yields_to_folder_claim`]): a `CLAUDE.md` in a nested
/// `.claude/output-styles/` is the output style's, never `memory`'s — the most specific
/// claim holds it, at every depth the folder can sit.
fn cede_folder_claims(kinds: &mut BTreeMap<String, CustomKind>) {
    let patterns_of = |kind: &CustomKind| {
        kind.governs
            .as_ref()
            .map_or_else(Vec::new, kind::Governs::patterns)
    };
    let claims: Vec<(String, String)> = kinds
        .iter()
        .flat_map(|(name, kind)| {
            patterns_of(kind)
                .into_iter()
                .map(move |pattern| (name.clone(), pattern))
        })
        .collect();
    for (name, kind) in kinds.iter_mut() {
        for reach in patterns_of(kind) {
            for (holder, claim) in &claims {
                let cede = drift::CedeRow {
                    to: holder.clone(),
                    pattern: claim.clone(),
                };
                if holder != name
                    && kind::yields_to_folder_claim(&reach, claim)
                    && !kind.ceded.contains(&cede)
                {
                    kind.ceded.push(cede);
                }
            }
        }
    }
}

/// The program's kind rows, each carrying its **claim resolutions** — the cedes the
/// effective kind set ([`effective_kinds`]) derives — so the lock records them and emit's
/// placement reads them off the row. Computed here once, over the whole kind set, so the
/// answer emit records is the one `check` derives; a cede the program's row carried is
/// replaced, never merged.
///
/// A kind set that does not lift records no resolution: emit is not where a corrupt kind
/// row is refused — every verb's load refuses that lock, naming the row — so the rows pass
/// through with their cedes cleared.
#[must_use]
pub fn resolved_kind_rows(declarations: &drift::Declarations) -> Vec<drift::KindFactRow> {
    let effective = effective_kinds(declarations).unwrap_or_default();
    declarations
        .kinds
        .iter()
        .map(|row| drift::KindFactRow {
            ceded: effective
                .get(&row.name)
                .map(|kind| kind.ceded.clone())
                .unwrap_or_default(),
            ..row.clone()
        })
        .collect()
}

/// The effective kind set — every built-in overlaid by its relocation, every custom kind,
/// every subkind bound to its base — for a verb that reads kinds without assembling a
/// [`LockFamily`] (`schema`), so it sees the kinds `check` sees with no discovery walk.
///
/// # Errors
///
/// As [`declared_kinds_with_overlaid`].
pub fn effective_kinds(
    declarations: &drift::Declarations,
) -> miette::Result<BTreeMap<String, CustomKind>> {
    let mut overlaid = BTreeMap::new();
    for kind in builtin_kind::definitions().values() {
        overlaid.insert(kind.name.clone(), overlay_builtin_kind(kind, declarations)?);
    }
    declared_kinds_with_overlaid(&overlaid, declarations)
}

/// Bind every subkind in `kinds` to its base, bases first: the subkind takes each fact its
/// row leaves undeclared from the base — the extraction and relationships the base's lift
/// attaches by name included, its documented field defaults too — and the base cedes the subkind's locus, so a document there
/// is the subkind's one member. A base's bare-root file is a locus fact like its `governs`,
/// so a subkind, governing its own locus, never takes it.
///
/// # Errors
///
/// Returns a [`drift::LockRowError::Subkind`] when a base names no kind in play, the base
/// chain cycles, exactly one side governs a file locus, or the subkind's locus does not
/// lie within the base's.
fn resolve_subkinds(kinds: &mut BTreeMap<String, CustomKind>) -> Result<(), drift::LockRowError> {
    let refuse = |kind: &CustomKind, base: &str, reason: String| drift::LockRowError::Subkind {
        kind: kind.name.clone(),
        base: base.to_string(),
        reason,
    };
    // An embedded kind is named by the host that templates it and need take no row of its
    // own, so a base hosted that way ends the chain with no facts to inherit.
    let hosted = hosted_embedded_kinds(kinds);
    let mut ordered: Vec<(usize, String)> = Vec::new();
    for kind in kinds.values() {
        let Some(base) = &kind.base else { continue };
        let mut depth = 0;
        let mut seen = BTreeSet::from([kind.name.as_str()]);
        let mut at = base.as_str();
        loop {
            let Some(next) = kinds.get(at) else {
                if hosted.contains(at) && kind.governs.is_none() {
                    break;
                }
                return Err(refuse(
                    kind,
                    base,
                    format!("no kind named `{at}` is declared"),
                ));
            };
            if !seen.insert(at) {
                return Err(refuse(kind, base, "its base chain cycles".to_string()));
            }
            depth += 1;
            match &next.base {
                Some(up) => at = up,
                None => break,
            }
        }
        ordered.push((depth, kind.name.clone()));
    }
    ordered.sort();
    for (_, name) in ordered {
        let sub = kinds[&name].clone();
        let Some(base_name) = sub.base.clone() else {
            continue;
        };
        let Some(base) = kinds.get(&base_name) else {
            continue;
        };
        // A nested subkind governs no path: the host template naming it places its
        // documents, so it cedes nothing and the base keeps every placement its own hosts give.
        let ceded = match (&sub.governs, &base.governs) {
            (None, None) => None,
            (Some(own), Some(inherited)) => {
                // Each of the subkind's templates lies within one of the base's.
                let base_patterns = inherited.patterns();
                let patterns = own.patterns();
                if let Some(outside) = patterns.iter().find(|pattern| {
                    !base_patterns
                        .iter()
                        .any(|base_pattern| kind::locus_within(pattern, base_pattern))
                }) {
                    return Err(refuse(
                        &sub,
                        &base_name,
                        format!(
                            "its locus `{outside}` lies outside the base's `{}`",
                            base_patterns.join("`, `")
                        ),
                    ));
                }
                Some(patterns)
            }
            (Some(_), None) => {
                return Err(refuse(
                    &sub,
                    &base_name,
                    "the base is nested, so its host's template places the subkind's documents, and a nested subkind governs no locus of its own".to_string(),
                ));
            }
            (None, Some(_)) => {
                return Err(refuse(
                    &sub,
                    &base_name,
                    "a subkind governs a locus within its base's, and this one governs no file locus".to_string(),
                ));
            }
        };
        let mut bound = sub;
        bound.format = bound.format.or(base.format);
        bound.unit_shape = bound.unit_shape.or_else(|| base.unit_shape.clone());
        if bound.registration.is_empty() {
            bound.registration.clone_from(&base.registration);
        }
        if bound.templates.is_empty() {
            bound.templates.clone_from(&base.templates);
        }
        if bound.content == kind::Content::File {
            bound.content = base.content.clone();
        }
        if bound.commitment.is_none() {
            bound.commitment = base.commitment;
        }
        bound.extraction = inherited_extraction(&base.extraction, &bound.extraction);
        // The base's format reads its fields this way, and the subkind's members are read
        // through it: a field the runtime defaults defaults the same in the subkind.
        for (field, value) in &base.field_defaults {
            bound
                .field_defaults
                .entry(field.clone())
                .or_insert_with(|| value.clone());
        }
        let own_fields: BTreeSet<String> = bound
            .relationships
            .iter()
            .map(|edge| edge.field.clone())
            .collect();
        let inherited_edges: Vec<Edge> = base
            .relationships
            .iter()
            .filter(|edge| !own_fields.contains(&edge.field))
            .map(|edge| Edge {
                from: bound.name.clone(),
                ..edge.clone()
            })
            .collect();
        bound.relationships.extend(inherited_edges);
        kinds.insert(name.clone(), bound);
        if let (Some(patterns), Some(base)) = (ceded, kinds.get_mut(&base_name)) {
            for pattern in patterns {
                base.ceded.push(drift::CedeRow {
                    to: name.clone(),
                    pattern,
                });
            }
        }
    }
    Ok(())
}

/// A subkind's extractor: every primitive its base composes — the base's row-less
/// extraction facts (declared field keys, a directive grammar) included — in the base's
/// order, then each primitive the subkind's own row adds.
fn inherited_extraction(base: &kind::Extraction, own: &kind::Extraction) -> kind::Extraction {
    let mut primitives = base.primitives().to_vec();
    for primitive in own.primitives() {
        if !primitives.contains(primitive) {
            primitives.push(primitive.clone());
        }
    }
    kind::Extraction::new(primitives)
}

/// Every kind some kind in `kinds` names as an embedded child: a path-less template layer,
/// or a layout collection's member kind.
fn hosted_embedded_kinds(kinds: &BTreeMap<String, CustomKind>) -> BTreeSet<String> {
    let mut hosted = BTreeSet::new();
    for kind in kinds.values() {
        let templated = kind
            .templates
            .iter()
            .filter(|template| template.path.is_none())
            .map(|template| template.kind.clone());
        hosted.extend(templated);
        if let kind::Content::Layout(layout) = &kind.content {
            hosted.extend(layout.regions.iter().filter_map(|region| match region {
                crate::layout::LayoutRegion::Collection { member_kind, .. } => {
                    Some(member_kind.clone())
                }
                _ => None,
            }));
        }
    }
    hosted
}

/// A custom kind row's own lift, taken off the run's published effective kind set rather
/// than lifted again over the same row — the one home for that lookup, which both `gate`'s
/// and `explain`'s custom-row loops reach through.
///
/// The lookup is **total** by construction: `declared_kinds` keys every custom kind by the
/// bare name the row and its kind share, derived from the same `partition_kind_rows` split
/// every caller ranges over. The refusal below therefore names an impossible state — a
/// published set that lost a row its own split carries — and is loud rather than silent so
/// the impossibility cannot pass as an empty kind.
///
/// # Errors
///
/// Returns an error if the name is absent from the published set.
pub fn published_kind_lift<'a>(
    declared_kinds: &'a BTreeMap<String, CustomKind>,
    name: &str,
) -> miette::Result<&'a CustomKind> {
    declared_kinds.get(name).ok_or_else(|| {
        miette::miette!(
            "kind `{name}` is declared by the lock but absent from the run's effective kind set"
        )
    })
}

/// A manifest `kind`'s registration members as raw [`Unit`]s — every `hooks.<Event>` (or
/// `mcpServers.*`) entry the host manifest carries at the kind's declared collection
/// `address`, read from the pre-populated [`ManifestCache`] built once per manifest path.
/// A member's id is its [`name`](json_manifest::RegistrationMember::name) — its
/// collection key plus whatever the entry shape lifts onto it — while the bare key
/// surfaces under the address's key field when it names one (`hooks.<Event>` → `event`),
/// so a clause can range over the lifecycle event a hook keys at. `satisfies` is left
/// empty here — the caller folds it in off the lock, exactly as for a file member.
///
/// Beside the units, the **embedded members** each entry nests: a matcher group's handlers
/// arrive from the read kind-less ([`json_manifest::RegistrationMember::members`]), and
/// this is the one site that knows the host kind, so this is where they become members of
/// the child kind the host's `templates` column names — keyed
/// `<host-address>/<kind>/<position>`. The host segment is the member's own name and
/// nothing shorter (`hook:PostToolUse:Edit|Write/handler/0`): a handler under a
/// matcher-bearing group whose host segment were the bare key would name no member at
/// all, and where two groups share an event, both handlers would name one address. A
/// host kind templating no embedded layer nests nothing, so its entries' nested column,
/// if any, composes no member: the child kind is the host's declared fact, never a name
/// this read invents.
///
/// # Errors
///
/// Returns an error if the manifest cannot be discovered or read.
fn manifest_units(
    disc: &import::Discovery,
    kind: &CustomKind,
    address: &CollectionAddress,
    cache: &ManifestCache,
    diagnostics: &mut Vec<crate::check::Diagnostic>,
) -> miette::Result<(Vec<Unit>, Vec<ComposedEmbeddedMember>)> {
    let (Some(governs),) = (&kind.governs,) else {
        return Ok((Vec::new(), Vec::new()));
    };
    // The embedded layer's child kind, when this kind templates one. An embedded template
    // carries no `path` — that spelling is the file-child layer's (`kind::Template::path`).
    let embedded_kind = kind
        .templates
        .iter()
        .find(|template| template.path.is_none())
        .map(|template| template.kind.clone());
    let files = import::discover_kind_files(disc, kind, governs, import::LocalOverride::Honored);
    let mut units = Vec::new();
    let mut composed = Vec::new();
    let collection = address.key_path.collection_key();
    for file in files {
        if let Some((manifest, _)) = cache.get(&file) {
            let source_path = manifest.provenance.source_path.clone();
            diagnostics.extend(
                manifest
                    .rejected_collections
                    .iter()
                    .filter(|rejected| rejected.key == collection)
                    .map(|rejected| rejected_collection_finding(&source_path, rejected)),
            );
            for member in &manifest.members {
                if member.collection != collection {
                    continue;
                }
                let unit = member.to_unit(address, &source_path);
                if let Some(embedded_kind) = &embedded_kind {
                    let host = member_address::address_of(&kind.name, &unit.id);
                    for (position, fields) in &member.members {
                        composed.push(ComposedEmbeddedMember {
                            kind: embedded_kind.clone(),
                            address: member_address::nested_address(
                                &host,
                                embedded_kind,
                                &position.to_string(),
                            ),
                            fields: fields.clone(),
                        });
                    }
                }
                units.push(unit);
            }
        }
    }
    Ok((units, composed))
}

/// The finding a declared collection draws when its value is not the object the runtime
/// requires: its registrations never load, and the value stays in the file's residue.
pub(crate) fn rejected_collection_finding(
    source_path: &Path,
    rejected: &json_manifest::RejectedCollection,
) -> crate::check::Diagnostic {
    crate::check::Diagnostic::error(
        "manifest.rejected-collection",
        source_path.display().to_string(),
        format!(
            "`{}` is {} {}, not an object, so Claude Code rejects it and none of its entries registers",
            rejected.key,
            if rejected.json_type.starts_with(['a', 'i', 'o']) { "an" } else { "a" },
            rejected.json_type
        ),
    )
    .with_guidance(Some(REJECTED_COLLECTION_GUIDANCE.to_string()))
}

/// The teaching [`rejected_collection_finding`] carries: what the runtime does with it.
const REJECTED_COLLECTION_GUIDANCE: &str = "A registration collection is an object keyed by \
     entry name. Claude Code rejects an `.mcp.json` whose `mcpServers` is anything else \
     (probed against Claude Code 2.1.332, 2026-11-27), and skips a settings value its schema \
     rejects while the rest of the file applies (code.claude.com/docs/en/settings, \
     \"Fix a broken settings file\", retrieved 2026-11-27). Rewrite the value as an object, \
     or remove the key.";

/// Map a frontmatter load fault to a diagnostic, or return the error to propagate.
/// Called from both discovery branches in [`resolve_kind_units`] to avoid duplication.
/// Handles the three known load-fault cases (NoId, NoNamedFieldId, Malformed) by
/// creating a member.load-fault diagnostic; any other frontmatter error or non-frontmatter
/// error is returned to be re-raised.
fn frontmatter_fault_diagnostic(
    err: miette::Report,
) -> Result<crate::check::Diagnostic, miette::Report> {
    match err.downcast::<frontmatter::FrontmatterError>() {
        Ok(frontmatter::FrontmatterError::NoId { path, shape }) => {
            Ok(crate::check::Diagnostic::error(
                "member.load-fault",
                path.display().to_string(),
                format!("member has no {}-shape id from its path", shape),
            ))
        }
        Ok(frontmatter::FrontmatterError::NoNamedFieldId { path, field }) => {
            Ok(crate::check::Diagnostic::error(
                "member.load-fault",
                path.display().to_string(),
                format!("member has no `{}` frontmatter field to name it", field),
            ))
        }
        Ok(frontmatter::FrontmatterError::Malformed { path, detail }) => {
            Ok(crate::check::Diagnostic::error(
                "member.load-fault",
                path.display().to_string(),
                format!("frontmatter block {}", detail),
            ))
        }
        Ok(fm_err) => Err(miette::Report::new(fm_err)),
        Err(err) => Err(err),
    }
}

/// A kind's members, resolved live off disk — the one corpus both `gate` and `explain`
/// range over. The `kind` is the pre-overlaid form from [`LockFamily::overlaid_builtin_kinds`]
/// and `declared_kinds` the run's whole effective kind set from
/// [`LockFamily::declared_kinds`] — a locus-less kind's host is found in it, and taking it
/// rather than re-deriving it is what keeps that whole-lock derivation off the per-kind
/// path;
/// every member is discovered by walking its `governs` locus, read straight off harness
/// disk so the corpus can never drift from a stale copy; its `satisfies` fill edges come from the run's assembled
/// [`drift::SatisfiesRow`] family, keyed by member id — a committed
/// member's row off the lock, a local member's derived at
/// [`assemble_lock_family`], so this read never re-decides which source it has. Its
/// rationale-carrying `satisfies_clauses` mirrors it: a lock-declared row narrates as a
/// rationale-less [`document::Satisfies`] — the lock row carries
/// no rationale text — so `explain` can never disagree with the gate about which
/// requirements a member fills.
///
/// Frontmatter load faults (malformed YAML, missing id field) are collected as
/// diagnostics rather than aborting the read, so remaining members are still
/// discovered and checked.
///
/// A layout kind's members also yield the declaration rows their documents declare
/// ([`KindUnits::layout_rows`]) — the other half of the reading their fields came off,
/// carried out rather than re-derived, since deriving them again means parsing every
/// document a second time.
///
/// # Errors
///
/// Returns an error if a source file is unreadable or malformed (non-frontmatter errors),
/// or a governed directory cannot be enumerated. Frontmatter-specific errors (NoId,
/// NoNamedFieldId, Malformed) are collected as diagnostics, not propagated.
fn resolve_kind_units(
    kind: &CustomKind,
    disc: &import::Discovery,
    declarations: &drift::Declarations,
    cache: &ManifestCache,
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> miette::Result<KindUnits> {
    RESOLVE_KIND_UNITS_COUNT.with(|c| c.set(c.get() + 1));
    let edge_fields = kind.edge_field_slots(&declarations.assembly)?;
    let mut load_fault_diagnostics = Vec::new();

    // Each read member paired with the rows its own document declared, so the two travel
    // together through the sort below and the rows come out in member-id order — the order
    // a second pass over the sorted units would have produced.
    let mut composed_embedded = Vec::new();
    let mut read: Vec<(Unit, drift::LayoutDocumentRows)> =
        match (&kind.content, &kind.collection_address, &kind.governs) {
            (kind::Content::Fields, Some(address), _) => {
                let (units, composed) =
                    manifest_units(disc, kind, address, cache, &mut load_fault_diagnostics)?;
                composed_embedded = composed;
                units
                    .into_iter()
                    .map(|unit| (unit, drift::LayoutDocumentRows::default()))
                    .collect()
            }
            (_, _, None) => {
                let mut child_units = Vec::new();
                for found in import::discover_nested_file(
                    disc,
                    kind,
                    declared_kinds,
                    import::LocalOverride::Honored,
                ) {
                    // Host-scoped identity, never corpus-wide by name: the host's address
                    // is the first segment of the address this child wears, so two hosts
                    // may each carry a same-named child and each still names one member.
                    // The identity comes off the unit the recursive scan handed back, so a
                    // host that is itself a nested file child contributes its **own whole
                    // address** — `address_of` makes that discrimination once, and reads
                    // it at whatever depth the walk descended to.
                    let (host, base) = nested_host_and_base(&found);
                    match read_file_unit(
                        disc.bytes(),
                        kind,
                        &found.file,
                        &base,
                        &edge_fields,
                        Some(&host),
                        &mut load_fault_diagnostics,
                    ) {
                        Ok(read) => child_units.push(read),
                        Err(err) => match frontmatter_fault_diagnostic(err) {
                            Ok(diagnostic) => load_fault_diagnostics.push(diagnostic),
                            Err(err) => return Err(err),
                        },
                    }
                }
                child_units
            }
            (_, _, Some(governs)) => {
                let mut file_units = Vec::new();
                for file in
                    import::discover_kind_files(disc, kind, governs, import::LocalOverride::Honored)
                {
                    let base = governed_fold_base(disc, governs, &file);
                    match read_file_unit(
                        disc.bytes(),
                        kind,
                        &file,
                        &base,
                        &edge_fields,
                        None,
                        &mut load_fault_diagnostics,
                    ) {
                        Ok(read) => file_units.push(read),
                        Err(err) => match frontmatter_fault_diagnostic(err) {
                            Ok(diagnostic) => load_fault_diagnostics.push(diagnostic),
                            Err(err) => return Err(err),
                        },
                    }
                }
                file_units
            }
        };

    for (unit, _) in &mut read {
        let address = member_address::address_of(&kind.name, &unit.id);
        for row in &declarations.satisfies {
            if row.member != address && row.member != unit.id {
                continue;
            }
            if !unit.satisfies.contains(&row.requirement) {
                unit.satisfies.push(row.requirement.clone());
            }
            if !unit
                .satisfies_clauses
                .iter()
                .any(|clause| clause.requirement == row.requirement)
            {
                unit.satisfies_clauses
                    .push(document::Satisfies::new(row.requirement.clone()));
            }
        }
    }

    read.sort_by(|a, b| a.0.id.cmp(&b.0.id));
    let mut units = Vec::with_capacity(read.len());
    let mut layout_rows = drift::LayoutDocumentRows::default();
    for (unit, rows) in read {
        layout_rows.nested.extend(rows.nested);
        layout_rows.satisfies.extend(rows.satisfies);
        layout_rows.prose.extend(rows.prose);
        units.push(unit);
    }
    Ok(KindUnits {
        units,
        load_faults: load_fault_diagnostics,
        layout_rows,
        composed_embedded,
    })
}

/// The fold base a governed kind's top-level member ids fold against: the locus root,
/// descended through the segments its glob spells literally ([`drift::fold_base`]). The
/// one spelling of it, read by the `governs` scan above and by the per-site derivations
/// below, so a member's address is one fact whichever reader asks. A several-template
/// locus folds each document against the template it sits at ([`kind::Governs::glob_at`]).
fn governed_fold_base(disc: &import::Discovery, governs: &kind::Governs, file: &Path) -> PathBuf {
    let root = disc.locus_root(governs);
    let glob = governs.glob_at(&root, file);
    drift::fold_base(&root, glob)
}

/// Which bytes a per-site address derivation reads its identity off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteIdentity<'a> {
    /// The document on disk, read through the layout door exactly as `check`'s scan
    /// reads it — every unit shape, a `named-field` identity included.
    OnDisk,
    /// A pending write's bytes, not on disk yet: read as the on-disk document would be
    /// where the bytes are known, else off the placement alone — where a `named-field`
    /// identity, the document's own frontmatter, has no answer.
    Pending(Option<&'a str>),
}

/// The member address `check`'s `governs` scan gives the top-level `kind` document at
/// `file` under the harness `disc` owns — `<kind>:<id>`, its id folded against the
/// fold base (`governed_fold_base`) the scan folds against — for a reader that holds one site
/// rather than the whole walk (`temper guard`'s layout half of `locus-declared`).
///
/// [`None`] for a kind governing no locus (a nested child's address composes from its
/// host), for a document whose identity cannot be read — a load fault `check` reports as
/// its own finding, never an undeclared member — and, for pending bytes not in hand, a
/// `named-field` identity the placement cannot answer.
#[must_use]
pub fn governed_member_address(
    kind: &CustomKind,
    disc: &import::Discovery,
    file: &Path,
    identity: SiteIdentity<'_>,
) -> Option<String> {
    let governs = kind.governs.as_ref()?;
    let base = governed_fold_base(disc, governs, file);
    let id = site_id(disc.bytes(), kind, file, &base, identity)?;
    Some(member_address::address_of(&kind.name, &id))
}

/// The member address `check`'s nested-file scan gives the child `found` names — the
/// host-qualified `<host-address>/<kind>/<key>` of a `kind` that governs no locus of its
/// own — for a reader holding one discovered child rather than the whole scan
/// (`temper guard`'s layout half of `locus-declared`). [`None`] where the identity
/// cannot be read, as for [`governed_member_address`].
#[must_use]
pub fn hosted_member_address(
    kind: &CustomKind,
    disc: &import::Discovery,
    found: &import::NestedFileUnit,
    identity: SiteIdentity<'_>,
) -> Option<String> {
    let (host, base) = nested_host_and_base(found);
    let id = site_id(disc.bytes(), kind, &found.file, &base, identity)?;
    Some(member_address::address_of(
        &kind.name,
        &host_qualified(Some(&host), &kind.name, id),
    ))
}

/// A discovered nested child's host address and the base its key folds against — the
/// locus its host template's pattern spells literally, not the bare unit: `notes/*.md`
/// places every member under `notes/`, so that segment is locus and the key is the stem
/// the author declared. The one derivation `check`'s scan and the guard's sites share.
fn nested_host_and_base(found: &import::NestedFileUnit) -> (String, PathBuf) {
    (
        member_address::address_of(&found.host_kind, &found.host_name),
        drift::fold_base(&found.host_unit, &found.pattern),
    )
}

/// The bare id `kind`'s document at `file` folds against `base`, read off the bytes
/// `identity` names. [`None`] for a load fault, or a `named-field` identity pending bytes
/// cannot answer.
fn site_id(
    bytes: &crate::bytes::Bytes,
    kind: &CustomKind,
    file: &Path,
    base: &Path,
    identity: SiteIdentity<'_>,
) -> Option<String> {
    let file = crate::path::normalize_path(file);
    Some(match identity {
        SiteIdentity::OnDisk => {
            drift::read_layout_document_member(bytes, kind, &file, base)
                .ok()?
                .id
        }
        SiteIdentity::Pending(Some(text)) => {
            crate::frontmatter::Member::from_text_rooted(kind, text, &file, base)
                .ok()?
                .id
        }
        SiteIdentity::Pending(None) => {
            if matches!(
                kind.unit_shape,
                Some(kind::UnitShape::NamedField { .. } | kind::UnitShape::NamedFieldOrFile { .. })
            ) {
                return None;
            }
            extract::unit_shape_id(
                kind.unit_shape.as_ref(),
                &file,
                base,
                kind.template_at(base, &file),
                |_| None,
            )
            .ok()?
        }
    })
}

/// Seat a layout host's collection entries in its own fields, so a host path over them
/// (`invariant[*].test`) addresses each entry as the path grammar addresses any element.
///
/// An entry is a member of its kind in every respect, addressed from its host as well as
/// on its own: each member collection keys under its `member_kind` to the host's entries
/// of that kind, in document order, each an object of its leaves — its field sections,
/// its reserved own-span `prose` leaf, and one layer of its own sub-collections keyed by
/// collection name. The entries are the host's [`nested_members`] already resolved off the
/// run's assembled rows, so a committed host and a local host read identically.
///
/// A collection with no entries seats nothing, the way an unfilled field section reads
/// absent: a `required` over the collection is the floor that says "at least one", and a
/// host path over no entries has no element to fault. A field of the same name already on
/// the host (a slot or a frontmatter key) is the authored value and is left standing.
///
/// [`nested_members`]: extract::Features::nested_members
fn fold_collection_entries(layout: &Layout, features: &mut extract::Features) {
    for region in &layout.regions {
        let crate::layout::LayoutRegion::Collection { member_kind, .. } = region else {
            continue;
        };
        let entries: Vec<serde_json::Value> = features
            .nested_members
            .iter()
            .filter(|member| member.kind == *member_kind)
            .map(entry_value)
            .collect();
        if entries.is_empty() {
            continue;
        }
        features
            .fields
            .entry(member_kind.clone())
            .or_insert(serde_json::Value::Array(entries));
    }
}

/// One embedded member as the object a host path walks: its leaves as strings, then each
/// of its sub-collections as an array of its entries' own objects, under the collection's
/// name. A leaf and a sub-collection sharing a name keep the leaf, the authored span.
fn entry_value(member: &extract::EmbeddedMember) -> serde_json::Value {
    let mut object: serde_json::Map<String, serde_json::Value> = member
        .leaves
        .iter()
        .map(|(leaf, value)| (leaf.clone(), value.to_json()))
        .collect();
    for entry in &member.members {
        let slot = object
            .entry(entry.collection.clone())
            .or_insert_with(|| serde_json::Value::Array(Vec::new()));
        if let serde_json::Value::Array(entries) = slot {
            entries.push(entry_value(&entry.member));
        }
    }
    serde_json::Value::Object(object)
}

/// A kind's members' extracted [`extract::Features`] — [`resolve_kind_units`]
/// run through the kind's own composed extraction,
/// each member's nested-member facts resolved off the run's assembled `nested_members`
/// rows by address ([`builtin_kind::features`]), never by re-parsing its rendered body.
/// Both units and features are returned together to avoid a second resolution pass.
/// The `kind` parameter should be the pre-overlaid form from [`LockFamily::overlaid_builtin_kinds`],
/// and `declared_kinds` the run's hoisted effective kind set from
/// [`LockFamily::declared_kinds`].
///
/// # Errors
///
/// As [`resolve_kind_units`].
pub fn kind_units_and_features(
    kind: &CustomKind,
    disc: &import::Discovery,
    declarations: &drift::Declarations,
    cache: &ManifestCache,
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> miette::Result<KindUnitsAndFeatures> {
    let KindUnits {
        units,
        load_faults,
        // The rows are the assembly pass's to consume ([`assemble_lock_family`]); a
        // feature read ranges over the family that pass already assembled.
        layout_rows: _,
        composed_embedded,
    } = resolve_kind_units(kind, disc, declarations, cache, declared_kinds)?;
    let features = units
        .iter()
        .map(|unit| {
            let mut features = builtin_kind::features(kind, unit, &declarations.nested_members);
            if let kind::Content::Layout(layout) = &kind.content {
                fold_collection_entries(layout, &mut features);
            }
            // A top-level runner's edge — a settings member's status line naming its tool
            // — folds on at the member's own address, exactly as a handler's does.
            let address = member_address::address_of(&kind.name, &unit.id);
            fold_runs(&mut features.fields, &address, &declarations.runs);
            features
        })
        .collect();
    Ok(KindUnitsAndFeatures {
        units,
        features,
        load_faults,
        composed_embedded,
    })
}

/// Resolve every embedded built-in kind's discovered units and features off `harness_root`,
/// keyed by bare kind name — the one loop that both `gate` and `explain` range over.
/// Used by `explain` to collect directive members without a second resolution pass.
/// Both maps come off the family: `overlaid_builtin_kinds` from
/// [`LockFamily::overlaid_builtin_kinds`] is the built-in/custom split this loop's
/// selection *is*, and `declared_kinds` from [`LockFamily::declared_kinds`] is the whole
/// effective kind set each resolution needs — the merged map carries no such split, so
/// neither stands in for the other.
///
/// # Errors
///
/// As [`kind_units_and_features`].
pub fn builtin_units_and_features_by_kind(
    overlaid_builtin_kinds: &BTreeMap<String, CustomKind>,
    declared_kinds: &BTreeMap<String, CustomKind>,
    disc: &import::Discovery,
    declarations: &drift::Declarations,
    cache: &ManifestCache,
) -> miette::Result<BTreeMap<String, KindUnitsAndFeatures>> {
    let mut by_kind = BTreeMap::new();
    for kind in overlaid_builtin_kinds.values() {
        by_kind.insert(
            kind.name.clone(),
            kind_units_and_features(kind, disc, declarations, cache, declared_kinds)?,
        );
    }
    Ok(by_kind)
}

/// The lock file a `--layer` argument names: the path itself, or the lock inside it when
/// the argument names a directory.
fn layer_lock_path(layer: &Path) -> PathBuf {
    if layer.is_dir() {
        layer.join(crate::LOCK_FILENAME)
    } else {
        layer.to_path_buf()
    }
}

/// The separator between a joined clause's own compiled address and the layer that
/// carried it: `<label>@<layer>`.
///
/// A compiled address is dot-joined ([`contract::clause_label`]), so `@` appears in no
/// label emit can write — which is what makes a joined address unable to collide with a
/// host's, whatever the two locks happen to declare. Every address a join carries wears
/// the qualifier, a guard's body rows as much as the head they hang under
/// ([`qualify_layer_label`]), so the property holds at every depth rather than at the top
/// level alone.
const LAYER_QUALIFIER: char = '@';

/// One requirement row a joined lock declares, with the layer that carried it.
#[derive(Debug, Clone)]
pub struct JoinedRequirement {
    /// The joined lock, as `--layer` spelled it.
    pub layer: String,
    /// The requirement row as the joined lock declares it.
    pub row: drift::RequirementRow,
}

/// One member a joined lock records, with the layer that carried it.
#[derive(Debug, Clone)]
pub struct JoinedMember {
    /// The joined lock, as `--layer` spelled it.
    pub layer: String,
    /// The member's kind and name as the joined lock records them.
    pub row: drift::LockMemberRow,
}

/// One pattern a joined lock declares, with the layer that carried it.
#[derive(Debug, Clone)]
pub struct JoinedPattern {
    /// The joined lock, as `--layer` spelled it.
    pub layer: String,
    /// The pattern row as the joined lock declares it.
    pub row: drift::PatternRow,
}

/// The locks an invocation joined, and the clause, requirement, member and pattern rows
/// they carried.
struct JoinedLayers {
    /// Each joined lock, as the invocation spelled it — the same spelling every clause
    /// below is addressed under, and deduped on the same identity, so a lock named twice
    /// is one layer here too.
    locks: Vec<String>,
    /// Every joined clause row, addressed under the layer that carried it.
    clauses: Vec<drift::ClauseRow>,
    /// Every joined requirement row, marked by the layer that carried it.
    requirements: Vec<JoinedRequirement>,
    /// Every joined member row, marked by the layer that carried it.
    members: Vec<JoinedMember>,
    /// Every joined pattern row, marked by the layer that carried it.
    patterns: Vec<JoinedPattern>,
}

/// The clause, requirement, member and pattern rows of every lock `layers` names, each
/// marked by the layer that carried it, with the locks themselves — the one layer read
/// `check` and `explain` both take.
///
/// A joined clause judges this corpus; a joined requirement only stands beside this
/// corpus's own, never in its roster. The rows that say what this corpus is — its kinds,
/// its members' fills — stay the committed lock's alone, because joining those would let
/// a layer relocate a kind's locus or forge a fill and so *soften* the very gate it
/// claims to tighten.
///
/// # Errors
///
/// A named layer that cannot be read, or whose lock is malformed, is an error, not an
/// empty set: an absent lock the invocation named is a layer that did not gate, and a
/// layer silently gating nothing is the one outcome fail-closed forbids. (The *host*
/// lock's absence is legitimate — an unadopted harness has none — which is why that read
/// tolerates it and this one cannot.)
fn read_layers(layers: &[PathBuf]) -> miette::Result<JoinedLayers> {
    let mut joined = JoinedLayers {
        locks: Vec::new(),
        clauses: Vec::new(),
        requirements: Vec::new(),
        members: Vec::new(),
        patterns: Vec::new(),
    };
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    for layer in layers {
        let path = layer_lock_path(layer);
        let identity = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen.insert(identity) {
            continue;
        }
        let text = crate::bytes::open_to_string(&path).map_err(|source| {
            miette::miette!(
                "failed to read joined layer lock {}: {source}",
                path.display()
            )
        })?;
        let spelling = layer.display().to_string();
        let (declarations, members) = drift::parse_lock(&path, &text)?;
        joined
            .members
            .extend(members.into_iter().map(|row| JoinedMember {
                layer: spelling.clone(),
                row,
            }));
        for row in declarations.clauses {
            joined.clauses.push(qualify_layer_label(row, &spelling));
        }
        joined
            .patterns
            .extend(declarations.patterns.into_iter().map(|row| JoinedPattern {
                layer: spelling.clone(),
                row,
            }));
        joined
            .requirements
            .extend(
                declarations
                    .requirements
                    .into_iter()
                    .map(|row| JoinedRequirement {
                        layer: spelling.clone(),
                        row,
                    }),
            );
        joined.locks.push(spelling);
    }
    Ok(joined)
}

/// One joined clause row and every row under it, re-addressed under the layer that
/// carried it.
///
/// A guard's body rows are ordinary clauses with addresses of their own,
/// stamped under the *host's* address, so leaving them bare would hand a layer's body
/// clause the same address the host's identical one already wears. A body clause may not
/// itself be a `when` ([`contract::Predicate::When`]), so one descent reaches every row a
/// join carries.
///
/// A row carrying no address is left as it is: every emitted row is stamped with one, so
/// a row without one is a lock emit did not write, and the contract lift is the one home
/// that refuses it ([`clause_from_row`]) — re-deciding that here would be a
/// second verdict on the same fact.
fn qualify_layer_label(mut row: drift::ClauseRow, layer: &str) -> drift::ClauseRow {
    qualify_one_label(&mut row, layer);
    for body_row in row.body.iter_mut().flatten() {
        qualify_one_label(body_row, layer);
    }
    row
}

/// Append the layer qualifier to one row's own address, for [`qualify_layer_label`].
fn qualify_one_label(row: &mut drift::ClauseRow, layer: &str) {
    if let Some(label) = row.id.take() {
        row.id = Some(format!("{label}{LAYER_QUALIFIER}{layer}"));
    }
}

/// This machine's [`dial::Dial`], read off the `dial` kind's units the local-locus
/// pre-pass above already resolved.
///
/// The kind is embedded rather than lock-declared — a harness gets its dial from adopting
/// temper at all, never from declaring one — and it is embedded at
/// [`Commitment::Local`](kind::Commitment::Local), which [`overlay_builtin_kind`] never
/// overlays. So the pre-pass always visits it and its entry is always here: the `None`
/// arm is the unreachable degenerate, not a live fail-open. Extracting from those units
/// is what keeps the entries this returns and the document the contract judges from ever
/// being two different reads of one file.
fn read_dial(
    declarations: &drift::Declarations,
    local_units: &BTreeMap<&str, (&CustomKind, Vec<Unit>)>,
) -> dial::Dial {
    let Some((kind, units)) = local_units.get(dial::KIND) else {
        return dial::Dial::default();
    };
    let features: Vec<extract::Features> = units
        .iter()
        .map(|unit| builtin_kind::features(kind, unit, &declarations.nested_members))
        .collect();
    dial::Dial::from_features(&features)
}

/// The run's whole declaration family: the committed lock, every local-locus kind's
/// read-time derived rows ([`KindUnits::layout_rows`]), and the clause rows of the locks
/// `layers` names.
///
/// A local kind is committed but its members' documents are not, so the lock carries no
/// row of theirs. They come off the very read that resolved the members' units — one
/// parse per document, its field half the unit's and its row half these — never a second
/// reading of the same text. Deriving them *here* — once, before any consumer reads — is what lets
/// every consumer below read one family: a clause bound to an embedded kind selects a
/// local host's members exactly as it selects a committed host's, and a local member's
/// fills reach the roster on the same read. A consumer re-deciding which of two sources it
/// reads is the shape this replaces; the derivation runs against the committed family,
/// which is what decides the kinds and loci the members are discovered under.
///
/// A joined lock and this machine's dial are read here for the same reason: one read,
/// before any consumer, so no call site below re-opens a layered input and re-decides
/// what it says — the dial off the very units this derivation resolved
/// ([`read_dial`]), never a second resolution of that kind.
///
/// The judging pass below resolves a local kind once more, and that read is load-bearing
/// rather than a removable third: it ranges over the *assembled* family this pass
/// produces, so its members' `satisfies` and nested rows are facts no unit resolved here
/// could yet carry.
///
/// # Errors
///
/// As [`resolve_kind_units`] and [`read_layers`].
pub fn assemble_lock_family(
    disc: &import::Discovery,
    committed: &drift::Declarations,
    layers: &[PathBuf],
    cache: &ManifestCache,
) -> miette::Result<LockFamily> {
    let mut assembled = committed.clone();
    let mut local_members: BTreeSet<String> = BTreeSet::new();
    let mut local_layout_prose: Vec<drift::LayoutProseRow> = Vec::new();

    let builtin_defs = builtin_kind::definitions();
    let mut overlaid_builtin_kinds = BTreeMap::new();
    for kind in builtin_defs.values() {
        overlaid_builtin_kinds.insert(kind.name.clone(), overlay_builtin_kind(kind, committed)?);
    }

    let all_declared = declared_kinds_with_overlaid(&overlaid_builtin_kinds, committed)?;
    // A built-in cedes its subkinds' loci and every built-in host's unit subtree on both
    // maps, or its own walk would still read their documents.
    for (name, kind) in &mut overlaid_builtin_kinds {
        if let Some(declared) = all_declared.get(name) {
            kind.ceded.clone_from(&declared.ceded);
        }
    }
    // Each local kind's resolved units, retained beside the rows derived from them, so a
    // consumer of this pass's own read needs no second resolution of the same kind over
    // the same discovery: [`read_dial`] is that consumer.
    let mut local_units: BTreeMap<&str, (&CustomKind, Vec<Unit>)> = BTreeMap::new();
    for kind in all_declared.values() {
        if kind.commitment != Some(kind::Commitment::Local) {
            if matches!(kind.content, kind::Content::Layout(_)) {
                replace_committed_layout_entries(
                    &mut assembled,
                    kind,
                    disc,
                    committed,
                    cache,
                    &all_declared,
                )?;
            }
            continue;
        }
        let KindUnits {
            units,
            load_faults: _,
            layout_rows: rows,
            // This pass assembles declaration ROWS; a composed embedded member declares
            // none — its values never reach a lock — and the corpus that judges it
            // is assembled off the same read in [`kind_units_and_features`].
            composed_embedded: _,
        } = resolve_kind_units(kind, disc, committed, cache, &all_declared)?;
        local_members.extend(
            units
                .iter()
                .map(|unit| member_address::address_of(&kind.name, &unit.id)),
        );
        assembled.nested_members.extend(rows.nested);
        assembled.satisfies.extend(rows.satisfies);
        // Beside the family rather than into `assembled`: `layout_prose` is emit-derived
        // output, and `Declarations` is the SDK→engine seam payload, which has never
        // carried it.
        local_layout_prose.extend(rows.prose);
        local_units.insert(kind.name.as_str(), (kind, units));
    }
    let joined = read_layers(layers)?;
    Ok(LockFamily {
        dial: read_dial(committed, &local_units),
        declarations: assembled,
        joined_clauses: joined.clauses,
        joined_requirements: joined.requirements,
        joined_members: joined.members,
        joined_patterns: joined.patterns,
        joined_locks: joined.locks,
        local_members: local_members.into_iter().collect(),
        local_layout_prose,
        overlaid_builtin_kinds,
        declared_kinds: all_declared,
    })
}

/// Replace a committed layout kind's hosts' stored collection entries with the ones their
/// documents declare now. The document is the entry's authored home, so the lock's rows
/// are a snapshot an edit since the last emit has already outrun; every discovered host's
/// stored rows of a collection's kind go, even where its document now lowers none — a
/// row of any other kind the host nests is no entry of its layout and stands. A host the walk no longer
/// finds keeps its rows, for the undeclared/missing findings to judge as before.
///
/// Where the layout declares a `satisfies` field section, the document is its hosts' fill
/// home too, so each discovered host's stored `satisfies` rows are replaced the same way.
/// A lock row carries no record of which source wrote it, so a layout without that
/// section keeps every stored fill — none of them can have come off its document. The
/// lock's prose rows stand.
///
/// # Errors
///
/// As [`resolve_kind_units`].
fn replace_committed_layout_entries(
    assembled: &mut drift::Declarations,
    kind: &CustomKind,
    disc: &import::Discovery,
    committed: &drift::Declarations,
    cache: &ManifestCache,
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> miette::Result<()> {
    let KindUnits {
        units, layout_rows, ..
    } = resolve_kind_units(kind, disc, committed, cache, declared_kinds)?;
    let hosts: BTreeSet<String> = units
        .iter()
        .map(|unit| member_address::address_of(&kind.name, &unit.id))
        .collect();
    let regions: &[crate::layout::LayoutRegion] = match &kind.content {
        kind::Content::Layout(layout) => &layout.regions,
        kind::Content::File | kind::Content::Fields => &[],
    };
    let entry_kinds: BTreeSet<&str> = regions
        .iter()
        .filter_map(|region| match region {
            crate::layout::LayoutRegion::Collection { member_kind, .. } => {
                Some(member_kind.as_str())
            }
            _ => None,
        })
        .collect();
    assembled
        .nested_members
        .retain(|row| !(hosts.contains(&row.host) && entry_kinds.contains(row.kind.as_str())));
    assembled.nested_members.extend(layout_rows.nested);
    let fills_in_document = regions.iter().any(|region| {
        matches!(region, crate::layout::LayoutRegion::Field { slot }
            if slot == kind::SATISFIES_EDGE_FIELD)
    });
    if fills_in_document {
        assembled
            .satisfies
            .retain(|row| !hosts.contains(&row.member));
        assembled.satisfies.extend(layout_rows.satisfies);
    }
    Ok(())
}

/// Assemble the by-kind [`extract::Features`] corpus every set-scope and
/// graph predicate ranges over: every built-in kind's resolved features
/// plus each lock-declared custom kind's features, keyed by kind name. Borrows every
/// slice, so the caller holds the owned feature vecs for the map's lifetime.
pub fn assemble_by_kind<'a>(
    builtin_features: &'a BTreeMap<String, Vec<extract::Features>>,
    custom_kinds: &'a [CustomKindEntry],
    embedded_features: &'a BTreeMap<String, Vec<extract::Features>>,
) -> BTreeMap<&'a str, &'a [extract::Features]> {
    let mut by_kind: BTreeMap<&str, &[extract::Features]> = builtin_features
        .iter()
        .map(|(name, features)| (name.as_str(), features.as_slice()))
        .collect();
    for (kind, features) in custom_kinds {
        by_kind.insert(kind.name.as_str(), features.as_slice());
    }
    for (kind, features) in embedded_features {
        by_kind.insert(kind.as_str(), features.as_slice());
    }
    by_kind
}

/// Determine whether a kind-fact row qualifies to overlay a built-in kind's definition.
///
/// This is the **lock-row** layer's relocation vocabulary, and it decides *structurally*:
/// row and built-in are compared fact by fact, because a row is all this side holds — the
/// authored kind value it compiled from is long gone. The SDK's `facts.relocates` marker
/// (`sdk/src/kind.ts`, `relocate`) answers the *authoring* layer's distinct question,
/// before any row exists: which built-in an in-memory `KindFacts` value was derived from,
/// so two same-named kinds in play read as one sanctioned relocation rather than a name
/// collision. Provenance there, structure here — and the marker deliberately never reaches
/// a row, so nothing on this side reads it.
///
/// Edge fields take no part in the decision: a kind row carries none — an edge is an
/// assembly `edge` row keyed by its `from` kind — so a relocation that adds one diverges
/// on no fact this predicate examines and is admitted like any other
/// (`tests/it/graph.rs`).
fn row_relocates_builtin(
    row: &drift::KindFactRow,
    builtin: &CustomKind,
) -> Result<bool, drift::LockRowError> {
    let declared = CustomKind::from_kind_fact_row(row)?;
    Ok(
        (declared.format.is_none() || declared.format == builtin.format)
            && (declared.unit_shape.is_none() || declared.unit_shape == builtin.unit_shape)
            && (declared.registration.is_empty() || declared.registration == builtin.registration),
    )
}

/// Partition kind-fact rows into custom kinds (not relocating built-ins) and
/// collision kinds (relocating built-ins but mismatched).
pub fn partition_kind_rows<'a>(
    declarations: &'a drift::Declarations,
    builtin_defs: &BTreeMap<String, CustomKind>,
) -> Result<(Vec<&'a drift::KindFactRow>, Vec<&'a drift::KindFactRow>), drift::LockRowError> {
    let mut custom = Vec::new();
    let mut collisions = Vec::new();
    for row in &declarations.kinds {
        match builtin_defs.get(&row.name) {
            None => custom.push(row),
            Some(builtin) if !row_relocates_builtin(row, builtin)? => collisions.push(row),
            Some(_) => {}
        }
    }
    Ok((custom, collisions))
}

/// The committed lock's declaration rows as every verb reads them: another engine's
/// built-in-named rows that would split as a collision retired, with their names.
///
/// # Errors
///
/// Returns a [`drift::LockRowError`] when a present declaration row is malformed.
pub fn committed_declarations_from_doc(
    doc: &toml_edit::DocumentMut,
) -> Result<(drift::Declarations, Vec<String>), drift::LockRowError> {
    let mut declarations = drift::declarations_from_doc(doc)?;
    let stale = retire_stale_builtin_rows(
        &mut declarations,
        drift::engine_from_doc(doc).as_deref(),
        &builtin_kind::definitions(),
    )?;
    Ok((declarations, stale))
}

/// Read a workspace's committed declaration rows with another engine's stale built-in
/// rows retired — [`committed_declarations_from_doc`] behind the counted lock read.
///
/// # Errors
///
/// Returns an error if the lock cannot be read or parsed, or a present row is malformed.
pub fn read_committed_declarations(workspace_dir: &Path) -> miette::Result<drift::Declarations> {
    let doc = drift::read_lock_document(workspace_dir)?;
    Ok(committed_declarations_from_doc(&doc)?.0)
}

/// Retire the built-in facts another engine snapshotted into built-in-named kind rows, so
/// the run reads the embedded built-in in their place, and return the rows' names.
///
/// `lock_engine` is the committed lock's stamp. Under another engine's stamp a
/// built-in-named row that would split as a collision ([`partition_kind_rows`]) is that
/// engine's snapshot of a built-in fact this engine has since moved, never an author's
/// redeclaration: its format, unit shape, registration, guidance and cite — facts a
/// relocation never respells — are replaced by the embedded row's before any overlay or partition reads it, so the row reads
/// as the embedded built-in and an authored relocation (locus, exclusions) still rides
/// it until the re-emit. Under a stamp this engine reads as its own
/// ([`crate::engine_agrees`]), or an unknown one, nothing is
/// retired and the collision stands.
///
/// # Errors
///
/// Returns a [`drift::LockRowError`] when a built-in-named row's labels fall outside
/// their closed vocabulary.
fn retire_stale_builtin_rows(
    declarations: &mut drift::Declarations,
    lock_engine: Option<&str>,
    builtin_defs: &BTreeMap<String, CustomKind>,
) -> Result<Vec<String>, drift::LockRowError> {
    if lock_engine.is_none_or(crate::engine_agrees) {
        return Ok(Vec::new());
    }
    let (_, collisions) = partition_kind_rows(declarations, builtin_defs)?;
    let stale: BTreeSet<String> = collisions.iter().map(|row| row.name.clone()).collect();
    let embedded = &crate::builtin_lock::declarations().kinds;
    for row in &mut declarations.kinds {
        if !stale.contains(&row.name) {
            continue;
        }
        // A cleared fact falls back to the embedded row's, never to none: a reader that
        // takes the row's guidance whole would otherwise narrate the built-in stripped.
        let builtin = embedded.iter().find(|builtin| builtin.name == row.name);
        row.format = builtin.and_then(|builtin| builtin.format.clone());
        row.unit_shape = builtin.and_then(|builtin| builtin.unit_shape.clone());
        row.registration = builtin
            .map(|builtin| builtin.registration.clone())
            .unwrap_or_default();
        row.guidance = builtin.and_then(|builtin| builtin.guidance.clone());
        row.cite = builtin.and_then(|builtin| builtin.cite.clone());
        row.field_guidance = builtin
            .map(|builtin| builtin.field_guidance.clone())
            .unwrap_or_default();
    }
    Ok(stale.into_iter().collect())
}

/// The embedded-kind corpus: every kind declared at the embedded locus keyed to its
/// members' [`Features`](extract::Features), so [`assemble_by_kind`] can fold it into the
/// one `by_kind` map every graph predicate ranges over. An embedded kind is named where a
/// host declares it — a `templates` column entry, or a layout member collection's
/// `member_kind` — and this admission/discovery seam, never a kind-fact row, is how its
/// members enter the corpus: an embedded kind may carry a locus-optional row of its own
/// (its declared `guidance`/`cite`), but that row is silent on membership. Its members are the run's assembled `nested_member` rows of that kind
/// — a committed host's off the lock, a local host's derived at [`assemble_lock_family`],
/// so a clause over it selects a local host's members and a committed host's alike — each
/// lifted to a member whose id is the row's own `<host-address>/<kind>/<key>` address and
/// whose fields are its leaves, so an edge resolves against it by identity
/// ([`embedded_member_features`]). A declared kind
/// with no rows keys to an empty slice — modeled, so an edge targeting it is admissible
/// and a dangling entry is a route finding, not an admissibility one; a kind no host
/// declares is absent, so an edge targeting it stays an admissibility finding. Depth is
/// one layer: a `nested_member` row's own sibling collections are the leaf grain the read
/// family addresses, not a second embedded kind's member set.
///
/// The declarations are one of the corpus's **two** contributors; the other is
/// [`embedded_features_by_kind_with_composed`]. This arity is the lock-only read — every
/// caller with no manifest corpus in hand.
#[must_use]
pub fn embedded_features_by_kind(
    declarations: &drift::Declarations,
) -> BTreeMap<String, Vec<extract::Features>> {
    embedded_features_by_kind_with_composed(declarations, &[])
}

/// [`embedded_features_by_kind`] over **both** contributors: the lock's `nested_member`
/// rows, then the `composed` members a host's own read produced
/// ([`ComposedEmbeddedMember`]) — a hook matcher group's handlers, whose values reach no
/// lock row to be lifted from.
///
/// A composed member's fields are carried **as read**, raw JSON, never through
/// [`embedded_member_features`]: that lifter stringifies a row's leaves because a leaf IS
/// authored prose, while a handler's `timeout` is a number, its `args` an array and its
/// `headers` an object — types a clause over them would lose to a `String`. It carries no
/// rendered span and no edge placements for the reason a layout host's members carry
/// none: nothing rendered it, so there is no projection to measure or to indict.
#[must_use]
pub fn embedded_features_by_kind_with_composed(
    declarations: &drift::Declarations,
    composed: &[ComposedEmbeddedMember],
) -> BTreeMap<String, Vec<extract::Features>> {
    let mut by_kind: BTreeMap<String, Vec<extract::Features>> =
        crate::admissibility::declared_embedded_kinds(declarations)
            .into_iter()
            .map(|kind| (kind, Vec::new()))
            .collect();
    // Each declared embedded kind's members are its `nested_member` rows. A row whose
    // kind no host declares is an orphan rejected at admissibility
    // ([`nested_member_admissibility`]), so this `get_mut` backstops that already-loud
    // unreachable state rather than swallowing a live one.
    // A malformed edge fact is `edges_from_declarations`' own load error, raised before
    // any check runs, so this read never raises the identical fault a second time.
    let edge_fields = drift::edge_fields_by_kind(&declarations.assembly).unwrap_or_default();
    let no_edges = BTreeSet::new();
    for row in &declarations.nested_members {
        if let Some(features) = by_kind.get_mut(&row.kind) {
            features.push(embedded_member_features(
                row,
                edge_fields.get(&row.kind).unwrap_or(&no_edges),
            ));
        }
    }
    // A composed member's kind is its host kind's `templates` entry, which is what
    // `declared_embedded_kinds` reads off a kind-fact row — but a built-in host's templates
    // reach no such row, so `entry` rather than `get_mut`: the kind is modeled by the host
    // that named it, whether or not the lock spells the host out.
    for member in composed {
        let mut features = composed_embedded_features(member);
        fold_runs(&mut features.fields, &member.address, &declarations.runs);
        by_kind
            .entry(member.kind.clone())
            .or_default()
            .push(features);
    }
    by_kind
}

/// Fold the lock's [`RunsRow`](drift::RunsRow)s naming `address` onto its fields under
/// [`drift::RUNS_FIELD`] — the runner→tool edge the projection cannot carry (a settings
/// handler entry has no key for it), surfaced where the runner kind's `edge` fact reads it
/// so the edge resolves, dangles and counts on the one reference graph. One tool is a
/// scalar, several a list, in row order; a runner no row names is left untouched.
fn fold_runs(
    fields: &mut BTreeMap<String, serde_json::Value>,
    address: &str,
    runs: &[drift::RunsRow],
) {
    let tools: Vec<serde_json::Value> = runs
        .iter()
        .filter(|row| row.member == address)
        .map(|row| serde_json::Value::String(row.tool.clone()))
        .collect();
    let value = match <[serde_json::Value; 1]>::try_from(tools) {
        Ok([only]) => only,
        Err(tools) if tools.is_empty() => return,
        Err(tools) => serde_json::Value::Array(tools),
    };
    fields.insert(drift::RUNS_FIELD.to_string(), value);
}

/// Lift one [`ComposedEmbeddedMember`] into the [`extract::Features`] a clause and an edge
/// range over: its address is its identity and its raw fields are its fields. Every
/// document-derived feature is empty — an embedded member has no document of its own — and
/// so is every projection-derived one, which is what keeps an `extent` clause over it
/// undecidable rather than reading a zero as a pass.
fn composed_embedded_features(member: &ComposedEmbeddedMember) -> extract::Features {
    extract::Features {
        id: member.address.clone(),
        fields: member.fields.clone(),
        body_lines: 0,
        rendered_lines: None,
        rendered_chars: None,
        headings: Vec::new(),
        sections: Vec::new(),
        source_dir: None,
        directives: Vec::new(),
        fenced_blocks: Vec::new(),
        nested_members: Vec::new(),
        satisfies: Vec::new(),
        edge_placements: None,
    }
}

/// Lift one [`NestedMemberRow`](drift::NestedMemberRow) into the
/// [`Features`](extract::Features) an edge resolves against: the row's key is the member
/// id an edge matches by identity, and its leaves surface as string fields so a clause
/// (or a deeper edge) can range over them exactly as a file member's frontmatter. The
/// body-derived features are empty — an embedded member has no document of its own; it is
/// read off its host's declared surface.
///
/// `edge_fields` is what the member's kind declares ([`drift::edge_fields_by_kind`]); pairing the
/// ones this row actually fills with its own `placed_edges` is what makes a
/// `format-places-edges` clause decidable without the engine ever seeing the format that
/// rendered the value. An unfilled field is no edge, so it is no obligation: ranging over
/// the kind's whole declared set would read an absent edge as one the format dropped.
///
/// The fields are the author's leaves and **nothing else**. The row's `host` is not among
/// them: every clause reads this map as the member's typed fields, so a key no author
/// wrote is one a `closed-keys` clause bound to the kind indicts its author for. The host
/// rides the member's **identity** instead ([`member_address::nested_address`]), where an
/// address's host segment belongs and where graph resolution already reads it.
fn embedded_member_features(
    row: &drift::NestedMemberRow,
    edge_fields: &BTreeSet<String>,
) -> extract::Features {
    let fields: BTreeMap<String, serde_json::Value> = row
        .leaves
        .iter()
        .map(|(name, leaf)| (name.clone(), leaf.to_json()))
        .collect();
    extract::Features {
        // The member's identity is its address, and a nested member's address carries its
        // host ([`member_address::nested_address`]): two hosts may each key a member
        // `common`, and the host segment is the whole of what tells them apart.
        id: member_address::nested_address(&row.host, &row.kind, &row.key),
        fields,
        body_lines: 0,
        // The rendered span `emit` captured off the value's own projection, lifted from
        // the row so an `extent` clause bound to the embedded kind budgets real data. A
        // `None` span is a value no format rendered (a layout host read off source): it has
        // no projection to measure, so its `extent` stays undecidable rather than reading a
        // zero as a pass.
        rendered_lines: row.rendered_lines,
        rendered_chars: row.rendered_chars,
        headings: Vec::new(),
        sections: Vec::new(),
        source_dir: None,
        directives: Vec::new(),
        fenced_blocks: Vec::new(),
        nested_members: Vec::new(),
        satisfies: Vec::new(),
        // `None` ⇒ no format rendered the value (a layout host's document is source, not
        // projection), which is not a format to indict. `Some` over an empty map ⇒ a
        // format ran and the value carries no edge to place. The engine cannot tell the
        // two apart once they collapse into one empty map, so they are kept apart here.
        edge_placements: row.placed_edges.as_ref().map(|placed| {
            edge_fields
                .iter()
                .filter(|field| row.leaves.get(*field).is_some_and(|leaf| !leaf.is_empty()))
                .map(|field| (field.clone(), placed.contains(field)))
                .collect()
        }),
    }
}

/// Construct directive members from pre-computed resolved units and features, avoiding
/// a second `resolve_kind_units` pass. Called by [`gate`](crate::gate::gate) and [`explain`](crate::read::explain) to avoid
/// re-reading every member off disk after the units and features have already been
/// resolved for validation.
///
/// Occurrences come off each unit's **body**, not out of `Features::directives`: that
/// feature is yielded only where the kind composes the directive primitive, while a file
/// an import reaches carries the directives its format executes whatever kind governs
/// it — so a rule a `CLAUDE.md` imports must arrive with its own `@import` occurrences in
/// hand. Whether a member's kind *declares* the primitive is the separate fact
/// [`graph::classify_directives`] seeds its traversal at, read off `builtin_defs` here. A
/// body-less kind (`Content::Fields`) extracts nothing.
pub fn directive_members_from_resolved(
    builtin_defs: &BTreeMap<String, CustomKind>,
    builtin_units_and_features: &BTreeMap<String, KindUnitsAndFeatures>,
    custom_units_and_features: &[(CustomKind, KindUnitsAndFeatures)],
) -> Vec<graph::DirectiveMember> {
    // Every syntax some kind here declares — the grammars a *seed* executes, and so the
    // grammars a body a seed's import reaches is read under. Derived rather than fixed at
    // `at-import`, so a reached body is read by the seed set's own grammar and nothing
    // wider; a corpus declaring no directive kind yields an empty set, matching the empty
    // traversal it would seed.
    let seed_syntaxes: BTreeSet<kind::DirectiveSyntax> = builtin_defs
        .values()
        .chain(custom_units_and_features.iter().map(|(kind, _)| kind))
        .filter_map(|kind| kind.extraction.directive_syntax())
        .collect();

    // A built-in's declared syntax is keyed by name off `builtin_defs` where a custom
    // kind carries its own; past that lookup the two sources are one shape, so they
    // build the member through one literal.
    let builtin_sources = builtin_units_and_features.iter().map(|(kind_name, uaf)| {
        let declared = builtin_defs
            .get(kind_name)
            .and_then(|def| def.extraction.directive_syntax());
        (kind_name, declared, uaf)
    });
    let custom_sources = custom_units_and_features.iter().map(|(custom_kind, uaf)| {
        (
            &custom_kind.name,
            custom_kind.extraction.directive_syntax(),
            uaf,
        )
    });

    let seed_syntaxes = &seed_syntaxes;
    builtin_sources
        .chain(custom_sources)
        .flat_map(|(kind_name, declared, uaf)| {
            uaf.units
                .iter()
                .zip(&uaf.features)
                .map(move |(unit, features)| graph::DirectiveMember {
                    kind: kind_name.clone(),
                    id: features.id.clone(),
                    source_path: unit.source_path.clone(),
                    declares_directives: declared.is_some(),
                    directives: body_occurrences(&unit.body, declared, seed_syntaxes),
                })
        })
        .collect()
}

/// One member's directive occurrences: under the kind's own `declared` syntax where it
/// declares one, else under every syntax a seed could execute into it.
fn body_occurrences(
    body: &str,
    declared: Option<kind::DirectiveSyntax>,
    seed_syntaxes: &BTreeSet<kind::DirectiveSyntax>,
) -> Vec<String> {
    match declared {
        Some(syntax) => syntax.occurrences(body),
        None => seed_syntaxes
            .iter()
            .flat_map(|syntax| syntax.occurrences(body))
            .collect(),
    }
}

/// Every file on disk under `root` that one of `globs` could match, as a raw
/// [`Vec<String>`] of paths, hoisted to at most one walk per run
/// ([`repo_file_set_count`] pins it). `graph::reachable`'s `paths-match` channel is the
/// set's one consumer, so the gate takes the walk only where a root `reachable` clause
/// binds — a cited `@import`'s backing resolves per target through [`backed_on_disk`]
/// instead. Entries are spelled relative to `root`, the domain a `paths` glob is
/// authored in, so the set is the same whatever spelling the harness root arrived in
/// (`.`, `m`, or an absolute path).
///
/// The walk is raw disk — no ignore rules — but descends only each glob's literal
/// directory prefix (`glob_literal_dir`): a file outside every prefix can match no
/// glob, so the set agrees with a whole-tree walk on every glob it was handed. A glob
/// with no literal prefix (`**/*.md`, `*.md`) walks from `root`.
pub fn repo_file_set(root: &Path, globs: &[String]) -> Vec<String> {
    REPO_FILE_SET_COUNT.with(|c| c.set(c.get() + 1));
    let mut prefixes: Vec<PathBuf> = globs.iter().map(|glob| glob_literal_dir(glob)).collect();
    prefixes.sort();
    prefixes.dedup();
    // A prefix under another one is already walked; sorted order puts the ancestor first.
    let mut walked: Vec<PathBuf> = Vec::new();
    for prefix in prefixes {
        if !walked.iter().any(|ancestor| prefix.starts_with(ancestor)) {
            walked.push(prefix);
        }
    }
    let mut files = Vec::new();
    for prefix in walked {
        // `walkdir` always follows its start path, while a whole-tree walk with links
        // unfollowed never enters a symlinked directory: every prefix segment must be a
        // real directory, or nothing under it is in the set.
        let mut start = root.to_path_buf();
        let mut real_dir = true;
        for segment in prefix.components() {
            start.push(segment);
            if !fs::symlink_metadata(&start).is_ok_and(|meta| meta.file_type().is_dir()) {
                real_dir = false;
                break;
            }
        }
        if !real_dir {
            continue;
        }
        for entry in walkdir::WalkDir::new(&start)
            .min_depth(1)
            .sort_by_file_name()
        {
            REPO_FILE_SET_ENTRIES.with(|c| c.set(c.get() + 1));
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_file() {
                continue;
            }
            // Every entry the walk yields is `root` joined with its descent.
            if let Ok(relative) = entry.path().strip_prefix(root) {
                let normalized = crate::path::normalize_path(relative);
                files.push(crate::path::to_canonical_spelling(&normalized));
            }
        }
    }
    files
}

/// The literal directory a `/`-separated glob is anchored under: its leading segments up
/// to the first carrying glob syntax, never the final (file-name) segment. Empty, `.` and
/// `..` segments end the prefix too — a root-relative entry spells none of them, so
/// stopping early only widens the walk, never narrows what the glob can match.
fn glob_literal_dir(glob: &str) -> PathBuf {
    let segments: Vec<&str> = glob.split('/').collect();
    let directories = &segments[..segments.len().saturating_sub(1)];
    directories
        .iter()
        .take_while(|segment| {
            !segment.is_empty()
                && **segment != "."
                && **segment != ".."
                && !segment.contains(['*', '?', '[', ']', '{', '}', '\\'])
        })
        .collect()
}

/// The **disk** [`graph::BackingResolver`]: is one cited `@import` target backed by a
/// repository file under `root`? The per-target flavor of [`repo_file_set`] — the same
/// predicate, resolved by stat where the set materializes the whole tree, so a corpus
/// whose only consumer is the backing check pays for its own imports rather than for
/// the consumer's checkout.
///
/// The agreement is pinned, not narrated: this module's
/// `backed_on_disk_agrees_with_the_walk_over_every_shape_the_fold_decides` drives the
/// real walk's output through this resolver. What stays below is the *mechanism* —
/// `walkdir` with `follow_links` off, collecting `file_type().is_file()` entries under
/// `root`, decides three cases, and each is reproduced here by a different move:
///
/// - a **directory** target is unbacked: the walk collects files only;
/// - a **symlink** target is unbacked: with links unfollowed the walk sees a symlink's
///   own file type, never the file behind it — so every path segment is stat'd with
///   [`fs::symlink_metadata`] (lstat), and a symlink anywhere from `root` down stops the
///   descent exactly as the walk's does;
/// - a target resolving **outside** `root` is unbacked: the walk starts at `root`, so a
///   target that is not under it is not in the set, whatever stands at that path.
pub fn backed_on_disk(root: &Path) -> impl Fn(&Path) -> bool + use<> {
    let root = crate::path::normalize_path(root);
    move |target| {
        let target = crate::path::normalize_path(target);
        // Same path domain, or the descent below would read `root`'s spelling onto a
        // target of the other kind (a relative root strips to nothing, which every
        // absolute target would otherwise appear to sit under).
        if target.is_absolute() != root.is_absolute() {
            return false;
        }
        let Ok(rest) = target.strip_prefix(&root) else {
            return false;
        };
        let mut descended = root.clone();
        let mut segments = rest.components().peekable();
        // `root` itself is the walk's `min_depth(1)` exclusion — a directory either way.
        if segments.peek().is_none() {
            return false;
        }
        while let Some(segment) = segments.next() {
            // A `..` the normalization had nothing to pop climbs above `root`; anything
            // else non-`Normal` is a second path prefix. Neither is under the walk.
            let std::path::Component::Normal(name) = segment else {
                return false;
            };
            descended.push(name);
            let Ok(file_type) = fs::symlink_metadata(&descended).map(|meta| meta.file_type())
            else {
                return false;
            };
            let descends = if segments.peek().is_none() {
                file_type.is_file()
            } else {
                file_type.is_dir()
            };
            if !descends {
                return false;
            }
        }
        true
    }
}

/// Build a shared manifest cache for a single gate/explain invocation, grouping manifest
/// kinds by their manifest file path and reading each file once with all governing kinds'
/// addresses. This hoisting ensures manifest files are read exactly once per run, never
/// once per governing kind.
///
/// `declared_kinds` is the run's hoisted effective kind set
/// ([`LockFamily::declared_kinds`]): which kinds govern a manifest is a whole-lock fact,
/// so this pass selects over the one derivation rather than running its own.
pub fn build_manifest_cache(
    disc: &import::Discovery,
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> miette::Result<ManifestCache> {
    let mut cache: ManifestCache = BTreeMap::new();

    // Group manifest kinds by their manifest file path.
    let mut by_manifest: BTreeMap<PathBuf, Vec<&CollectionAddress>> = BTreeMap::new();
    for kind in declared_kinds.values() {
        if let Some(address) = &kind.collection_address
            && let Some(governs) = &kind.governs
        {
            // Discover the actual files this kind governs.
            let files =
                import::discover_kind_files(disc, kind, governs, import::LocalOverride::Honored);
            for file in files {
                by_manifest.entry(file).or_default().push(address);
            }
        }
    }

    // Read each manifest file once with all addresses for that file.
    for (file, addresses) in by_manifest {
        let raw = disc
            .bytes()
            .read_utf8(&file)
            .map_err(json_manifest::JsonManifestError::from)?;
        let manifest = json_manifest::Manifest::parse(&file, &raw, &addresses)?;
        cache.insert(file, (manifest, BTreeMap::new()));
    }

    Ok(cache)
}

/// A built-in `kind`'s effective [`Contract`]: its lock-declared clause rows are its
/// whole contract when the lock declares one for the kind, lifted through the same
/// reject-loud path a custom kind's rows take ([`default_contract_from_rows`]); where the
/// lock declares none the kind falls back to the embedded default (from
/// [`crate::builtin::contract`]).
/// Rows-or-default — never a severity-flip layer over the embedded default: a spread's
/// appended clause gates, an array-surgery removal holds, and an out-of-vocabulary row
/// rejects loud rather than sitting inert.
///
/// Declaredness is [`contract_declared`]'s call, not a row count's: `expect(kind, [])` is
/// a declared contract with no clauses, and no row can carry that.
///
/// # Errors
///
/// Propagates the [`ClauseRowError`] the row lift raises for a row the closed
/// vocabulary cannot admit, or the missing-embedded-contract error if a kind the lock
/// declares nothing for ships none.
pub fn builtin_contract(
    clauses: &[ClauseRow],
    kinds: &[KindFactRow],
    assembly: &[AssemblyFactRow],
    kind: &str,
) -> miette::Result<Contract> {
    if contract_declared(assembly, clauses, Some(kind)) {
        Ok(default_contract_from_rows(clauses, kinds, kind)?)
    } else {
        let mut contract = crate::builtin::contract(kind).ok_or_else(|| {
            miette::miette!("built-in kind `{kind}` ships no embedded default contract")
        })?;
        // Set guidance from the kind's row if present
        if let Some(kind_row) = kinds.iter().find(|row| row.name == kind) {
            contract.guidance = kind_row.guidance.clone();
        }
        Ok(contract)
    }
}

/// A kind's own active contract — lock clauses, else the embedded default for a
/// built-in, else the bare default for a declared custom kind — the one split `schema`,
/// `check` and its embedded dispatcher share, so no verb disagrees about a kind's contract.
/// A subkind's inherited clauses are not part of it: [`inherited_clauses`] carries those.
///
/// # Errors
///
/// Propagates the clause-lift errors contract resolution raises.
pub fn kind_contract(
    declarations: &drift::Declarations,
    builtin_defs: &BTreeMap<String, CustomKind>,
    name: &str,
) -> miette::Result<Contract> {
    if builtin_defs.contains_key(name) {
        builtin_contract(
            &declarations.clauses,
            &declarations.kinds,
            &declarations.assembly,
            name,
        )
    } else {
        Ok(default_contract_from_rows(
            &declarations.clauses,
            &declarations.kinds,
            name,
        )?)
    }
}

/// The clauses a subkind's contract inherits: every ancestor's own contract — joined
/// clauses included — outermost base first, so a member of `kind` is held to its bases'
/// clauses beside its own. Empty for a kind naming no base.
///
/// # Errors
///
/// Propagates the clause-lift errors contract resolution raises.
pub fn inherited_clauses(
    declarations: &drift::Declarations,
    joined: &[ClauseRow],
    kinds: &BTreeMap<String, CustomKind>,
    builtin_defs: &BTreeMap<String, CustomKind>,
    kind: &str,
) -> miette::Result<Vec<contract::Clause>> {
    let mut ancestors = Vec::new();
    let mut at = kinds.get(kind).and_then(|kind| kind.base.as_deref());
    // The load refuses a cycling base chain, so the bound only fences a map built elsewhere.
    while let Some(base) = at.filter(|_| ancestors.len() < kinds.len()) {
        ancestors.push(base);
        at = kinds.get(base).and_then(|kind| kind.base.as_deref());
    }
    let mut clauses = Vec::new();
    for base in ancestors.into_iter().rev() {
        let own = with_joined_clauses(
            kind_contract(declarations, builtin_defs, base)?,
            joined,
            base,
        )?;
        clauses.extend(own.clauses);
    }
    Ok(clauses)
}

/// A kind's whole contract as `check` judges its members — its bases' inherited clauses,
/// outermost first, then its own — for a reader (`schema`, `explain`) that narrates one
/// contract per kind rather than dispatching the two halves apart. Joins no layer.
///
/// # Errors
///
/// Propagates the clause-lift errors contract resolution raises.
pub fn kind_contract_with_bases(
    declarations: &drift::Declarations,
    kinds: &BTreeMap<String, CustomKind>,
    builtin_defs: &BTreeMap<String, CustomKind>,
    name: &str,
) -> miette::Result<Contract> {
    let own = kind_contract(declarations, builtin_defs, name)?;
    let mut clauses = inherited_clauses(declarations, &[], kinds, builtin_defs, name)?;
    clauses.extend(own.clauses);
    Ok(Contract { clauses, ..own })
}

/// The clauses temper ships over `kind`: the embedded default contract of the kind and of
/// every base it inherits from, the chain walked over `kinds`. Top-level clauses only; a
/// `when` clause carries its body.
#[must_use]
pub fn shipped_clauses(kind: &str, kinds: &[KindFactRow]) -> Vec<contract::Clause> {
    let mut shipped = Vec::new();
    let mut at = Some(kind);
    // A base chain cycles only in a malformed lock; the bound fences it.
    for _ in 0..=kinds.len() {
        let Some(name) = at else { break };
        if let Some(contract) = crate::builtin::contract(name) {
            shipped.extend(contract.clauses);
        }
        at = kinds
            .iter()
            .find(|row| row.name == name)
            .and_then(|row| row.base.as_deref());
    }
    shipped
}

/// Whether two clauses are the same clause as a contract judges it: one address, one
/// severity, one predicate. Guidance and source are commentary and never part of it.
#[must_use]
pub fn same_clause(a: &contract::Clause, b: &contract::Clause) -> bool {
    a.label == b.label && a.severity == b.severity && a.predicate == b.predicate
}

/// Every clause in `clauses` and, beneath each `when`, every clause of its body.
pub fn with_when_bodies(clauses: &[contract::Clause]) -> impl Iterator<Item = &contract::Clause> {
    clauses.iter().flat_map(|clause| {
        let body: &[contract::Clause] =
            if let contract::Predicate::When { body, .. } = &clause.predicate {
                body
            } else {
                &[]
            };
        std::iter::once(clause).chain(body)
    })
}

/// The shipped clauses a declared contract leaves out: each of `shipped` whose id no
/// clause in force (a `when` body's included) carries. A shipped clause restated at its
/// id under another severity or other parameters is tuned, not left out — the diff shows
/// a tuning. Empty for an owner on the shipped default.
#[must_use]
pub fn left_out_shipped_clauses<'a>(
    shipped: &'a [contract::Clause],
    in_force: &[contract::Clause],
) -> Vec<&'a contract::Clause> {
    shipped
        .iter()
        .filter(|clause| !with_when_bodies(in_force).any(|kept| kept.label == clause.label))
        .collect()
}

/// The address of every shipped clause a declared contract leaves out, owner by owner:
/// the root's first, then each kind's in `kinds` order. Only an owner whose contract the
/// lock declares ([`contract_declared`]) is read — an undeclared one runs the shipped
/// contract whole — and each owner is diffed against its own shipped contract, so a
/// base kind's drop is named once, under the base.
///
/// # Errors
///
/// Propagates the clause-lift errors contract resolution raises.
pub fn declared_left_out_clauses<'a>(
    declarations: &drift::Declarations,
    builtin_defs: &BTreeMap<String, CustomKind>,
    kinds: impl IntoIterator<Item = &'a str>,
) -> miette::Result<Vec<String>> {
    let declared = |owner: Option<&str>| {
        contract_declared(&declarations.assembly, &declarations.clauses, owner)
    };
    let mut addresses = Vec::new();
    let mut name = |shipped: &[contract::Clause], in_force: &[contract::Clause]| {
        addresses.extend(
            left_out_shipped_clauses(shipped, in_force)
                .into_iter()
                .map(|clause| clause.label.clone()),
        );
    };
    if declared(None) {
        name(
            &crate::builtin::root_contract().clauses,
            &root_contract_from_rows(&declarations.clauses)?.clauses,
        );
    }
    for kind in kinds {
        let Some(shipped) = crate::builtin::contract(kind).filter(|_| declared(Some(kind))) else {
            continue;
        };
        name(
            &shipped.clauses,
            &kind_contract(declarations, builtin_defs, kind)?.clauses,
        );
    }
    Ok(addresses)
}

/// Whether `kind` is `base` or one of its subkinds, at any depth — the test a by-kind
/// selection of `base` binds a member by.
#[must_use]
pub fn is_kind_or_subkind(kinds: &BTreeMap<String, CustomKind>, kind: &str, base: &str) -> bool {
    let mut at = Some(kind);
    for _ in 0..=kinds.len() {
        match at {
            Some(name) if name == base => return true,
            Some(name) => at = kinds.get(name).and_then(|kind| kind.base.as_deref()),
            None => return false,
        }
    }
    false
}

/// The root's enforcement mode `declarations` declare, for a caller that has already read
/// them — a harness needing the mode to decide whether a dialed softening binds and must
/// never reach a second verdict on the posture from a second read.
///
/// # Errors
///
/// Returns a [`drift::LockRowError::Vocabulary`] when a `mode` fact carries an
/// unrecognized value outside the closed `{note, warn, block}` vocabulary.
pub fn mode_from_declarations(
    declarations: &drift::Declarations,
) -> miette::Result<EnforcementMode> {
    Ok(modes_from_declarations(declarations)?.root())
}

/// Every enforcement mode the root, a kind or a member declares — the guard resolves the
/// most specific one binding a finding: the member's own, else its kind's, else the
/// root's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnforcementModes {
    root: EnforcementMode,
    kinds: BTreeMap<String, EnforcementMode>,
    members: BTreeMap<String, EnforcementMode>,
}

impl EnforcementModes {
    /// One mode at every grain, no kind or member overriding it.
    #[must_use]
    pub fn uniform(mode: EnforcementMode) -> Self {
        Self {
            root: mode,
            ..Self::default()
        }
    }

    /// The root member's own mode — the harness-wide posture.
    #[must_use]
    pub fn root(&self) -> EnforcementMode {
        self.root
    }

    /// The mode binding a member of `kind` with no override of its own.
    #[must_use]
    pub fn for_kind(&self, kind: &str) -> EnforcementMode {
        self.kinds.get(kind).copied().unwrap_or(self.root)
    }

    /// The mode binding the member at `address` — its own, else its kind's, else the root's.
    #[must_use]
    pub fn for_member(&self, address: &str) -> EnforcementMode {
        if let Some(mode) = self.members.get(address) {
            return *mode;
        }
        let kind = crate::member_address::parse_nested_address(address)
            .map(|nested| nested.kind)
            .or_else(|| crate::member_address::parse_host_address(address).map(|(kind, _)| kind));
        kind.map_or(self.root, |kind| self.for_kind(kind))
    }
}

/// The enforcement modes `declarations` declare at every grain ([`EnforcementModes`]); a
/// grain declaring none inherits the next coarser one, and the root defaults to
/// [`EnforcementMode::Warn`].
///
/// # Errors
///
/// Returns a [`drift::LockRowError::Vocabulary`] when a `mode` fact carries an
/// unrecognized value outside the closed `{note, warn, block}` vocabulary.
pub fn modes_from_declarations(
    declarations: &drift::Declarations,
) -> miette::Result<EnforcementModes> {
    let mut modes = EnforcementModes::default();
    for row in declarations
        .assembly
        .iter()
        .filter(|row| row.fact == "mode")
    {
        let Some(value) = row.value.as_deref() else {
            continue;
        };
        let mode = match value {
            "note" => EnforcementMode::Note,
            "warn" => EnforcementMode::Warn,
            "block" => EnforcementMode::Block,
            other => {
                return Err(drift::LockRowError::Vocabulary {
                    family: "assembly".to_string(),
                    column: "mode".to_string(),
                    value: other.to_string(),
                }
                .into());
            }
        };
        match (&row.member, &row.from) {
            (Some(member), _) => {
                modes.members.insert(member.clone(), mode);
            }
            (None, Some(kind)) => {
                modes.kinds.insert(kind.clone(), mode);
            }
            (None, None) => modes.root = mode,
        }
    }
    Ok(modes)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::contract::{Clause, Predicate, Severity};
    use crate::test_support;
    use std::collections::BTreeMap;

    #[test]
    fn a_root_hosted_member_without_its_own_mode_reads_its_kinds() {
        let modes = EnforcementModes {
            root: EnforcementMode::Warn,
            kinds: BTreeMap::from([("tool".to_string(), EnforcementMode::Block)]),
            members: BTreeMap::new(),
        };
        assert_eq!(modes.for_member("root/tool/tsc"), EnforcementMode::Block);
        assert_eq!(modes.for_member("root"), EnforcementMode::Warn);
    }

    #[test]
    fn a_subkind_keeps_its_bases_facts_and_its_base_cedes_its_locus() {
        let declarations = drift::Declarations {
            kinds: vec![drift::KindFactRow {
                base: Some("rule".to_string()),
                locus_root: Some(".claude/rules/decisions".to_string()),
                locus_glob: vec!["*.md".to_string()],
                ..test_support::kind_fact_row("decision")
            }],
            ..drift::Declarations::default()
        };
        let overlaid: BTreeMap<String, CustomKind> = builtin_kind::definitions()
            .into_values()
            .map(|kind| (kind.name.clone(), kind))
            .collect();
        let kinds = declared_kinds_with_overlaid(&overlaid, &declarations).unwrap();
        let (decision, rule) = (&kinds["decision"], &kinds["rule"]);
        assert_eq!(decision.format, rule.format);
        assert_eq!(decision.unit_shape, rule.unit_shape);
        assert_eq!(decision.registration, rule.registration);
        assert!(decision.locus_admits(".claude/rules/decisions/0001.md"));
        assert!(!rule.locus_admits(".claude/rules/decisions/0001.md"));
        assert!(rule.locus_admits(".claude/rules/style.md"));
    }

    #[test]
    fn published_kind_lift_takes_a_present_row_and_refuses_an_absent_one() {
        // Both verbs' custom-row loops reach their lift through this one lookup, and both
        // are total by construction — no synthetic reaches the refusal arm through a verb,
        // so this is the only place either arm can be pinned.
        let kind = test_support::skill_kind();
        let mut declared_kinds = BTreeMap::new();
        declared_kinds.insert(kind.name.clone(), kind.clone());

        let lifted = published_kind_lift(&declared_kinds, &kind.name).unwrap();
        assert_eq!(lifted.name, kind.name);
        assert_eq!(lifted.governs, kind.governs);

        let refusal = published_kind_lift(&declared_kinds, "absentee").unwrap_err();
        assert_eq!(
            refusal.to_string(),
            "kind `absentee` is declared by the lock but absent from the run's effective kind set"
        );
    }

    #[test]
    fn default_contract_from_rows_builds_a_custom_kinds_whole_default_contract() {
        // A custom kind has no built-in default to override — its committed rows are its
        // whole default contract, so a matching row contributes a brand new clause rather
        // than only flipping an existing one's severity.
        let rows = vec![
            ClauseRow {
                unit: Some("lines".to_string()),
                id: Some("spec.extent".to_string()),
                kind: Some("spec".to_string()),
                bound: Some(crate::drift::BoundRow {
                    min: None,
                    max: Some(150),
                    entry: None,
                }),
                ..test_support::clause_row("extent", "advisory")
            },
            ClauseRow {
                unit: Some("lines".to_string()),
                id: Some("rule.extent".to_string()),
                kind: Some("rule".to_string()),
                bound: Some(crate::drift::BoundRow {
                    min: None,
                    max: Some(10),
                    entry: None,
                }),
                ..test_support::clause_row("extent", "required")
            },
        ];

        let contract = default_contract_from_rows(&rows, &[], "spec").unwrap();
        assert_eq!(contract.name, "spec");
        assert_eq!(
            contract.clauses,
            vec![Clause {
                label: "spec.extent".to_string(),
                severity: Severity::Advisory,
                predicate: Predicate::Extent {
                    unit: contract::ExtentUnit::Lines,
                    max: 150,
                    whole: false,
                },
                guidance: None,
                source: None,
            }]
        );
    }

    #[test]
    fn default_contract_from_rows_rejects_a_row_it_cannot_lift() {
        // The lock is tool-written, never hand-patched: a row the closed vocabulary
        // cannot admit is corruption rejected loud, never a clause silently dropped.
        // An unknown predicate names nothing in the vocabulary.
        let unknown = vec![ClauseRow {
            kind: Some("spec".to_string()),
            ..test_support::clause_row("not_a_predicate", "advisory")
        }];
        assert!(matches!(
            default_contract_from_rows(&unknown, &[], "spec"),
            Err(ClauseRowError::Predicate { predicate }) if predicate == "not_a_predicate"
        ));

        // A known predicate missing its required argument (`section-contains` with no
        // `section` column) cannot be built either — the same loud rejection.
        let missing_arg = vec![ClauseRow {
            kind: Some("spec".to_string()),
            ..test_support::clause_row("section-contains", "advisory")
        }];
        assert!(matches!(
            default_contract_from_rows(&missing_arg, &[], "spec"),
            Err(ClauseRowError::Predicate { .. })
        ));

        // A severity outside the closed `required`/`advisory` vocabulary is rejected
        // on the severity channel.
        let bad_severity = vec![ClauseRow {
            unit: Some("lines".to_string()),
            kind: Some("spec".to_string()),
            bound: Some(crate::drift::BoundRow {
                min: None,
                max: Some(150),
                entry: None,
            }),
            ..test_support::clause_row("extent", "blocking")
        }];
        assert!(matches!(
            default_contract_from_rows(&bad_severity, &[], "spec"),
            Err(ClauseRowError::Severity { severity, .. }) if severity == "blocking"
        ));
    }

    /// The directive-backing set reads **raw disk**, never ignore-filtered: whether an
    /// `@import` target is backed is a fact about the filesystem the harness loads
    /// regardless of `.gitignore`, and the safe direction fixes it — an extra backing file only *suppresses* a
    /// finding, while pruning one could *forge* an unbacked finding on a target that
    /// exists. This is the counterpart to discovery, which *does* prune — two sets,
    /// two rules, never merged. An `@import` target even if excluded by `.gitignore`
    /// stays visible, so backed pointers aren't falsely unbacked by discovery's
    /// ignore-honoring pruning.
    #[test]
    fn repo_file_set_stays_raw_disk_including_gitignored_targets() {
        use crate::test_support::tmpdir;
        use std::fs;

        let root = tmpdir("repo-file-set");
        let dep = root.join("node_modules").join("dep");
        fs::create_dir_all(&dep).unwrap();
        fs::write(root.join(".gitignore"), "node_modules/\n").unwrap();
        fs::write(root.join("CLAUDE.md"), "# root\n").unwrap();
        // An `@import` target the harness loads even though `.gitignore` excludes it.
        fs::write(dep.join("SHARED.md"), "shared\n").unwrap();

        let files = repo_file_set(&root, &["**".to_string()]);
        assert!(
            files.iter().any(|f| f == "node_modules/dep/SHARED.md"),
            "the gitignored backing target must still be seen (raw disk): {files:?}"
        );
        assert!(files.iter().any(|f| f == "CLAUDE.md"));
    }

    /// A scoped walk keeps exactly the whole-tree entries each of its globs can match:
    /// it descends only literal prefixes, a symlinked prefix contributes nothing (a
    /// whole-tree walk never enters it), and a prefix-less glob still walks from root.
    #[test]
    fn repo_file_set_scoped_to_globs_keeps_every_whole_tree_match() {
        use crate::test_support::tmpdir;

        let root = tmpdir("repo-file-set-scoped");
        for file in [
            "src/a/x.rs",
            "src/b.rs",
            "docs/page.md",
            "target/out.rs",
            "top.md",
        ] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let globs = |list: &[&str]| list.iter().map(ToString::to_string).collect::<Vec<_>>();
        let whole = repo_file_set(&root, &globs(&["**"]));
        let scoped_globs = globs(&["src/**/*.rs", "src/a/*.rs", "docs/page.md", "*.md"]);
        let scoped = repo_file_set(&root, &scoped_globs);
        for glob in &scoped_globs {
            let matcher = crate::glob::compile_glob(glob).unwrap();
            let in_whole: Vec<_> = whole.iter().filter(|f| matcher.is_match(f)).collect();
            let in_scoped: Vec<_> = scoped.iter().filter(|f| matcher.is_match(f)).collect();
            assert_eq!(
                in_whole, in_scoped,
                "`{glob}` must see the whole-tree matches"
            );
        }
        assert_eq!(
            repo_file_set(&root, &globs(&["src/**/*.rs"])),
            vec!["src/a/x.rs", "src/b.rs"],
            "a literal prefix walks nothing outside it",
        );
        assert!(repo_file_set(&root, &[]).is_empty());

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("src"), root.join("linked")).unwrap();
            assert!(repo_file_set(&root, &globs(&["linked/**"])).is_empty());
        }
    }

    /// An absolute harness root yields the same root-relative entries a `.` root does:
    /// a `paths` glob is authored relative to the root, so a root-prefixed entry would
    /// match only a glob that opens with `**/`.
    #[test]
    fn repo_file_set_spells_entries_relative_to_an_absolute_root() {
        use crate::test_support::tmpdir;
        use std::fs;

        let root = tmpdir("repo-file-set-absolute");
        let subdir = root.join("src");
        fs::create_dir_all(&subdir).unwrap();
        fs::write(root.join("root.md"), "root").unwrap();
        fs::write(subdir.join("child.md"), "child").unwrap();

        assert!(root.is_absolute(), "the case needs an absolute root");
        assert_eq!(
            repo_file_set(&root, &["**".to_string()]),
            vec!["root.md", "src/child.md"]
        );
        // A root spelled with a `.` segment walks to the same set.
        assert_eq!(
            repo_file_set(&root.join("."), &["**".to_string()]),
            vec!["root.md", "src/child.md"]
        );
    }

    /// A `.` harness root yields entries with the `.` segment resolved away.
    #[test]
    fn repo_file_set_normalizes_relative_paths() {
        use std::fs;
        use std::path::PathBuf;

        let root = PathBuf::from(".");
        // Create test files in the current directory.
        let test_file = PathBuf::from("test-directive-backing-relative.md");
        if !test_file.exists() {
            fs::write(&test_file, "test").unwrap();
        }
        let cleanup = test_file.clone();

        let files = repo_file_set(&root, &["**".to_string()]);
        // When root is `.`, output paths are relative (normalized, with `.` removed).
        assert!(
            files
                .iter()
                .any(|f| f == "test-directive-backing-relative.md"),
            "relative root produces relative paths: {files:?}"
        );

        let _ = fs::remove_file(cleanup);
    }

    /// The two backing faces agree, with the **real walk as the oracle**: `repo_file_set`
    /// materializes the whole tree for `graph::reachable`'s paths-match channel and
    /// [`backed_on_disk`] stats one cited target at a time, and until this pin only the
    /// latter's doc comment held them together — every other case asserts a single face
    /// against hand-authored expectations, where a one-sided respell ships green — a seam
    /// gate reads what the real writer wrote.
    /// So one tree carries every shape the fold decides, the real walk runs over it, and
    /// its output drives the real predicate: each path the walk collected is backed, and
    /// each shape it excluded is not. A later change to the walk — `min_depth`,
    /// `follow_links`, an `ignore`-based reuse — fails here instead of diverging
    /// silently.
    #[test]
    fn backed_on_disk_agrees_with_the_walk_over_every_shape_the_fold_decides() {
        use crate::test_support::tmpdir;
        use std::fs;

        /// The walk's own spelling of a path — root-relative, normalized, `/`-separated —
        /// so the set face and the stat face join on one string domain. A path outside
        /// `root` keeps its full spelling, which no root-relative entry can equal.
        fn walk_spelling(root: &Path, path: &Path) -> String {
            crate::path::normalize_path(path.strip_prefix(root).unwrap_or(path))
                .to_string_lossy()
                .replace('\\', "/")
        }

        let outer = tmpdir("backing-agreement");
        let root = outer.join("harness");
        let ignored = root.join("node_modules").join("dep");
        fs::create_dir_all(&ignored).unwrap();
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(root.join(".gitignore"), "node_modules/\n").unwrap();
        fs::write(root.join("CLAUDE.md"), "# root\n").unwrap();
        fs::write(root.join("docs").join("page.md"), "page\n").unwrap();
        // Raw disk, never the discovery view: an ignored file backs its import exactly
        // as a tracked one does, on both faces.
        fs::write(ignored.join("SHARED.md"), "shared\n").unwrap();
        // Above the root: the walk starts at `root`, so this was never in the set.
        fs::write(outer.join("elsewhere.md"), "elsewhere\n").unwrap();

        // Files the fixture put where the walk must see them — the vacuity pin, so an
        // emptied set cannot pass the oracle loop below by collecting nothing.
        let mut collected = vec![
            root.join(".gitignore"),
            root.join("CLAUDE.md"),
            root.join("docs").join("page.md"),
            ignored.join("SHARED.md"),
        ];
        // Shapes the walk leaves out, each excluded for its own reason.
        let mut excluded = vec![
            root.clone(),               // `min_depth(1)` drops the root itself
            root.join("docs"),          // a directory: the walk collects files only
            outer.join("elsewhere.md"), // above the root the walk starts at
        ];

        // Unix only: the verdict under test is what a symlink's *own* file type decides,
        // and Windows needs `SeCreateSymbolicLinkPrivilege` to create one at all
        // (`tests/it/directive_classing.rs` carries the same split).
        #[cfg(unix)]
        {
            fs::write(root.join("real.md"), "real\n").unwrap();
            std::os::unix::fs::symlink(root.join("real.md"), root.join("link.md")).unwrap();
            fs::create_dir_all(root.join("real-dir")).unwrap();
            fs::write(root.join("real-dir").join("inner.md"), "inner\n").unwrap();
            std::os::unix::fs::symlink(root.join("real-dir"), root.join("link-dir")).unwrap();
            collected.push(root.join("real.md"));
            collected.push(root.join("real-dir").join("inner.md"));
            excluded.push(root.join("link.md")); // a link's own file type is not a file
            excluded.push(root.join("link-dir").join("inner.md")); // under an unentered link
        }

        let files = repo_file_set(&root, &["**".to_string()]);
        let backed = backed_on_disk(&root);

        for path in &collected {
            let spelling = walk_spelling(&root, path);
            assert!(
                files.contains(&spelling),
                "fixture drift: the walk must have collected `{spelling}`, got: {files:?}"
            );
        }

        for entry in &files {
            assert!(
                backed(&root.join(entry)),
                "the walk collected `{entry}`, so the stat resolver must back it"
            );
        }

        for path in &excluded {
            let spelling = walk_spelling(&root, path);
            assert!(
                !files.contains(&spelling),
                "fixture drift: the walk collected `{spelling}`, which this case excludes"
            );
            assert!(
                !backed(path),
                "the walk excluded `{spelling}`, so the stat resolver must not back it"
            );
        }
    }

    /// One `nested_member` row of a `citation` kind declaring the edges `edges` names,
    /// filling the leaves `leaves` names, whose format placed `placed` (`None` ⇒ no
    /// format rendered the value).
    fn citation_row(
        edges: &[&str],
        leaves: &[&str],
        placed: Option<Vec<String>>,
    ) -> drift::Declarations {
        drift::Declarations {
            assembly: edges
                .iter()
                .map(|field| drift::AssemblyFactRow {
                    fact: "edge".to_string(),
                    from: Some("citation".to_string()),
                    field: Some((*field).to_string()),
                    to: Some(vec!["rule".to_string()]),
                    provided: None,
                    member: None,
                    value: None,
                })
                .collect(),
            nested_members: vec![drift::NestedMemberRow {
                host: "memory:CLAUDE".to_string(),
                kind: "citation".to_string(),
                key: "the-standard".to_string(),
                leaves: leaves
                    .iter()
                    .map(|leaf| ((*leaf).to_string(), "rule:rust".into()))
                    .collect(),
                collections: Vec::new(),
                placed_edges: placed,
                rendered_lines: None,
                rendered_chars: None,
            }],
            ..drift::Declarations::default()
        }
    }

    /// The placement feature of the row `declarations` carries, against its kind's
    /// declared edges — the join the lift performs.
    fn placement_feature(declarations: &drift::Declarations) -> Option<BTreeMap<String, bool>> {
        let edges = drift::edge_fields_by_kind(&declarations.assembly).unwrap();
        embedded_member_features(
            &declarations.nested_members[0],
            edges.get("citation").unwrap(),
        )
        .edge_placements
    }

    /// A member's placement feature is the join of two lock families: the edges the
    /// `assembly` family says its kind declares, against the `placed_edges` its own row
    /// says the format rendered. Neither alone decides a `format-places-edges` clause.
    #[test]
    fn an_embedded_members_placement_feature_joins_declared_edges_against_the_placed_set() {
        let declarations = citation_row(
            &["source", "supersedes"],
            &["source", "supersedes"],
            Some(vec!["source".to_string()]),
        );
        assert_eq!(
            placement_feature(&declarations),
            Some(BTreeMap::from([
                ("source".to_string(), true),
                ("supersedes".to_string(), false),
            ])),
            "the edge the format never selected must read as unplaced",
        );
    }

    /// An edge field the value never filled is no edge, so it is no placement obligation:
    /// ranging over the kind's whole declared set would read the absent field as one the
    /// format dropped. An empty leaf is unfilled the same way an absent one is.
    #[test]
    fn an_unfilled_edge_field_carries_no_placement_obligation() {
        let unfilled = citation_row(
            &["source", "supersedes"],
            &["source"],
            Some(vec!["source".to_string()]),
        );
        assert_eq!(
            placement_feature(&unfilled),
            Some(BTreeMap::from([("source".to_string(), true)])),
            "the unfilled `supersedes` is no edge, so the format omitted nothing",
        );

        let mut empty_leaf = citation_row(&["source"], &["source"], Some(Vec::new()));
        empty_leaf.nested_members[0]
            .leaves
            .insert("source".to_string(), String::new().into());
        assert_eq!(placement_feature(&empty_leaf), Some(BTreeMap::new()));
    }

    /// The two ways a member offers nothing to indict stay apart: no format rendered the
    /// value at all (a layout host's document is source), versus a format that ran over a
    /// value carrying no edge. Both hold at the gate, but only this lift can tell them
    /// apart — an empty map standing for both is what left the clause undecidable.
    #[test]
    fn a_value_no_format_rendered_is_distinct_from_a_format_with_nothing_to_place() {
        assert_eq!(
            placement_feature(&citation_row(&["source"], &["source"], None)),
            None
        );
        assert_eq!(
            placement_feature(&citation_row(&["source"], &[], Some(Vec::new()))),
            Some(BTreeMap::new()),
        );

        // The row whose format ran over a filled edge and placed nothing does carry the
        // fact — an unplaced edge, which is the finding the clause exists to make.
        assert_eq!(
            placement_feature(&citation_row(&["source"], &["source"], Some(Vec::new()))),
            Some(BTreeMap::from([("source".to_string(), false)])),
        );
    }

    /// A governed File-shape kind's nested member ids fold with placement preserved when
    /// Discovery's harness root is unnormalized (e.g. `.`), mirroring the fix applied to
    /// discover_nested_file's sibling root normalization.
    #[test]
    fn resolve_kind_units_folds_nested_member_ids_with_placement_under_unnormalized_root() {
        use std::fs;
        use tempfile::TempDir;

        let temp = TempDir::new().expect("temp dir");
        let harness = temp.path();

        // Create a Memory-like directory structure with nested CLAUDE.md files.
        fs::create_dir_all(harness.join("sub")).expect("create dir");
        fs::write(
            harness.join("CLAUDE.md"),
            "# Root memory\n\nRoot-level knowledge.\n",
        )
        .expect("write root CLAUDE.md");
        fs::write(
            harness.join("sub/CLAUDE.md"),
            "# Sub memory\n\nNested knowledge.\n",
        )
        .expect("write nested CLAUDE.md");

        // Create a Discovery with the test harness, simulating `temper check`.
        let disc = import::Discovery::new(harness);

        // Get the memory kind from builtins.
        let memory_kind = builtin_kind::definition("memory").expect("memory kind exists");

        let declarations = drift::Declarations::default();
        let cache = BTreeMap::new();
        // The lock declares no custom kind, so the effective kind set over it is the
        // overlaid built-in alone.
        let declared_kinds = BTreeMap::from([(
            "memory".to_string(),
            overlay_builtin_kind(&memory_kind, &declarations).expect("overlay"),
        )]);

        // Resolve units for the memory kind with unnormalized harness root.
        let units = resolve_kind_units(&memory_kind, &disc, &declarations, &cache, &declared_kinds)
            .expect("resolve_kind_units succeeds")
            .units;

        // Both files should be discovered with distinct ids (placement preserved).
        assert_eq!(units.len(), 2, "both CLAUDE.md files should be found");

        let mut ids: Vec<String> = units.iter().map(|u| u.id.clone()).collect();
        ids.sort();

        // Root CLAUDE.md should have id "CLAUDE", nested should have id "sub:CLAUDE".
        // If the fix is not applied, both would collapse to "CLAUDE" and cause a duplicate.
        assert_eq!(
            ids,
            vec!["CLAUDE".to_string(), "sub:CLAUDE".to_string()],
            "nested members should fold with distinct ids, placement preserved"
        );
    }
}
