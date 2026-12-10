//! The extraction algebra — a kind's read side, composed from data.
//!
//! Where `crate::contract` is the engine's predicate half
//! (what an artifact must satisfy), this is the extraction half (what it *is*,
//! and how it is read). Extraction is the soundness boundary: a clause is sound
//! only if its feature is deterministically extractable, so a kind carries no
//! code of its own — its extractor is composed from a closed algebra of
//! deterministic [`Primitive`]s, authored as plain Rust data (there is no kind
//! file format to parse it from — "Decision: field typing lives in the SDK").
//!
//! Every primitive delegates to the same surface extractor the built-in
//! projectors use (`crate::extract`), so the soundness boundary is one boundary,
//! not a forked implementation that can drift.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value as JsonValue;

use crate::compose::Edge;
use crate::drift::{
    AbsenceGateRow, AssemblyFactRow, CedeRow, KindFactRow, LayoutRow, LockRowError, TemplateRow,
};
use crate::extract::{self, Features};
use crate::layout::{Layout, LayoutRegion};

/// The file locus a custom kind reads: the root
/// directory its units live under, and the one or more **templates** that select them
/// (`model/representation.md`, "locus"). `import` scans `root` for files matching any
/// template. File placement is itself an extraction primitive, so the locus is part of
/// the authored definition, not external config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Governs {
    /// The root directory the kind's units sit under (`specs`, `docs/adr`), a path
    /// relative to the harness the assembly governs.
    pub root: String,
    /// The templates that select the kind's units under `root` (`*.md`,
    /// `**/CLAUDE.md`), stored verbatim in declared order — never empty: a document at
    /// any one of them is the kind's.
    pub globs: Vec<String>,
}

/// A file locus's declared **commitment class** — whether the documents its members own
/// are committed beside the kind that declares them. Absent from a kind is the default
/// and only other class: committed, the whole shipped set's posture, where the kind and
/// its members' documents are reviewed together and `emit` owns the bytes.
///
/// A closed vocabulary, the same load-time guard [`Format`] and [`UnitShape`] carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Commitment {
    /// `local` — per-machine and uncommitted: the kind is declared and reviewed, its
    /// members' documents are not. Two consequences ride the class:
    ///
    /// - the locus is **read-side only** — the document is the governed source, read at
    ///   check in place under whatever format the kind declares, and never an `emit`
    ///   input or target, because emit's codomain is the committed tree;
    /// - its members' rows never enter the lock, deriving at read time instead, so the
    ///   committed bytes stay layer-invariant by construction rather than by a rule
    ///   something has to remember to enforce.
    Local,
}

/// A source malformation a kind's reader **forgives** — the runtime loads the document
/// anyway, so the read yields a member rather than a load fault. Declared per kind,
/// because runtimes disagree per surface: one loads a document the next skips.
///
/// A closed vocabulary, the same load-time guard [`Format`] and [`UnitShape`] carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leniency {
    /// `malformed-yaml` — a frontmatter block that does not parse as YAML loads with no
    /// fields set; the body still reads.
    MalformedYaml,
}

/// A kind's declared definition — a constructor plus its runtime residue: the
/// [`governs`](CustomKind::governs) locus, the composed [`Extraction`], the declared
/// [`relationships`](CustomKind::relationships), and the declared shape facts
/// ([`format`](CustomKind::format), [`unit_shape`](CustomKind::unit_shape),
/// [`registration`](CustomKind::registration), [`templates`](CustomKind::templates),
/// [`content`](CustomKind::content)). Every kind is Rust data — a built-in is authored
/// directly in [`crate::builtin_kind`]; there is no `KIND.md` file format to parse it from.
///
/// A custom kind is purely declare-side — it carries no clauses. Predicates over
/// its members ride the assembly's `expect`/`require` clauses.
///
/// Not `Eq`: keeping the derive `PartialEq` leaves room for future `f64`-bearing
/// fields without churn, as it does for [`Clause`](crate::contract::Clause).
#[derive(Debug, Clone, PartialEq)]
pub struct CustomKind {
    /// The kind's bare name — the `[kind.<name>]` registration key and the
    /// surface subdirectory convention key.
    pub name: String,
    /// The file locus the kind reads. [`None`] for a **nested file** kind: its members'
    /// paths compose from their host's unit and the host template's pattern, so it governs
    /// no glob of its own — nothing discovers it at one, and it contends with no other
    /// kind's locus.
    pub governs: Option<Governs>,
    /// The composed extractor over the closed algebra,
    /// authored via [`Extraction::new`]. An empty primitive set is the vacuous
    /// extractor (only the intrinsic id).
    pub extraction: Extraction,
    /// The declared relationships — which of the kind's references are edges,
    /// each an [`Edge`] whose `from` is this kind.
    /// Absent ⇒ empty (the default [`CustomKind::new`] leaves it at).
    pub relationships: Vec<Edge>,
    /// The declared projection format — how a member's on-disk artifact is shaped.
    /// A closed vocabulary; absent ⇒ `None`. Each built-in frontmatter kind declares
    /// [`Format::YamlFrontmatter`]; a relocation row that diverges on it is a namespace
    /// collision, decided by `row_relocates_builtin`.
    pub format: Option<Format>,
    /// The declared unit shape — whether a member is a lone file (id from the stem),
    /// a directory with companions (id from the directory name), or a lone file whose
    /// id is read from a declared field (an agent's `name`).
    /// A closed enum; absent ⇒ `None`. Read by the surface loaders
    /// ([`crate::frontmatter`], [`crate::json_manifest`]) to derive a member's id from
    /// its unit.
    pub unit_shape: Option<UnitShape>,
    /// The declared registration — the kind's world fact: the **set** of documented
    /// channels a member reaches the world over (user invocation and description
    /// trigger are channels, not rivals; `builtins.md`, "The shipped kinds"). A closed
    /// per-channel vocabulary; empty ⇒ no declared registration (today's built-in kinds
    /// each declare at least one). Read by the reachability walk ([`crate::graph`]) to
    /// decide a member's world edge is live iff any one channel is.
    pub registration: Vec<Registration>,
    /// The kind's declared **templates** — one per inner layer of nested members it
    /// hosts: the child kind it nests, plus the path pattern that layer's children sit
    /// at when they are files, a declared fact carried
    /// through the lock's own [`KindFactRow::templates`]. A host's *actual* embedded
    /// members are resolved independently, off `Declarations::nested_members` by
    /// address (`builtin_kind::features`); any predicate over a nested member's
    /// interior rides the assembly's `expect`/`require` clauses. Absent ⇒ empty.
    pub templates: Vec<Template>,
    /// The kind's declared **content** — whether a member's body is one verbatim prose
    /// value ([`Content::File`], the default), a declared [`Layout`] over the body's
    /// heading tree, or [`Content::Fields`] (no body slot at all). Absent from the row
    /// reads as [`Content::File`].
    pub content: Content,
    /// The kind's declared **collection address** — for a registration member surfacing
    /// inside a host manifest (a hook, an MCP server), the key path it registers at; the
    /// manifest is the kind's own starless [`governs`](CustomKind::governs) locus
    /// ([`manifest`](CustomKind::manifest)). `None` for a kind that owns its own file
    /// locus. Read back off the row's `collection_address` column.
    pub collection_address: Option<CollectionAddress>,
    /// The file locus's declared **commitment class** — [`Commitment::Local`] for a
    /// per-machine, uncommitted locus; absent ⇒ committed, the class every shipped kind
    /// takes. Meaningless without a [`governs`](CustomKind::governs) locus, the one fence
    /// [`local_locus_fault`](CustomKind::local_locus_fault) states; admissible over any
    /// declared content and format. Read back off the row's `commitment` column.
    pub commitment: Option<Commitment>,
    /// The source malformations the kind's reader forgives ([`Leniency`]); empty ⇒ every
    /// malformation is a load fault. Read back off the row's `leniency` column.
    pub leniency: Vec<Leniency>,
    /// The file locus's declared **excluded** paths — harness-relative, each a starless
    /// path the [`governs`](CustomKind::governs) template matches or a directory it
    /// reaches beneath (excluding every path under it), which no member of
    /// the kind owns: discovery, `locus-declared` and the guard all leave it ungoverned
    /// ([`locus_admits`](CustomKind::locus_admits)). Read back off the row's `exclude` column.
    pub excluded: Vec<String>,
    /// The file locus's **absence gates** — a template whose documents open their
    /// channels only where none of the gate's documents sits at or above them
    /// ([`absence_closer`](CustomKind::absence_closer)). Read back off the row's
    /// `absence_gate` column.
    pub absence_gates: Vec<AbsenceGate>,
    /// The filename a kind additionally recognizes directly at the harness root,
    /// alongside its `governs` subdirectory locus. `None` for every kind today except
    /// `skill`, which declares `Some("SKILL.md".to_string())` — the bare-root-is-a-skill
    /// convention (code.claude.com/docs/en/skills, retrieved 2026-07-16). The mechanism
    /// generalizes to any kind that declares a bare-root file, not hardwired by name.
    pub bare_root_file: Option<String>,
    /// The **documented defaults** of this kind's top-level fields — the value the runtime
    /// reads where a member leaves the field unauthored. Empty for every kind today except
    /// `mcp-server`, whose `type` reads as `stdio` when absent
    /// (code.claude.com/docs/en/mcp, retrieved 2026-07-15). A row-less built-in fact
    /// ([`crate::builtin_kind`]), never an authoring surface, and read by exactly one
    /// judge: a `when` guard over the field locates the default where the member is
    /// silent ([`crate::engine::validate_as_read`]), so a guarded body binds where the
    /// runtime would. Every other predicate still reads the authored bytes.
    pub field_defaults: BTreeMap<String, String>,
    /// The **base** kind this one is a subkind of, by bare name — read off the row's
    /// `base` column. `None` for every other kind, a relocation included.
    pub base: Option<String>,
    /// The locus patterns ([`locus_pattern`]) this kind's own locus cedes, each with the
    /// kind it cedes to: each subkind's, whose documents are that subkind's member alone,
    /// and each directory-unit host's unit subtree ([`unit_subtree_pattern`]) this locus
    /// reaches into at any depth ([`reaches_into_at_any_depth`]), whose files the host's
    /// template claim holds. Derived when the run's effective kind set is assembled; emit
    /// records it on the lock row ([`KindFactRow::ceded`]).
    pub ceded: Vec<CedeRow>,
}

/// A kind's declared **content** — how a member's authored body is shaped. The body is
/// one verbatim prose value ([`File`](Content::File), the default every built-in takes),
/// a declared [`Layout`] over the body's heading tree, or nothing at all
/// ([`Fields`](Content::Fields) — a registration member has fields and edges but no prose
/// to fill). An absent row column reads as `File`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    /// `file` — the body is one verbatim prose value, copied byte-for-byte.
    File,
    /// `layout` — the body is a declared template over its heading tree.
    Layout(Layout),
    /// `fields` — no body slot: the member is its typed fields and edges, nothing more
    /// (a hook, an MCP server). Distinct from [`File`](Content::File), which still carries
    /// a verbatim prose body.
    Fields,
}

/// A collection's declared **entry shape** — whether a value at a collection address
/// is an object (its keys are the member's fields), a scalar (the value is a single field
/// carrying its name), or a group-array (an array of groups with lifted fields and a
/// member array). The entry-shape fact is a closed vocabulary, the same load-time reject
/// [`Format`]/[`UnitShape`]/[`Registration`] carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryShape {
    /// `object` — the value's keys are the member's fields (the unmarked default).
    Object,
    /// `scalar` — the value is the member's one declared field, carrying that field's name.
    Scalar { field: String },
    /// `group-array` — the value is an array of groups, each carrying lifted shared fields
    /// plus a member array.
    GroupArray {
        /// The key of the member array within each group.
        member_key: String,
        /// The lifted shared field names, each carried alongside the member array.
        lifted_fields: Vec<String>,
    },
}

/// A registration member's declared **collection address** — where inside a host manifest
/// its registration surfaces. A hook registers under its lifecycle event in
/// `settings.json`'s `hooks`; an MCP server registers by name under `.mcp.json`'s
/// `mcpServers`. The address names only the key path inside the manifest — which manifest
/// is the kind's starless locus ([`CustomKind::manifest`]). The
/// [`key_path`](CollectionAddress::key_path) is a closed vocabulary, the same load-time
/// reject [`Format`]/[`UnitShape`]/[`Registration`] carry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionAddress {
    /// The key path within the manifest the member's registration keys at.
    pub key_path: CollectionKeyPath,
    /// The entry's declared shape — whether it's an object, scalar, or group-array.
    pub entry_shape: EntryShape,
}

/// A collection address's **key path** — the closed vocabulary of manifest key paths a
/// registration member surfaces at. Any other wire label is a load error, the same
/// closed-vocabulary guard [`Format`]/[`UnitShape`]/[`Registration`] carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionKeyPath {
    /// `hooks.<Event>` — a hook keys under its lifecycle event in the manifest's `hooks`
    /// map (`settings.json`).
    HooksEvent,
    /// `mcpServers.*` — an MCP server keys by name under the manifest's `mcpServers` map
    /// (`.mcp.json`).
    McpServers,
    /// `enabledPlugins.*` — an installed plugin keys by its `<plugin>@<marketplace>`
    /// identity under the manifest's `enabledPlugins` map (`settings.json`).
    EnabledPlugins,
    /// `extraKnownMarketplaces.*` — a known marketplace keys by name under the manifest's
    /// `extraKnownMarketplaces` map (`settings.json`).
    ExtraKnownMarketplaces,
}

/// The declared field the **marketplace half** of an `enabledPlugins` key surfaces under.
/// A key is `<plugin>@<marketplace>`, a composite identity; the marketplace half is a
/// declared edge to the `known-marketplace` member it names, so the read
/// splits it off the key and folds it on here — the one home the SDK's edge declaration
/// (`sdk/src/builtins.ts`, `installedPlugin`'s `edgeFields`) and the reference graph that
/// resolves it (`crate::graph`) both name, so the edge field and the value it reads cannot
/// drift apart.
pub(crate) const MARKETPLACE_FIELD: &str = "marketplace";

/// The key a matcher group carries its **handler array** under — the `member_key` of the
/// `hook` kind's group-array entry shape, the field an authored group spells its handlers
/// in, and the key the settings adapter nests them back under. One home the SDK's
/// declaration (`sdk/src/builtins.ts`'s `HOOK_HANDLER_KEY`) and every engine site that
/// reads it both name, so the wire key and the shape that walks it cannot drift apart
/// (code.claude.com/docs/en/hooks, "Matcher patterns", retrieved 2026-09-29).
pub(crate) const HOOK_HANDLER_KEY: &str = "hooks";

/// The one group-level field a matcher group **lifts** beside its handlers — the other
/// half of a group's `(event, matcher)` identity, paired with [`HOOK_HANDLER_KEY`] on the
/// same declaration (`sdk/src/builtins.ts`'s `HOOK_MATCHER_KEY`, same source).
pub(crate) const HOOK_MATCHER_KEY: &str = "matcher";

impl CollectionKeyPath {
    /// The manifest's **top-level collection key** this key path walks into — the object
    /// whose entries are the registration members. `hooks.<Event>` reads the `hooks`
    /// object; `mcpServers.*` the `mcpServers` object. The one place the wire key paths
    /// map to their manifest object, so the adapter's walk (`crate::json_manifest`) names
    /// no literal of its own.
    #[must_use]
    pub fn collection_key(self) -> &'static str {
        match self {
            CollectionKeyPath::HooksEvent => "hooks",
            CollectionKeyPath::McpServers => "mcpServers",
            CollectionKeyPath::EnabledPlugins => "enabledPlugins",
            CollectionKeyPath::ExtraKnownMarketplaces => "extraKnownMarketplaces",
        }
    }

    /// The **wire label** for this key path — the exact strings the closed vocabulary
    /// parses in [`collection_key_path_from_label`], now encoded here for serialization
    /// and diagnostics. The four labels are `hooks.<Event>`, `mcpServers.*`,
    /// `enabledPlugins.*`, and `extraKnownMarketplaces.*`.
    #[must_use]
    pub fn wire_label(self) -> &'static str {
        match self {
            CollectionKeyPath::HooksEvent => "hooks.<Event>",
            CollectionKeyPath::McpServers => "mcpServers.*",
            CollectionKeyPath::EnabledPlugins => "enabledPlugins.*",
            CollectionKeyPath::ExtraKnownMarketplaces => "extraKnownMarketplaces.*",
        }
    }

    /// The field a member's own **collection key** surfaces under, when the key path names
    /// one — the `<Event>` in `hooks.<Event>` is the member's lifecycle-event *field*
    /// (`event`), so a member read at that address carries its event as a checkable field a
    /// clause can range over. `mcpServers.*` and `enabledPlugins.*` name no such field:
    /// each key is its member's identity — a server's name, a plugin's
    /// `<plugin>@<marketplace>` — not a field the member carries alongside one. `None`
    /// leaves the read surfacing only the entry's own fields.
    #[must_use]
    pub fn key_field(self) -> Option<&'static str> {
        match self {
            CollectionKeyPath::HooksEvent => Some("event"),
            CollectionKeyPath::McpServers
            | CollectionKeyPath::EnabledPlugins
            | CollectionKeyPath::ExtraKnownMarketplaces => None,
        }
    }

    /// The **identity-derived edge field** an entry keyed at this path surfaces, split off
    /// its composite key — the `(field, value)` folded onto the member exactly as
    /// [`key_field`](CollectionKeyPath::key_field) folds an event, so the reference graph
    /// reads it off the member's features. An `enabledPlugins` key is
    /// `<plugin>@<marketplace>`, whose marketplace half is a declared edge to the
    /// `known-marketplace` member it names; the other key paths carry a
    /// whole identity with no edge half. `None` also for a key carrying no non-empty
    /// marketplace segment — a malformed key names no marketplace to resolve, so it dangles
    /// under no forged empty name.
    #[must_use]
    pub(crate) fn identity_edge(self, key: &str) -> Option<(&'static str, String)> {
        match self {
            CollectionKeyPath::EnabledPlugins => {
                let (_plugin, marketplace) = key.split_once('@')?;
                (!marketplace.is_empty()).then(|| (MARKETPLACE_FIELD, marketplace.to_string()))
            }
            CollectionKeyPath::HooksEvent
            | CollectionKeyPath::McpServers
            | CollectionKeyPath::ExtraKnownMarketplaces => None,
        }
    }

    /// Whether the manifest this collection canonically owns carries **nothing but** this
    /// collection — so modelling it covers the whole file. `.mcp.json` is wholly its
    /// `mcpServers` map (code.claude.com/docs/en/mcp, retrieved 2026-07-10), so an
    /// `mcp-server` kind governs the file outright; `settings.json` carries permissions,
    /// env, and more alongside its `hooks`, so a `hook` kind covers only that one segment
    /// and the file's own document is the `settings` container's
    /// (code.claude.com/docs/en/settings, retrieved 2026-07-10). The coverage note reads
    /// this to decide whether a manifest kind's locus claims its host path at all.
    #[must_use]
    pub fn spans_whole_manifest(self) -> bool {
        match self {
            CollectionKeyPath::McpServers => true,
            CollectionKeyPath::HooksEvent
            | CollectionKeyPath::EnabledPlugins
            | CollectionKeyPath::ExtraKnownMarketplaces => false,
        }
    }
}

/// The framework edge field every kind carries — the fill-edge key whose entries name
/// requirements. A layout field section on this slot is always an edge slot, alongside
/// any the kind's own declared [`relationships`](CustomKind::relationships) name.
pub const SATISFIES_EDGE_FIELD: &str = "satisfies";

/// A kind's declared **projection format** — the closed vocabulary naming how a
/// member's on-disk artifact is shaped. The engine implements each format once,
/// generically, and a file kind's declared entry decides which adapter reads its
/// artifact. Any value outside the vocabulary is a load error, the same
/// closed-vocabulary guard the extraction primitives carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// `yaml-frontmatter` — YAML frontmatter over a markdown body, the Claude Code
    /// family's shape.
    YamlFrontmatter,
    /// `json-document` — the whole artifact is one JSON object, its top-level keys the
    /// member's own fields and its identity a declared key among them. A member owns the
    /// document rather than surfacing in one collection of it, which is what separates
    /// this format from a [`CollectionAddress`]-carrying manifest kind.
    JsonDocument,
    /// `toml-document` — the whole artifact is one TOML table, its top-level keys the
    /// member's own fields and its identity a declared key among them: the
    /// [`JsonDocument`](Format::JsonDocument) read over a second grammar. A **read face
    /// only** — no write twin exists, so a member of a kind declaring it is read and gated
    /// in place and never projected.
    TomlDocument,
}

impl Format {
    /// The declared label this format lifts from — the inverse of
    /// [`format_from_label`], so a diagnostic names the format in the same
    /// vocabulary the author declared it in.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Format::YamlFrontmatter => "yaml-frontmatter",
            Format::JsonDocument => "json-document",
            Format::TomlDocument => "toml-document",
        }
    }
}

/// A kind's declared **unit shape** — the format fact that varies per kind:
/// whether a member's on-disk artifact is a lone file, its
/// identity the filename stem; a directory with companions, its identity the
/// directory name; a lone file whose identity is read from a declared field
/// rather than derived from the path; or a lone file named by its whole path under the
/// locus. A closed enum; any other
/// value is a load error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitShape {
    /// `file` — a lone file; the member's id is its filename stem (a rule's
    /// `.claude/rules/rust.md`), prefixed by any wildcard-spanned placement joined with `:`
    /// (a nested memory's `apps:web:CLAUDE`).
    File,
    /// `directory` — a directory with companions; the member's id is the directory
    /// name (a skill's `.claude/skills/<name>/SKILL.md`).
    Directory,
    /// `named-field` — a lone file whose id is read from a declared field, not the
    /// filename (an agent's frontmatter `name`, a JSON document's top-level `name`; any
    /// containing subdirectory is purely organizational). The field is read from whichever
    /// surface the kind's [`Format`] carries its fields on.
    NamedField {
        /// The declared field the id is read from.
        field: String,
    },
    /// `named-field-or-file` — a lone file whose id is read from a declared field when it
    /// carries a string, else its filename stem exactly as [`File`](UnitShape::File) folds
    /// it (an output style's frontmatter `name`, else `<stem>`). A member whose frontmatter
    /// is absent or forgiven as unparseable takes the stem.
    NamedFieldOrFile {
        /// The declared field the id is read from first.
        field: String,
    },
    /// `starred-segment` — a lone file whose id is the directory segment its `*/<file>`
    /// glob stars, not its filename stem (a `conventions.md` keyed by its parent folder).
    /// Distinct from [`Directory`](UnitShape::Directory): that shape owns the directory and
    /// hosts its templated companions, whereas this file borrows the segment for identity
    /// only, so it coexists inside another kind's directory (a `conventions.md` sitting in a
    /// skill's directory, which `skill` owns).
    StarredSegment,
    /// `path` — a lone file whose id is its whole path under the fold base, each directory
    /// separator spelled `:` and the extension dropped (a command's
    /// `.claude/commands/frontend/component.md` is `frontend:component`; `builtins.md`,
    /// "The shipped kinds"). Derived and placed exactly as [`File`](UnitShape::File) is; the
    /// label records that the `:`-joined path is the documented invocation name.
    Path,
}

/// A kind's declared registration — one **channel** among the inbound boundary edges
/// of the relation graph: one documented way the harness reaches a
/// member, per-kind mechanics over per-member data. A closed vocabulary harvested from the kinds
/// temper ships; any other value is a load error, the same closed-vocabulary guard
/// [`Format`] and [`UnitShape`] carry. The three field-carrying variants name the
/// declared frontmatter field they range over, never a value — the glob/description
/// *values* stay the member's ordinary clauses. A kind declares a **set** of these
/// ([`CustomKind::registration`]) — user invocation and description trigger are
/// channels, not rivals (`builtins.md`, "The shipped kinds"). Inert until REACHABILITY
/// reads the set to decide a member's world edge is live iff any one channel is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registration {
    /// `always` — loaded at launch, unconditionally (a rule without `paths`;
    /// `CLAUDE.md` itself). Carries no field: the edge is unconditional.
    Always,
    /// `user-invoked` — the member is directly invocable by name (a skill's `/name`).
    /// Carries no field: no repo-decidable criterion names this channel dead, mirroring
    /// [`Always`](Registration::Always) — a member's `user-invocable` modulating field
    /// is an ordinary declared field, not part of this channel's identity.
    UserInvoked,
    /// `description-trigger(field)` — the named field is always in context, the body
    /// loading on invocation (a skill's `description`). The field names the declared
    /// frontmatter field the trigger ranges over.
    DescriptionTrigger {
        /// The declared frontmatter field always kept in context.
        field: String,
    },
    /// `paths-match(field)` — the member activates when the agent reads files matching
    /// the named glob field (a path-scoped rule's `paths`).
    PathsMatch {
        /// The declared frontmatter field carrying the registration glob.
        field: String,
    },
    /// `on-read-beneath` — the member loads the first time Claude reads a file beneath its
    /// [`home`](member_home): the root's at launch, a subdirectory's on demand (a
    /// subdirectory's `CLAUDE.md`). Carries no field — placement is the criterion — and,
    /// like [`Always`](Registration::Always), is never provably dead: the member is itself
    /// a file beneath its home.
    OnReadBeneath,
    /// `paths-listing(field)` — the member joins the invocation listing the first time a
    /// file tool reads a file the named glob field matches; an absent or blank field lists
    /// it from session start (a skill's own `paths`). Unlike
    /// [`PathsMatch`](Registration::PathsMatch) the read opens the listing, never the body,
    /// which still loads only on invocation; a present glob set matching no file is dead
    /// on the same terms.
    PathsListing {
        /// The declared frontmatter field carrying the listing glob.
        field: String,
    },
    /// `event(field)` — the member executes at a named lifecycle event (carried for the
    /// future `hook` kind). The field names the declared lifecycle-event field.
    Event {
        /// The declared frontmatter field naming the lifecycle event.
        field: String,
    },
    /// `connection` — the member reaches the world by the harness connecting to it (an MCP
    /// server temper models off `.mcp.json`). Carries no field: whether a connection
    /// succeeds is a runtime fact temper cannot decide, so like [`Always`](Registration::Always)
    /// the channel is never provably dead.
    Connection,
    /// `enablement` — the member reaches the world by the harness *enabling* it: an entry
    /// in `settings.json`'s `enabledPlugins` map (an installed plugin). Carries the name
    /// of the declared field that carries the enablement gate. Unlike a connection, this
    /// channel is repo-decidable: the member's declared field (typically `enabled`) carries
    /// the entry's documented `false`, which gates the member outright (`builtins.md`,
    /// "The shipped kinds"). The gate rides that field, never a second channel entry.
    Enablement { field: String },
    /// `registry` — the member reaches the world by the harness carrying it in a registry:
    /// an entry in `settings.json`'s `extraKnownMarketplaces` map (a known marketplace).
    /// Carries no field — the entry's own presence IS the channel, exactly as
    /// [`Connection`](Registration::Connection)'s is. Unlike an
    /// [`Enablement`](Registration::Enablement), no declared field gates it: whether the
    /// marketplace the entry names actually resolves is a fetch-time fact temper cannot
    /// decide, so like a connection this channel is never provably dead.
    Registry,
    /// `selected(field)` — the member is selected by another member's declared edge under
    /// the named field, and the runtime loads the selected member at launch: the active
    /// output style a settings file's `outputStyle` names rides every request from launch
    /// (code.claude.com/docs/en/output-styles, "How output styles work", retrieved
    /// 2026-11-27). The field names the **selecting** edge's field, never one of the
    /// member's own — selection is a fact of the corpus's resolved edges. A member no committed edge selects has no load
    /// moment the tree can show, and like [`Connection`](Registration::Connection) the
    /// channel is never provably dead: a user-scope setting or the `/config` picker may
    /// select it from outside the tree.
    Selected {
        /// The selecting edge's declared field (`outputStyle`).
        field: String,
    },
    /// `on-read` — the member loads on demand when it is read, as its host's references
    /// direct: a skill's supporting document enters context when the skill's body sends
    /// Claude to it (code.claude.com/docs/en/skills, "Add supporting files", retrieved
    /// 2026-11-26). Derived, never declared — no lock label spells it; the
    /// [`SUPPORTING_DOC`](crate::builtin_kind::SUPPORTING_DOC) lift supplies it. Never provably dead on its own: whether a body
    /// references the member is its kind's `degree` clause, not this channel.
    OnRead,
}

/// A **template** a kind declares for one inner layer of nested members it hosts: the
/// child kind, plus the path pattern its children sit at when they are files
/// (`specs/model/representation.md`, "kind"), serialized whole into the lock. Any
/// *predicate* over a nested member's interior rides the assembly's `expect`/`require`
/// clauses, **out of the kind object** — the same ownership line extraction and contract
/// split on everywhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Template {
    /// The child kind — for an embedded layer the `member.<kind>` a fence info string
    /// carries (`member.decision surface-authority` → `decision`); for a file layer the
    /// kind each child's own unit is read as. Either way the kind's own declared nesting
    /// fact. A host's actual [`EmbeddedMember`](crate::extract::EmbeddedMember)s are
    /// resolved independently, off `Declarations::nested_members` by address.
    pub kind: String,
    /// The path pattern a file child's unit sits at, relative to the parent's unit.
    /// [`None`] for an embedded layer, whose children live in the host's body and own no
    /// unit. Both faces compose against it: emit writes a child's projection under its
    /// host's unit at this pattern, and discovery classifies an adopted harness's matching
    /// files there as that host's children — the pattern's one home is the host, so the
    /// child kind governs no glob of its own.
    pub path: Option<String>,
}

impl CustomKind {
    /// Construct a kind's declared definition directly — the constructor a built-in
    /// (`crate::builtin_kind`) or a future SDK-authored custom kind supplies its five
    /// facts through. There is no file format to load it from:
    /// every field here is plain Rust data, set by
    /// the caller rather than parsed.
    #[must_use]
    pub fn new(name: impl Into<String>, governs: Governs, extraction: Extraction) -> Self {
        Self::with_locus(name, Some(governs), extraction)
    }

    /// Construct a **host-composed** kind's declared definition — the no-glob spelling of
    /// the locus: the kind governs nothing and nothing discovers it at a glob, because its
    /// members reach the corpus through a host member instead. *Which* of the two
    /// host-composed spellings the SDK draws them apart as — a nested file whose path
    /// composes from its host's unit, or an embedded value that owns no file at all — is
    /// the **host's** fact, not this kind's, and it is carried by the host kind's
    /// [`Template::path`]: `Some` for a file layer, [`None`] for an embedded one. Both
    /// collapse to `governs: None` here, so one constructor serves both.
    #[must_use]
    pub fn host_composed(name: impl Into<String>, extraction: Extraction) -> Self {
        Self::with_locus(name, None, extraction)
    }

    /// The shared body of the two constructors — a kind's definition at either locus, its
    /// remaining facts at their declare-nothing defaults.
    fn with_locus(
        name: impl Into<String>,
        governs: Option<Governs>,
        extraction: Extraction,
    ) -> Self {
        Self {
            name: name.into(),
            governs,
            extraction,
            relationships: Vec::new(),
            format: None,
            unit_shape: None,
            registration: Vec::new(),
            templates: Vec::new(),
            content: Content::File,
            collection_address: None,
            commitment: None,
            leniency: Vec::new(),
            excluded: Vec::new(),
            absence_gates: Vec::new(),
            bare_root_file: None,
            field_defaults: BTreeMap::new(),
            base: None,
            ceded: Vec::new(),
        }
    }

    /// The gate that shuts on the member at `harness_relative`, and the document whose
    /// presence shuts it, when one does — the shut arm of
    /// [`absence_gate`](CustomKind::absence_gate). [`None`] for a member whose template
    /// carries no gate, or whose gate stays open.
    #[must_use]
    pub fn absence_closer(
        &self,
        harness_relative: &str,
        exists: impl Fn(&str) -> bool,
    ) -> Option<AbsenceClosure> {
        match self.absence_gate(harness_relative, exists)? {
            AbsenceGateState::Shut(closure) => Some(closure),
            AbsenceGateState::Open(_) => None,
        }
    }

    /// The state of the absence gate the member at `harness_relative` sits behind. The
    /// member is judged from its **home** — its own directory, a `.claude/` folder folded
    /// into the directory holding it, so `.claude/AGENTS.md` and `AGENTS.md` share one. A
    /// member homed at the harness root (the working directory) loads at launch, and its
    /// [`AbsenceGateScope::Launch`] gate shuts on any `absent` path there or above; the
    /// harness root bounds the walk, so that is the root itself. A member homed in a
    /// subdirectory loads on demand, and its [`AbsenceGateScope::OnDemand`] gate shuts
    /// only on that subdirectory's own `absent` paths, never one above it. [`None`] for a
    /// member whose template carries no gate.
    #[must_use]
    pub fn absence_gate(
        &self,
        harness_relative: &str,
        exists: impl Fn(&str) -> bool,
    ) -> Option<AbsenceGateState> {
        let governs = self.governs.as_ref()?;
        let template = governs.globs.iter().find(|glob| {
            crate::glob::compile_glob(&locus_pattern(&governs.root, glob))
                .is_some_and(|matcher| matcher.is_match(harness_relative))
        })?;
        let gate = self
            .absence_gates
            .iter()
            .find(|gate| &gate.template == template)?;
        let home = member_home(harness_relative)?;
        let scope = if home.as_os_str().is_empty() {
            AbsenceGateScope::Launch
        } else {
            AbsenceGateScope::OnDemand
        };
        let closure = gate.absent.iter().find_map(|absent| {
            let candidate =
                crate::path::HarnessRelativePath::from_path(&home.join(absent)).to_string();
            exists(&candidate).then_some(AbsenceClosure {
                scope,
                closer: candidate,
            })
        });
        Some(closure.map_or(AbsenceGateState::Open(scope), AbsenceGateState::Shut))
    }

    /// Whether `harness_relative` is a member path of this kind's own file locus — its
    /// [`governs`](CustomKind::governs) template match less its declared
    /// [`excluded`](CustomKind::excluded) paths and its subkinds'
    /// [`ceded`](CustomKind::ceded) loci ([`locus_admits`]). A kind governing no locus
    /// admits no path.
    #[must_use]
    pub fn locus_admits(&self, harness_relative: &str) -> bool {
        self.governs.as_ref().is_some_and(|governs| {
            locus_admits_any(
                &governs.patterns(),
                &self.excluded,
                &self.ceded,
                harness_relative,
            )
        })
    }

    /// The template of this kind's locus a document at `file` sits at, read against the
    /// fold base `base` ([`Governs::glob_folded_at`]); [`None`] for a kind governing no
    /// locus.
    #[must_use]
    pub fn template_at(&self, base: &Path, file: &Path) -> Option<&str> {
        self.governs
            .as_ref()
            .map(|governs| governs.glob_folded_at(base, file))
    }

    /// Declare this kind's file locus **local** — per-machine and uncommitted
    /// ([`Commitment::Local`]). The class is the locus's fact, so a kind that governs no
    /// glob has none to declare; [`local_locus_fault`](CustomKind::local_locus_fault)
    /// states that fence rather than this setter refusing it, so a malformed declaration
    /// surfaces as one loud finding at the gate instead of two different failures
    /// depending on which door it came through.
    #[must_use]
    pub fn local(mut self) -> Self {
        self.commitment = Some(Commitment::Local);
        self
    }

    /// The host manifest a registration kind surfaces in — its locus glob, the one file a
    /// collection address keys inside (`settings.json`, `.mcp.json`). [`None`] for a kind
    /// declaring no [`collection_address`](CustomKind::collection_address).
    #[must_use]
    pub fn manifest(&self) -> Option<&str> {
        self.collection_address.as_ref()?;
        self.governs.as_ref()?.sole_glob()
    }

    /// Why this kind's declared commitment class is inadmissible, or [`None`] when it is
    /// sound — the class is a *file* locus's fact, and a nested-file kind governs no glob
    /// of its own, so it has no locus to class.
    ///
    /// That locus fence is the whole of it. The class rules the *read* side — the document
    /// is the governed source, read in place under whatever format the kind declares, and
    /// never an emit input or target — so no content or format is inadmissible under it:
    /// the property carrying the trust story is read-never-written, and every declared
    /// read face serves it.
    #[must_use]
    pub fn local_locus_fault(&self) -> Option<String> {
        if self.commitment != Some(Commitment::Local) {
            return None;
        }
        if self.governs.is_none() {
            return Some(
                "it declares no file locus — a commitment class is a file locus's \
                 fact, and a nested file kind's members compose their paths from their \
                 host's unit instead"
                    .to_string(),
            );
        }
        None
    }

    /// A kind with no file locus declares a non-empty `registration`.
    ///
    /// Like any locus with no file of its own, an embedded (or nested-file) member loads
    /// through its host, never on its own, so it declares nothing — a declared channel is
    /// a well-formedness fault. The derived [`OnRead`](Registration::OnRead) is no
    /// declaration.
    #[must_use]
    pub fn registration_locus_fault(&self) -> Option<String> {
        let declared = self
            .registration
            .iter()
            .any(|channel| *channel != Registration::OnRead);
        if self.governs.is_none() && declared {
            return Some(
                "like any locus with no file of its own, an embedded member loads \
                 through its host, never on its own, so it registers nothing — its \
                 registration is empty, and a non-empty registration is a well-formedness \
                 fault"
                    .to_string(),
            );
        }
        None
    }

    /// Reconstruct a kind's declared definition from the committed lock's own
    /// [`KindFactRow`]: the row's five-fact residue lifts into `governs`/`format`/
    /// `unit_shape`/`registration` directly. The reconstructed extractor stays the
    /// same generic markdown-structure set every built-in composes
    /// (`headings`/`sections`/`line_count`/`placement`); a floor clause's own `field`
    /// column, plus the permissive frontmatter fold every custom member's extraction
    /// already runs through (`crate::builtin_kind::features`), is what actually ranges
    /// over a custom member's declared fields — never a per-kind `Field` primitive list.
    ///
    /// The row's `templates` column lifts into one [`Template`] per declared inner layer
    /// — child kind plus a file layer's path pattern; the kind's own declared nesting
    /// fact. A host's actual
    /// embedded members are resolved independently, off `Declarations::nested_members`
    /// by address (`crate::builtin_kind::features`), so the reconstructed extraction
    /// needs no `Fenced` primitive of its own to serve them.
    ///
    /// # Errors
    ///
    /// Returns a [`LockRowError`] when the `locus_glob` is not a placement template
    /// ([`PLACEMENT_TEMPLATE_COLUMN`]), when an `exclude` entry is not a starless path the
    /// locus governs ([`EXCLUDE_COLUMN`]), or when a `format`/`unit_shape`/`registration`/`shape`/
    /// `collection_address` label or a layout region falls outside its closed vocabulary —
    /// the tool-written lock carries only labels the SDK could emit, so an unknown one is
    /// corruption rejected at load.
    pub fn from_kind_fact_row(row: &KindFactRow) -> Result<Self, LockRowError> {
        if let Some(glob) = row
            .locus_glob
            .iter()
            .find(|glob| !crate::glob::is_placement_template(glob))
        {
            // The closed vocabulary here is the template grammar itself: a glob outside it
            // is a locus no placement can write back to.
            return Err(LockRowError::Vocabulary {
                family: "kind".to_string(),
                column: PLACEMENT_TEMPLATE_COLUMN.to_string(),
                value: glob.clone(),
            });
        }
        Ok(CustomKind {
            format: format_from_row(row)?,
            unit_shape: match &row.unit_shape {
                Some(label) => Some(kind_vocab(
                    label,
                    "unit_shape",
                    unit_shape_from_label(label),
                )?),
                None => None,
            },
            registration: if row.name == crate::builtin_kind::SUPPORTING_DOC
                && row.locus_glob.is_empty()
                && row.registration.is_empty()
            {
                vec![Registration::OnRead]
            } else {
                row.registration
                    .iter()
                    .map(|label| kind_vocab(label, "registration", registration_from_label(label)))
                    .collect::<Result<Vec<_>, _>>()?
            },
            templates: row.templates.iter().map(template_from_row).collect(),
            content: content_from_row(row)?,
            collection_address: collection_address_from_row(row)?,
            commitment: commitment_from_row(row)?,
            leniency: row
                .leniency
                .iter()
                .map(|label| kind_vocab(label, "leniency", leniency_from_label(label)))
                .collect::<Result<Vec<_>, _>>()?,
            excluded: excluded_from_row(row)?,
            absence_gates: absence_gates_from_row(row)?,
            bare_root_file: None,
            field_defaults: BTreeMap::new(),
            base: row.base.clone(),
            ..CustomKind::with_locus(
                row.name.clone(),
                // The two columns are one spelling: an `at` locus writes both, a nested file
                // kind neither — so the row is never mined for a root+glob it does not carry.
                row.locus_root
                    .clone()
                    .filter(|_| !row.locus_glob.is_empty())
                    .map(|root| Governs {
                        root,
                        globs: row.locus_glob.clone(),
                    }),
                Extraction::new(vec![
                    Primitive::LineCount,
                    Primitive::Headings,
                    Primitive::Sections,
                    Primitive::Placement,
                ]),
            )
        })
    }

    /// Run the kind's composed extractor over `unit` — the primitive algebra only.
    /// Nested-member facts are never derived here: [`builtin_kind::features`](
    /// crate::builtin_kind::features), the entry point every extract call site routes
    /// through, folds them in afterward off the lock's own declared
    /// `Declarations::nested_members` rows.
    #[must_use]
    pub fn extract(&self, unit: &Unit) -> Features {
        self.extraction.extract(unit)
    }

    /// Overlay a lock row's declared `templates` onto this kind: each row becomes a
    /// [`Template`] — the kind's own declared nesting fact, read back off
    /// the lock. A host's actual embedded members are resolved independently, off
    /// `Declarations::nested_members` by address, so this overlay needs no primitive
    /// of its own to serve them.
    #[must_use]
    pub fn overlay_templates(mut self, templates: &[TemplateRow]) -> Self {
        self.templates = templates.iter().map(template_from_row).collect();
        self
    }

    /// Overlay a lock row's declared `content` onto this kind: when the row declares a
    /// layout, the kind's body shape becomes that [`Layout`] — the same LayoutRow→[`Content`]
    /// lift emit reads by ([`content_from_row`]). A row with no `content` column defers to
    /// the kind's own shape, never blanking a built-in's default, mirroring
    /// [`overlay_templates`](CustomKind::overlay_templates).
    ///
    /// # Errors
    ///
    /// Returns a [`LockRowError`] when a declared region names a primitive outside the
    /// closed vocabulary or omits the column that primitive requires.
    pub fn overlay_content(mut self, content: Option<&LayoutRow>) -> Result<Self, LockRowError> {
        if let Some(layout) = content {
            markdown_layout_format(&self.name, self.format)?;
            self.content = Content::Layout(layout_from_row(layout)?);
        }
        Ok(self)
    }

    /// The kind's **edge-field slot** names — its declared [`relationships`](
    /// CustomKind::relationships) fields, the lock's `assembly` edge facts from this kind
    /// (a custom kind's relationships live only there), plus the framework
    /// [`satisfies`](SATISFIES_EDGE_FIELD) key every kind carries. A layout field
    /// section whose slot is one of these is an edge slot: its entries are addresses,
    /// not a verbatim span.
    ///
    /// # Errors
    ///
    /// Returns a [`LockRowError`] when an `edge` fact omits its `field` column.
    pub fn edge_field_slots(
        &self,
        assembly: &[AssemblyFactRow],
    ) -> Result<BTreeSet<String>, LockRowError> {
        let mut slots = crate::drift::edge_fields_by_kind(assembly)?
            .remove(&self.name)
            .unwrap_or_default();
        slots.extend(self.relationships.iter().map(|edge| edge.field.clone()));
        slots.insert(SATISFIES_EDGE_FIELD.to_string());
        Ok(slots)
    }

    /// The kind's declared frontmatter fields, in declaration order — the `field`
    /// extraction primitives' keys. The generic frontmatter
    /// adapter (`crate::frontmatter`) lifts these
    /// into the leading `[clause.<field>]` tables, before the preserved unknown keys.
    #[must_use]
    pub fn declared_fields(&self) -> Vec<&str> {
        self.extraction
            .primitives()
            .iter()
            .filter_map(|primitive| match primitive {
                Primitive::Field { key } => Some(key.as_str()),
                Primitive::Headings
                | Primitive::Sections
                | Primitive::LineCount
                | Primitive::Placement
                | Primitive::Directives { .. }
                | Primitive::Fenced => None,
            })
            .collect()
    }

    /// The surface subdirectory a member of this kind lands under — the leaf of the
    /// `governs.root` locus (`.claude/skills` → `skills`, `.claude/rules` → `rules`).
    /// The read face's scan root and the emit face's write root share this leaf, so a
    /// built-in kind's surface tree is derived from its declaration, not hardwired.
    /// [`None`] for a nested file kind — its members land under their host's unit, never
    /// under a surface root of their own.
    #[must_use]
    pub fn surface_subdir(&self) -> Option<&str> {
        let root = &self.governs.as_ref()?.root;
        Some(root.rsplit('/').next().unwrap_or(root))
    }

    /// Whether a surface member imported from `source_path` belongs to this kind — its
    /// source filename matches the kind's `governs` glob leaf. The discriminator for two
    /// kinds that **share a surface locus**. A kind at a unique locus
    /// (skill's `SKILL.md`, rule's `*.md`) matches its own members, so the filter is a
    /// no-op there. A member with no readable source name belongs to nothing rather than
    /// mis-dispatching, as does every member of a kind that governs no glob at all.
    #[must_use]
    pub fn owns_source(&self, source_path: &Path) -> bool {
        let (Some(governs), Some(name)) = (
            self.governs.as_ref(),
            source_path.file_name().and_then(|name| name.to_str()),
        ) else {
            return false;
        };
        governs.glob_leaves().any(|leaf| {
            crate::glob::compile_glob(leaf).is_some_and(|matcher| matcher.is_match(name))
        })
    }
}

impl Governs {
    /// A one-template locus — `glob` under `root`, the shape every kind but a
    /// several-template one declares.
    #[must_use]
    pub fn new(root: impl Into<String>, glob: impl Into<String>) -> Self {
        Self {
            root: root.into(),
            globs: vec![glob.into()],
        }
    }

    /// Each template's whole harness-relative pattern ([`locus_pattern`]), in declared
    /// order.
    #[must_use]
    pub fn patterns(&self) -> Vec<String> {
        self.globs
            .iter()
            .map(|glob| locus_pattern(&self.root, glob))
            .collect()
    }

    /// Each template's harness-relative path ([`locus_path`]), in declared order.
    #[must_use]
    pub fn paths(&self) -> Vec<crate::path::HarnessRelativePath> {
        self.globs
            .iter()
            .map(|glob| locus_path(&self.root, glob))
            .collect()
    }

    /// The locus's one template, when it declares exactly one — the shape a locus naming
    /// a single file (a registration kind's manifest, `bundle`'s written member) has.
    /// [`None`] for a several-template locus, which names no one file.
    #[must_use]
    pub fn sole_glob(&self) -> Option<&str> {
        match self.globs.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// The template a document at `file` sits at — the first, in declared order, whose
    /// glob matches `file` beneath `locus_root` (the resolved [`root`](Governs::root)).
    /// A document no template matches answers the first, the one template a
    /// single-template locus has; every reader asking this already holds a governed
    /// document.
    #[must_use]
    pub fn glob_at(&self, locus_root: &Path, file: &Path) -> &str {
        let first = self.globs.first().map_or("", String::as_str);
        let Ok(relative) = file.strip_prefix(locus_root) else {
            return first;
        };
        let relative = crate::path::HarnessRelativePath::from_path(relative).to_string();
        self.globs
            .iter()
            .find(|glob| {
                crate::glob::compile_glob(glob).is_some_and(|matcher| matcher.is_match(&relative))
            })
            .map_or(first, String::as_str)
    }

    /// The template a document at `file` sits at, read against the **fold base** `base` a
    /// reader folds its identity against ([`crate::drift::fold_base`]: the locus root
    /// descended through the template's literal leading segments) — the first template,
    /// in declared order, whose literal descent `base` ends with and whose remainder
    /// matches `file` beneath it. A document no template matches answers the first.
    #[must_use]
    pub fn glob_folded_at(&self, base: &Path, file: &Path) -> &str {
        let first = self.globs.first().map_or("", String::as_str);
        let Ok(relative) = file.strip_prefix(base) else {
            return first;
        };
        let relative = crate::path::HarnessRelativePath::from_path(relative).to_string();
        self.globs
            .iter()
            .find(|glob| {
                let descent = crate::drift::fold_base(Path::new(""), glob);
                let rest = glob
                    .strip_prefix(&format!(
                        "{}/",
                        descent.to_string_lossy().replace('\\', "/")
                    ))
                    .unwrap_or(glob);
                base.ends_with(&descent)
                    && crate::glob::compile_glob(rest)
                        .is_some_and(|matcher| matcher.is_match(&relative))
            })
            .map_or(first, String::as_str)
    }

    /// Each template's file-matching **leaf** — its final `/`-separated segment
    /// (`*/SKILL.md` → `SKILL.md`, `CLAUDE.md` → `CLAUDE.md`). Its one consumer is
    /// [`CustomKind::owns_source`], a **filename** discriminator for two kinds sharing a
    /// surface locus: the leaf is what an imported member's bare source name can be
    /// matched against. It is not a path matcher — a leaf carries none of the locus's
    /// root or its interior segments, so a path question is [`locus_pattern`]'s.
    pub fn glob_leaves(&self) -> impl Iterator<Item = &str> {
        self.globs
            .iter()
            .map(|glob| glob.rsplit('/').next().unwrap_or(glob))
    }
}

/// A kind's member locus as one harness-relative **path** — its `governs` root and glob
/// joined ([`crate::drift::join_locus`], which drops a root-locus kind's `.`) and entered
/// into the harness-relative vocabulary through that type's own door, so the `/` spelling
/// is the type's and not each caller's. The one join-and-spell: every face of "where does
/// this kind's locus sit" composes it, rather than pairing the join with a spelling by
/// hand — [`locus_pattern`] is the same computation read as a glob, and the guard, emit's
/// manifest target and `bundle`'s written member are the same computation read as a file.
///
/// The two faces keep their distinct return types on purpose: a locus spelled as a glob
/// and a locus spelled as a path are two concepts (`main::manifest_path`), and only the
/// path face is a [`crate::path::HarnessRelativePath`].
///
/// A free function over the two columns rather than a [`Governs`] method, for the reason
/// [`locus_pattern`] records.
#[must_use]
pub fn locus_path(root: &str, glob: &str) -> crate::path::HarnessRelativePath {
    crate::path::HarnessRelativePath::from_path(&crate::drift::join_locus(root, glob))
}

/// A kind's member locus as one harness-relative glob **pattern** — [`locus_path`]'s join
/// and spelling read as a glob (`.claude/skills` + `*/SKILL.md` →
/// `.claude/skills/*/SKILL.md`, a root-locus kind's `.` dropped so `memory` reads
/// `**/CLAUDE.md`). The one home for "a kind's locus as a glob": every consumer that asks
/// whether a harness-relative path lies at a locus, or prints that locus to an author,
/// composes it here.
///
/// A free function over the two columns rather than a [`Governs`] method, because one
/// caller (`read`'s kind narration) holds a [`KindFactRow`]'s two `Option<String>` columns
/// and no [`Governs`] at all; the [`Governs`]-holding callers pass
/// `(&governs.root, glob)` per template ([`Governs::patterns`]).
#[must_use]
pub fn locus_pattern(root: &str, glob: &str) -> String {
    locus_path(root, glob).into()
}

/// **Locus membership** — whether `harness_relative`, a `/`-separated harness-relative
/// path, is in the file locus whose whole pattern is `pattern` ([`locus_pattern`]): the
/// template matches it, it is neither one of the locus's `excluded` paths nor beneath
/// one (an excluded directory subtracts every path under it), and no `ceded` pattern — a
/// subkind's locus within this one ([`CustomKind::ceded`]) — matches it. The one home for
/// "is this path in a kind's file locus": discovery, emit's placement, the guard and the
/// coverage advisory all ask it here, so no site can admit a path another refuses.
///
/// A free function over the pattern and the exclusions rather than a [`CustomKind`]
/// method alone, because emit holds a [`KindFactRow`]'s columns and the guard a locus's
/// pattern beside a kind it looks up by name; [`CustomKind::locus_admits`] is the
/// kind-holding spelling. An uncompilable pattern admits nothing.
#[must_use]
pub fn locus_admits(
    pattern: &str,
    excluded: &[String],
    ceded: &[CedeRow],
    harness_relative: &str,
) -> bool {
    let matches = |pattern: &str| {
        crate::glob::compile_glob(pattern).is_some_and(|matcher| matcher.is_match(harness_relative))
    };
    !excluded
        .iter()
        .any(|path| is_at_or_beneath(harness_relative, path))
        && matches(pattern)
        && !ceded.iter().any(|cede| matches(&cede.pattern))
}

/// [`locus_admits`] over a several-template locus: `harness_relative` is in it when any
/// one template's pattern admits it, the exclusions and cedes being the kind's whole.
#[must_use]
pub fn locus_admits_any(
    patterns: &[String],
    excluded: &[String],
    ceded: &[CedeRow],
    harness_relative: &str,
) -> bool {
    patterns
        .iter()
        .any(|pattern| locus_admits(pattern, excluded, ceded, harness_relative))
}

/// The any-depth subtree of a directory-unit host's unit, as a pattern [`locus_admits`]
/// cedes: the host's locus pattern with its entry file's segment spelled `**`
/// (`**/.claude/skills/*/SKILL.md` → `**/.claude/skills/*/**`), so every file under a
/// member's directory, however deep, matches it. `None` for a pattern of one segment,
/// whose unit is the harness root itself — ceding that would cede every path.
#[must_use]
pub fn unit_subtree_pattern(pattern: &str) -> Option<String> {
    let (unit, _entry) = pattern.rsplit_once('/')?;
    Some(format!("{unit}/**"))
}

/// Whether the locus `reach`, a bare any-depth file reach (`**/CLAUDE.md`), yields the
/// documents it shares with `claim`, an any-depth **folder claim** — a `**` then literal
/// folders then one leaf glob (`**/.claude/output-styles/*.md`), the folder searched
/// recursively when a `**` follows them (`**/.claude/rules/**/*.md`). The claim names the folder
/// a document sits in, the reach only its filename, so the claim is the more specific one
/// and holds a document both admit. False unless `claim`'s leaf glob admits `reach`'s
/// filename.
#[must_use]
pub fn yields_to_folder_claim(reach: &str, claim: &str) -> bool {
    let Some(file) = reach.strip_prefix("**/") else {
        return false;
    };
    let Some((folders, leaf)) = claim
        .strip_prefix("**/")
        .and_then(|under| under.rsplit_once('/'))
    else {
        return false;
    };
    let folders = folders.strip_suffix("/**").unwrap_or(folders);
    !file.contains(['/', '*'])
        && !folders.contains('*')
        && crate::glob::compile_glob(leaf).is_some_and(|matcher| matcher.is_match(file))
}

/// Whether the locus `pattern` ([`locus_pattern`], a placement template) is an
/// **any-depth reach** into the host unit subtree `subtree` ([`unit_subtree_pattern`]):
/// it carries a `**` segment, and the literal root above that `**` does not itself lie
/// inside the subtree — so its reach enters the host's unit from outside it
/// (`**/CLAUDE.md`, `docs/**/*.md`). A fixed-depth locus, or one whose root already lies
/// in the host's unit (`domains/*/notes/**/*.md` under `domains/*/**`), claims there
/// deliberately and is never one. Nor is a root the subtree can never lie under
/// (`.claude/rules/**` against `docs/guides/*/**`): two literal segments at one depth
/// differ, so the reach and the unit share no path.
#[must_use]
pub fn reaches_into_at_any_depth(pattern: &str, subtree: &str) -> bool {
    let segments: Vec<&str> = pattern.split('/').collect();
    let Some(any_depth) = segments.iter().position(|segment| *segment == "**") else {
        return false;
    };
    let root = &segments[..any_depth];
    if root.is_empty() {
        return true;
    }
    may_lie_under(root, subtree) && !locus_within(&format!("{}/*", root.join("/")), subtree)
}

/// Whether some path under the literal-rooted directory `root` can lie in `subtree`:
/// segment by segment until the subtree's first `**`, no two literal segments differ.
/// Conservative — a segment carrying `*` on either side is taken to agree.
fn may_lie_under(root: &[&str], subtree: &str) -> bool {
    for (own, theirs) in root.iter().zip(subtree.split('/')) {
        if theirs == "**" {
            return true;
        }
        if !own.contains('*') && !theirs.contains('*') && own != &theirs {
            return false;
        }
    }
    true
}

/// Whether every path the placement template `sub` matches, the template `base` matches
/// too — a subkind's locus lying within its base's. Decided over witnesses: `sub` with each
/// `*` spelled as a fresh token no literal can match and its `**` as zero, one and two fresh
/// components. A base literal that a token meets refuses, a fixed-depth base refuses a
/// varying-depth witness, so over the placement-template grammar the witnesses stand for
/// every path `sub` matches.
#[must_use]
pub fn locus_within(sub: &str, base: &str) -> bool {
    const FRESH: &str = "\u{1}";
    let Some(matcher) = crate::glob::compile_glob(base) else {
        return false;
    };
    let spelled: Vec<String> = sub
        .split('/')
        .map(|segment| {
            if segment == "**" {
                segment.to_string()
            } else {
                segment.replace('*', FRESH)
            }
        })
        .collect();
    let depths: &[usize] = if spelled.iter().any(|segment| segment == "**") {
        &[0, 1, 2]
    } else {
        &[0]
    };
    depths.iter().all(|&depth| {
        let witness: Vec<String> = spelled
            .iter()
            .flat_map(|segment| {
                if segment == "**" {
                    (0..depth).map(|n| format!("{FRESH}{n}")).collect()
                } else {
                    vec![segment.clone()]
                }
            })
            .collect();
        matcher.is_match(witness.join("/"))
    })
}

/// Whether `path` is `excluded` itself or lies beneath it as a directory — whole
/// `/`-separated components only, so `domains/legacy` never subtracts `domains/legacy.md`.
fn is_at_or_beneath(path: &str, excluded: &str) -> bool {
    path.strip_prefix(excluded)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Whether the locus `pattern` ([`locus_pattern`], a placement template) matches some path
/// strictly beneath the directory `dir` — the test that makes a directory exclusion
/// subtract something. The template's literal segments and its one `*` are matched per
/// segment against `dir`'s leading components, each `**` consuming any number of them, so
/// any directory a match can descend through counts.
fn template_reaches_beneath(pattern: &str, dir: &str) -> bool {
    fn reach(segments: &[&str], components: &[&str]) -> bool {
        let Some((component, deeper)) = components.split_first() else {
            return !segments.is_empty();
        };
        let Some((segment, rest)) = segments.split_first() else {
            return false;
        };
        if *segment == "**" {
            return reach(rest, components) || reach(segments, deeper);
        }
        crate::glob::compile_glob(segment).is_some_and(|m| m.is_match(component))
            && reach(rest, deeper)
    }
    let template: Vec<&str> = pattern.split('/').collect();
    let dir: Vec<&str> = dir.split('/').collect();
    reach(&template, &dir)
}

/// The column a non-template `locus_glob` refuses under, spelled to name the rule it
/// broke: literal segments, at most one `*`, an optional leading `**/`, one interior `**`.
pub const PLACEMENT_TEMPLATE_COLUMN: &str = "locus_glob (a placement template: literal segments, at most one `*`, optionally under a leading `**/`, with at most one interior `**` after literal segments)";

/// Surface a `kind`-fact column's label as an out-of-vocabulary [`LockRowError`] when its
/// closed-vocabulary lookup came back empty — the shared reject the label lifts route a
/// present-but-unrecognized value through.
fn kind_vocab<T>(label: &str, column: &'static str, parsed: Option<T>) -> Result<T, LockRowError> {
    parsed.ok_or_else(|| LockRowError::Vocabulary {
        family: "kind".to_string(),
        column: column.to_string(),
        value: label.to_string(),
    })
}

/// Parse a [`KindFactRow::format`] label into its typed [`Format`] — `None` for any
/// label outside the closed vocabulary.
fn format_from_label(label: &str) -> Option<Format> {
    match label {
        "yaml-frontmatter" => Some(Format::YamlFrontmatter),
        "json-document" => Some(Format::JsonDocument),
        "toml-document" => Some(Format::TomlDocument),
        _ => None,
    }
}

/// Split a `<name>(<args>)` wire label into its name and its argument text — the one
/// reader of the lock's call syntax, for every label vocabulary that spells it. `None`
/// for a label carrying no terminated call. The argument text comes back verbatim, so
/// each caller keeps its own vocabulary and its own rule on what arguments are legal.
fn call_label(label: &str) -> Option<(&str, &str)> {
    label.strip_suffix(')')?.split_once('(')
}

/// Parse a [`KindFactRow::unit_shape`] label into its typed [`UnitShape`] — `None`
/// outside the closed vocabulary. `named-field(<field>)` is the third mode's wire form,
/// read through [`call_label`].
pub(crate) fn unit_shape_from_label(label: &str) -> Option<UnitShape> {
    match label {
        "file" => return Some(UnitShape::File),
        "directory" => return Some(UnitShape::Directory),
        "starred-segment" => return Some(UnitShape::StarredSegment),
        "path" => return Some(UnitShape::Path),
        _ => {}
    }
    let (name, field) = call_label(label)?;
    let field = field.to_string();
    match name {
        "named-field" => Some(UnitShape::NamedField { field }),
        "named-field-or-file" => Some(UnitShape::NamedFieldOrFile { field }),
        _ => None,
    }
}

/// Parse a [`KindFactRow::commitment`] label into its typed [`Commitment`] — `None` for
/// any label outside the closed vocabulary. The committed class has no label of its own:
/// it is the absent column, so every shipped kind's row stays byte-identical.
fn commitment_from_label(label: &str) -> Option<Commitment> {
    match label {
        "local" => Some(Commitment::Local),
        _ => None,
    }
}

/// Parse a [`KindFactRow::leniency`] label into its typed [`Leniency`] — `None` for any
/// label outside the closed vocabulary.
fn leniency_from_label(label: &str) -> Option<Leniency> {
    match label {
        "malformed-yaml" => Some(Leniency::MalformedYaml),
        _ => None,
    }
}

/// Whether a declared `at` locus rooted at `root` is **buried under the workspace** —
/// the one home for the `.temper/` locus fence, read by both faces that refuse it: the
/// check-time judge (`crate::admissibility::at_locus_under_workspace_admissibility`) and
/// emit's projection pass (`crate::drift`). Sibling of
/// [`local_locus_fault`](CustomKind::local_locus_fault) and
/// [`registration_locus_fault`](CustomKind::registration_locus_fault): all three guard the
/// locus's own coherence. It sits here beside the row lifts rather than in the `impl`
/// because emit holds a [`KindFactRow`]'s two locus columns, never a whole [`CustomKind`];
/// establishing *that there is* an `at` locus is each caller's own lift, and this decides
/// the rest.
///
/// A member rooted under the workspace would emit and lock but never be discoverable,
/// since discovery fences `.temper/` by design. The one locus spared is a
/// [`Commitment::Local`] one: the fence is a discovery *presumption*, waived for exactly a
/// local-locus kind's own walk (`crate::import`), and emit neither projects nor locks such
/// a member — temper's own `dial` is the shipped case.
///
/// The root test is [`Path::starts_with`], which matches whole components only: it holds
/// for `.temper` itself and for anything genuinely under it, and refuses the `.temperature`
/// near-miss a byte-prefix test would bury.
pub(crate) fn at_locus_is_under_workspace(root: &str, commitment: Option<Commitment>) -> bool {
    if commitment == Some(Commitment::Local) {
        return false;
    }
    Path::new(root).starts_with(crate::WORKSPACE_DIR)
}

/// Lift a [`KindFactRow`]'s `exclude` column: each entry must be a starless literal path
/// the row's own file locus template matches, or a starless directory the template
/// reaches beneath (subtracting every path under it) — a pattern would subtract a set no
/// author can enumerate, and a path off the locus (or a kind with no locus) subtracts
/// nothing. A directory is spelled bare, with no trailing `/`: an empty segment refuses.
///
/// # Errors
///
/// Returns a [`LockRowError`] naming [`EXCLUDE_COLUMN`] and the first entry that is not
/// such a path.
fn excluded_from_row(row: &KindFactRow) -> Result<Vec<String>, LockRowError> {
    let patterns: Vec<String> = row.locus_root.as_ref().map_or_else(Vec::new, |root| {
        row.locus_glob
            .iter()
            .map(|glob| locus_pattern(root, glob))
            .collect()
    });
    for path in &row.exclude {
        let starless = !path.contains(['*', '?', '[', ']', '{', '}', '\\'])
            && !path.split('/').any(str::is_empty);
        // An exclusion is the kind's, subtracting from whichever template governs it.
        let governed = patterns.iter().any(|pattern| {
            crate::glob::compile_glob(pattern).is_some_and(|matcher| matcher.is_match(path))
                || template_reaches_beneath(pattern, path)
        });
        if !(starless && governed) {
            return Err(LockRowError::Vocabulary {
                family: "kind".to_string(),
                column: EXCLUDE_COLUMN.to_string(),
                value: path.clone(),
            });
        }
    }
    Ok(row.exclude.clone())
}

/// Lift a [`KindFactRow`]'s `absence_gate` column into its [`AbsenceGate`]s.
///
/// # Errors
///
/// Returns a [`LockRowError`] when a gate names a template the row's `locus_glob`
/// does not carry, or an `absent` entry that is not a starless relative path
/// ([`ABSENCE_GATE_COLUMN`]).
pub(crate) fn absence_gates_from_row(row: &KindFactRow) -> Result<Vec<AbsenceGate>, LockRowError> {
    row.absence_gate
        .iter()
        .map(|gate: &AbsenceGateRow| {
            let refuse = |value: &str| LockRowError::Vocabulary {
                family: "kind".to_string(),
                column: ABSENCE_GATE_COLUMN.to_string(),
                value: value.to_string(),
            };
            if !row.locus_glob.contains(&gate.template) {
                return Err(refuse(&gate.template));
            }
            if gate.absent.is_empty() {
                return Err(refuse(&gate.template));
            }
            if let Some(bad) = gate.absent.iter().find(|path| {
                path.contains(['*', '?', '[', ']', '{', '}', '\\'])
                    || path.starts_with('/')
                    || path
                        .split('/')
                        .any(|segment| matches!(segment, "" | "." | ".."))
            }) {
                return Err(refuse(bad));
            }
            Ok(AbsenceGate {
                template: gate.template.clone(),
                absent: gate.absent.clone(),
            })
        })
        .collect()
}

/// The column a malformed `absence_gate` entry refuses under, spelled to name the rule
/// it broke.
pub const ABSENCE_GATE_COLUMN: &str =
    "absence_gate (one of the row's own templates, and one or more starless relative paths)";

/// One template's **absence gate**: a document at [`template`](AbsenceGate::template)
/// opens its channels only where none of [`absent`](AbsenceGate::absent) closes it — at
/// launch, any one at the working directory or above; on demand, only its own
/// subdirectory's ([`AbsenceGateScope`]). The gate rides the template, never a channel
/// entry, so the member is the kind's either way and only its reach changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsenceGate {
    /// The gated template, one of the locus's own [`Governs::globs`].
    pub template: String,
    /// The documents, relative to a directory, whose presence closes the gate.
    pub absent: Vec<String>,
}

/// A member's **home** — the directory whose reads load it: its own directory, with a
/// `.claude/` folder — and a `.claude/rules/` tree at any depth, and a skill's
/// `.claude/skills/<name>/` directory — folded into the directory holding it, so
/// `.claude/CLAUDE.md`, `CLAUDE.md`, `.claude/rules/frontend/x.md` and
/// `.claude/skills/deploy/SKILL.md` share the harness root's (the empty path), and
/// `apps/web/.claude/rules/x.md` is homed at `apps/web`.
/// [`None`] for a path with no parent. The one placement reading the
/// [absence gate](CustomKind::absence_gate) scope, the
/// [`OnReadBeneath`](Registration::OnReadBeneath) channel take, and a nested
/// [`PathsListing`](Registration::PathsListing) member's listing.
#[must_use]
pub fn member_home(harness_relative: &str) -> Option<&Path> {
    let parent = Path::new(harness_relative).parent()?;
    let folded = parent.ancestors().find(|dir| {
        dir.file_name()
            .is_some_and(|name| name == crate::builtin_kind::CLAUDE_ROOT)
            && parent.strip_prefix(dir).ok().is_some_and(|rest| {
                let mut components = rest.components().map(|c| c.as_os_str());
                match components.next() {
                    None => true,
                    Some(first) if first == crate::builtin_kind::RULES_DIR => true,
                    // A skill's own directory, never a document loose in `skills/`.
                    Some(first) if first == crate::builtin_kind::SKILLS_DIR => {
                        components.next().is_some()
                    }
                    Some(_) => false,
                }
            })
    });
    match folded {
        Some(claude) => claude.parent(),
        None => Some(parent),
    }
}

/// Which of a template's two **absence gates** a member sits behind — read off its
/// position, never declared: the runtime loads a document homed at the working directory
/// at launch, and one homed in a subdirectory on demand, when a file there is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbsenceGateScope {
    /// Homed at the harness root: shut by any `absent` document there or above.
    Launch,
    /// Homed in a subdirectory: shut only by that subdirectory's own `absent` documents.
    OnDemand,
}

/// A shut absence gate ([`CustomKind::absence_closer`]): which gate shut, and the
/// harness-relative document whose presence shut it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbsenceClosure {
    /// The gate that shut.
    pub scope: AbsenceGateScope,
    /// The document that shut it.
    pub closer: String,
}

impl AbsenceGateScope {
    /// The gate's name as a finding spells it — `launch` or `on-demand`.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            AbsenceGateScope::Launch => "launch",
            AbsenceGateScope::OnDemand => "on-demand",
        }
    }
}

impl AbsenceClosure {
    /// The one sentence every finding about a shut gate speaks: which gate shut, the
    /// document that shut it, and that the harness then loads the member only through an
    /// import — never that it loads it outright.
    #[must_use]
    pub fn reason(&self) -> String {
        let Self { scope, closer } = self;
        match scope {
            AbsenceGateScope::Launch => format!(
                "its launch gate is shut: `{closer}` sits in the working directory, so the harness loads it only through an import"
            ),
            AbsenceGateScope::OnDemand => format!(
                "its on-demand gate is shut: `{closer}` is its own subdirectory's, so the harness loads it only through an import"
            ),
        }
    }
}

/// The assumption every finding about a built-in kind's absence gate names, open or shut.
/// Which instruction files load is a setting the runtime reads only from user,
/// `--settings` and managed settings, never project or local
/// (code.claude.com/docs/en/memory, "Choose which instruction files load", retrieved
/// 2026-11-26), so nothing in the harness says how it is set and the gate is judged at
/// its documented default. A custom kind's gate is its author's own declaration and
/// names no such setting.
pub const DEFAULT_INSTRUCTION_FILES_ASSUMPTION: &str = "judged at the instruction-files setting's documented default, since the runtime reads that setting only from user, `--settings` and managed settings, never the harness";

impl AbsenceClosure {
    /// [`reason`](AbsenceClosure::reason) for a built-in kind's gate: the same sentence,
    /// naming that the gate is judged at the instruction-files setting's documented
    /// default ([`DEFAULT_INSTRUCTION_FILES_ASSUMPTION`]).
    #[must_use]
    pub fn builtin_reason(&self) -> String {
        format!(
            "{} — the gate {DEFAULT_INSTRUCTION_FILES_ASSUMPTION}",
            self.reason()
        )
    }
}

/// The state of a member's absence gate ([`CustomKind::absence_gate`]) — open, so the
/// runtime loads the member through it, or shut by a document's presence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbsenceGateState {
    /// The gate is open: no document that would shut it is present.
    Open(AbsenceGateScope),
    /// The gate is shut, and by which document.
    Shut(AbsenceClosure),
}

/// The column a malformed `exclude` entry refuses under, spelled to name the rule it
/// broke.
pub const EXCLUDE_COLUMN: &str = "exclude (a starless, harness-relative path the kind's file locus template matches, or a directory it reaches beneath)";

/// Lift a [`KindFactRow`]'s declared commitment label into its typed [`Commitment`] —
/// `None` for a kind whose file locus is committed (the absent column).
///
/// # Errors
///
/// Returns a [`LockRowError`] when the label falls outside the closed vocabulary.
pub(crate) fn commitment_from_row(row: &KindFactRow) -> Result<Option<Commitment>, LockRowError> {
    match &row.commitment {
        Some(label) => Ok(Some(kind_vocab(
            label,
            "commitment",
            commitment_from_label(label),
        )?)),
        None => Ok(None),
    }
}

/// Lift a [`KindFactRow`]'s declared format label into its typed [`Format`] — `None` for
/// a kind that declares none. [`content_from_row`]'s peer, for a caller holding a row
/// rather than a whole [`CustomKind`].
///
/// # Errors
///
/// Returns a [`LockRowError`] when the label falls outside the closed vocabulary.
pub(crate) fn format_from_row(row: &KindFactRow) -> Result<Option<Format>, LockRowError> {
    match &row.format {
        Some(label) => Ok(Some(kind_vocab(label, "format", format_from_label(label))?)),
        None => Ok(None),
    }
}

/// Lift a [`KindFactRow`]'s content facts into typed [`Content`]. The `shape` marker wins
/// when present — its sole recognized value is `fields` ([`Content::Fields`], a
/// no-body-slot kind); absent, an absent `content` column is [`Content::File`] (the
/// default every built-in takes) and a present one a [`Layout`] whose region rows lift
/// through [`layout_region_from_row`].
///
/// # Errors
///
/// Returns a [`LockRowError`] when the `shape` marker carries a label outside its closed
/// vocabulary, or a present region names a primitive outside the closed vocabulary or
/// omits the column that primitive requires.
pub(crate) fn content_from_row(row: &KindFactRow) -> Result<Content, LockRowError> {
    if let Some(label) = &row.shape {
        return kind_vocab(label, "shape", content_shape_from_label(label));
    }
    match &row.content {
        None => Ok(Content::File),
        Some(layout) => {
            markdown_layout_format(&row.name, format_from_row(row)?)?;
            Ok(Content::Layout(layout_from_row(layout)?))
        }
    }
}

/// Refuse a layout over a non-markdown format: a layout structures a markdown body's
/// heading tree, so a JSON or TOML document has no body for it to read, and accepting one
/// would silently read the document as frontmatter plus markdown.
///
/// # Errors
///
/// Returns a [`LockRowError::Vocabulary`] on the `format` column, naming the kind, when
/// `format` is a whole-document format.
fn markdown_layout_format(kind: &str, format: Option<Format>) -> Result<(), LockRowError> {
    match format {
        None | Some(Format::YamlFrontmatter) => Ok(()),
        Some(other @ (Format::JsonDocument | Format::TomlDocument)) => {
            Err(LockRowError::Vocabulary {
                family: "kind".to_string(),
                column: format!("format` of layout kind `{kind}"),
                value: other.label().to_string(),
            })
        }
    }
}

/// Lift one [`TemplateRow`] into a typed [`Template`] — the row→value step shared by
/// [`CustomKind::from_kind_fact_row`] and [`CustomKind::overlay_templates`], so both read
/// a declared template by the one lift. Every column is free-form data (a child kind
/// name, a path pattern), so the lift is total: there is no vocabulary to reject against.
fn template_from_row(row: &TemplateRow) -> Template {
    Template {
        kind: row.kind.clone(),
        path: row.path.clone(),
    }
}

/// Lift a [`LayoutRow`]'s region rows into a typed [`Layout`] — the LayoutRow→[`Layout`]
/// step shared by [`content_from_row`]'s layout branch and the relocation overlay
/// ([`CustomKind::overlay_content`]), so both read a declared layout by the one lift.
///
/// # Errors
///
/// Returns a [`LockRowError`] when a region names a primitive outside the closed
/// vocabulary or omits the column that primitive requires.
fn layout_from_row(layout: &LayoutRow) -> Result<Layout, LockRowError> {
    Ok(Layout {
        regions: layout
            .regions
            .iter()
            .map(layout_region_from_row)
            .collect::<Result<Vec<_>, _>>()?,
    })
}

/// Parse a [`KindFactRow::shape`] marker label into its typed [`Content`] — `None` for any
/// label outside the closed vocabulary, whose sole member is `fields`.
fn content_shape_from_label(label: &str) -> Option<Content> {
    match label {
        "fields" => Some(Content::Fields),
        _ => None,
    }
}

/// Lift a [`KindFactRow`]'s optional `collection_address` column into a typed
/// [`CollectionAddress`]: absent for a file-locus kind, present for a registration member
/// whose key path lifts through the closed [`CollectionKeyPath`] vocabulary.
///
/// The row's own `entry_shape` column is the shape — a declared fact the kind carries and
/// emit writes, required like `key_path`. It is never reconstructed from
/// the key path: two kinds keying at one path may declare different shapes, so a key-path
/// mapping here would be a second home for what the provider face already declares.
///
/// # Errors
///
/// Returns a [`LockRowError`] when the recorded `key_path` or `entry_shape` label falls
/// outside its closed vocabulary, or when the row's locus names no single manifest (no
/// `locus_glob`, or a starred one) — the tool-written lock carries only what the SDK
/// could emit, so either is corruption rejected at load.
pub(crate) fn collection_address_from_row(
    row: &KindFactRow,
) -> Result<Option<CollectionAddress>, LockRowError> {
    match &row.collection_address {
        None => Ok(None),
        Some(address) => {
            // A manifest is one file: one starless template, never a family of them.
            match row.locus_glob.as_slice() {
                [] => {
                    return Err(LockRowError::MissingColumn {
                        family: "kind".to_string(),
                        column: "locus_glob".to_string(),
                    });
                }
                [glob] if !glob.contains('*') => {}
                globs => {
                    return Err(LockRowError::Vocabulary {
                        family: "kind".to_string(),
                        column: "locus_glob".to_string(),
                        value: globs.join(", "),
                    });
                }
            }
            let key_path = kind_vocab(
                &address.key_path,
                "collection_address",
                collection_key_path_from_label(&address.key_path),
            )?;
            let entry_shape = kind_vocab(
                &address.entry_shape,
                "collection_address.entry_shape",
                entry_shape_from_label(&address.entry_shape),
            )?;
            Ok(Some(CollectionAddress {
                key_path,
                entry_shape,
            }))
        }
    }
}

/// Parse an entry shape wire label into its typed [`EntryShape`] — the closed vocabulary
/// `object`, `scalar(field)`, or `group-array(member_key;lifted_field1,lifted_field2,...)`.
fn entry_shape_from_label(label: &str) -> Option<EntryShape> {
    if label == "object" {
        return Some(EntryShape::Object);
    }
    let (name, args) = call_label(label)?;
    match name {
        "scalar" => (!args.is_empty()).then(|| EntryShape::Scalar {
            field: args.to_string(),
        }),
        "group-array" => match args.split_once(';') {
            Some((member_key, lifted)) => {
                (!member_key.is_empty()).then(|| EntryShape::GroupArray {
                    member_key: member_key.to_string(),
                    lifted_fields: lifted.split(',').map(str::to_string).collect(),
                })
            }
            None => (!args.is_empty()).then(|| EntryShape::GroupArray {
                member_key: args.to_string(),
                lifted_fields: Vec::new(),
            }),
        },
        _ => None,
    }
}

/// Parse a [`CollectionAddressRow::key_path`](crate::drift::CollectionAddressRow::key_path)
/// label into its typed [`CollectionKeyPath`] — `None` for any label outside the closed
/// vocabulary (`hooks.<Event>`, `mcpServers.*`, `enabledPlugins.*`,
/// `extraKnownMarketplaces.*`).
fn collection_key_path_from_label(label: &str) -> Option<CollectionKeyPath> {
    match label {
        "hooks.<Event>" => Some(CollectionKeyPath::HooksEvent),
        "mcpServers.*" => Some(CollectionKeyPath::McpServers),
        "enabledPlugins.*" => Some(CollectionKeyPath::EnabledPlugins),
        "extraKnownMarketplaces.*" => Some(CollectionKeyPath::ExtraKnownMarketplaces),
        _ => None,
    }
}

/// Lift one [`LayoutRegionRow`](crate::drift::LayoutRegionRow) into a typed
/// [`LayoutRegion`].
///
/// # Errors
///
/// Returns a [`LockRowError`] when the `region` discriminator is outside the closed
/// three-primitive vocabulary, or the row omits the column that primitive requires (a
/// `field` with no `slot`, a `collection` with no `member_kind`).
fn layout_region_from_row(
    row: &crate::drift::LayoutRegionRow,
) -> Result<LayoutRegion, LockRowError> {
    match row.region.as_str() {
        "prose" => Ok(LayoutRegion::Prose {
            import: row.import.clone(),
        }),
        "field" => {
            let slot = row
                .slot
                .clone()
                .ok_or_else(|| LockRowError::MissingColumn {
                    family: "kind".to_string(),
                    column: "slot".to_string(),
                })?;
            Ok(LayoutRegion::Field { slot })
        }
        "collection" => {
            let member_kind =
                row.member_kind
                    .clone()
                    .ok_or_else(|| LockRowError::MissingColumn {
                        family: "kind".to_string(),
                        column: "member_kind".to_string(),
                    })?;
            Ok(LayoutRegion::Collection {
                member_kind,
                key: row.key.clone(),
            })
        }
        other => Err(LockRowError::Vocabulary {
            family: "kind".to_string(),
            column: "content".to_string(),
            value: other.to_string(),
        }),
    }
}

/// Parse one [`KindFactRow::registration`] wire label into its typed [`Registration`]
/// channel — the closed vocabulary's compact wire form (a bare name for the field-less
/// variants, or a [`call_label`] call for the six field-carrying ones). `None` for a bare
/// unrecognized name or a malformed `(field)` suffix. The row carries one label per
/// declared channel; the caller folds each label of the set through this.
fn registration_from_label(label: &str) -> Option<Registration> {
    match label {
        "always" => return Some(Registration::Always),
        "on-read-beneath" => return Some(Registration::OnReadBeneath),
        "user-invoked" => return Some(Registration::UserInvoked),
        "connection" => return Some(Registration::Connection),
        "registry" => return Some(Registration::Registry),
        _ => {}
    }
    let (name, field) = call_label(label)?;
    let field = field.to_string();
    match name {
        "description-trigger" => Some(Registration::DescriptionTrigger { field }),
        "enablement" => Some(Registration::Enablement { field }),
        "paths-match" => Some(Registration::PathsMatch { field }),
        "paths-listing" => Some(Registration::PathsListing { field }),
        "event" => Some(Registration::Event { field }),
        "selected" => Some(Registration::Selected { field }),
        _ => None,
    }
}

/// A custom kind's composed extractor: an ordered set of deterministic
/// [`Primitive`]s over the closed algebra. Run over a [`Unit`] with
/// [`Extraction::extract`] it yields the [`Features`] a contract validates —
/// re-running over the same unit is byte-identical, because every primitive is a
/// pure function of the surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Extraction {
    /// The composed primitives, in declaration order. An empty set is a valid
    /// (vacuous) extractor — it yields only the intrinsic `id`, everything else
    /// at its default (no fields, zero lines, no headings, no placement).
    primitives: Vec<Primitive>,
}

/// A single extraction primitive from the closed vocabulary. Each names a locus
/// on the surface and the feature it yields — every one *deterministically
/// extractable*, so a clause over its feature is a true positive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Primitive {
    /// `field` — retain the frontmatter value at `key` as the named field feature,
    /// exactly as parsed. An absent key ⇒ the feature is not yielded — absent, never
    /// errored — mirroring how a skill's optional `version` is omitted when unset.
    ///
    /// Retention, never traversal: the value keeps its nesting whole, and reaching into
    /// it is the *clause*'s to spell — a `field` addressing path walks an object and
    /// grains over an array's elements (`crate::address`). One home for path walking, and
    /// it is the one the RFC engine backs.
    Field {
        /// The frontmatter key read, and the name the feature is keyed by.
        key: String,
    },
    /// `headings` — the body's ATX headings, in document order
    /// (`Features::headings`).
    Headings,
    /// `sections` — the body's ATX sections (each heading + the body span beneath
    /// it), in document order (`Features::sections`) — the `## Decision`-block
    /// feature a `section-contains` clause decides over.
    Sections,
    /// `line_count` — the body's line count (`Features::body_lines`).
    LineCount,
    /// `placement` — the name of the directory the unit sits under
    /// (`Features::source_dir`) — file placement.
    Placement,
    /// `directives` — the body's format-executed directive occurrences for the
    /// named [`syntax`](DirectiveSyntax), folded into `Features::directives` in
    /// document order. Unlike the mining the `references` retirement bans, a directive
    /// is grammar the format authority documents as *executed*, so its occurrences are
    /// observed structure, not typography.
    Directives {
        /// The directive syntax extracted — the closed per-syntax vocabulary, sole
        /// member `at-import`.
        syntax: DirectiveSyntax,
    },
    /// `fenced` — the body's fenced code blocks (`Features::fenced_blocks`), in
    /// document order, each block's info string paired with its interior content.
    /// Markdown structure, deterministically extractable like
    /// `headings`/`sections`: the same fence boundaries, surfaced whole. Its first
    /// consumer is the member fence — fenced extraction composed with a TOML parse;
    /// this primitive yields the raw blocks only.
    Fenced,
}

/// A directive's format-executed body syntax — the closed per-syntax vocabulary the
/// [`Directives`](Primitive::Directives) primitive ranges over.
/// The
/// sole harvested member is [`AtImport`](DirectiveSyntax::AtImport); any other value
/// is a load error, the closed-vocabulary guard the primitive discriminator carries
/// applied to the per-syntax face.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DirectiveSyntax {
    /// `at-import` — an `@path/to/file` occurrence imports the target file into
    /// context (documented for Claude Code memory files, resolved relative to the
    /// importing file, absolute allowed; code.claude.com/docs/en/memory, retrieved
    /// 2026-07-02).
    AtImport,
}

impl DirectiveSyntax {
    /// This syntax's occurrences in `body`, in document order — the raw target strings
    /// the classing resolves. The **one** dispatch from a syntax to its reader, shared by
    /// the [`Directives`](Primitive::Directives) primitive below and by the directive
    /// traversal's read of a body an import *reaches*
    /// ([`crate::compose::directive_members_from_resolved`]): the declaring kind and the
    /// file its import reaches are read by the same grammar, never by two that could
    /// drift.
    pub(crate) fn occurrences(self, body: &str) -> Vec<String> {
        match self {
            DirectiveSyntax::AtImport => extract::body_at_imports(body),
        }
    }
}

impl Primitive {
    /// This primitive's TOML `primitive` discriminator — the key it is parsed
    /// from, reused as the vocabulary name a diagnostic reports.
    #[must_use]
    pub fn key(&self) -> &'static str {
        match self {
            Primitive::Field { .. } => "field",
            Primitive::Headings => "headings",
            Primitive::Sections => "sections",
            Primitive::LineCount => "line_count",
            Primitive::Placement => "placement",
            Primitive::Directives { .. } => "directives",
            Primitive::Fenced => "fenced",
        }
    }

    /// Apply this primitive to `unit`, folding its one feature into `features`.
    /// Deterministic and side-effect-free over the surface, so the composed
    /// extractor is too.
    fn apply(&self, unit: &Unit, features: &mut Features) {
        match self {
            Primitive::Field { key } => {
                if let Some(value) = unit.frontmatter.get(key) {
                    features.fields.insert(key.clone(), value.clone());
                }
            }
            Primitive::Headings => features.headings = extract::body_headings(&unit.body),
            Primitive::Sections => features.sections = extract::body_sections(&unit.body),
            Primitive::LineCount => features.body_lines = extract::body_line_count(&unit.body),
            Primitive::Placement => {
                features.source_dir = extract::source_dir_name(&unit.source_path)
            }
            Primitive::Directives { syntax } => {
                features.directives = syntax.occurrences(&unit.body)
            }
            Primitive::Fenced => features.fenced_blocks = extract::body_fenced_blocks(&unit.body),
        }
    }
}

/// A raw markdown unit the composed extractor reads: the intrinsic identity plus
/// the three surface loci the primitives range over (parsed frontmatter, the
/// byte-faithful body, the source placement). Frontmatter is *already parsed* —
/// splitting it is the surface tier's job and varies per harness format
/// (`crate::frontmatter` vs a frontmatter-less spec), so this composer takes the
/// values rather than re-parse. A spec supplies an empty `frontmatter`.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    /// The artifact id used in diagnostics and as `Features::id` (a file stem, a
    /// skill's `name`). Intrinsic to the unit, never a composed primitive.
    pub id: String,
    /// The parsed frontmatter values by key — the `field` primitive's locus.
    /// Empty for a frontmatter-less kind.
    pub frontmatter: BTreeMap<String, JsonValue>,
    /// The byte-faithful markdown body (frontmatter stripped) — the locus for
    /// `headings`, `sections`, and `line_count`.
    pub body: String,
    /// The source path the unit was read from — the `placement` locus.
    pub source_path: PathBuf,
    /// The requirements this unit opts into filling — the authored
    /// `[satisfies.<requirement>]` header modules. A
    /// representation edge the coverage check resolves, not a composed feature:
    /// intrinsic to the surface, threaded through unchanged so a custom-kind member
    /// joins coverage exactly as a skill/rule does. Empty
    /// when the member authors none.
    pub satisfies: Vec<String>,
    /// The same `[satisfies.<requirement>]` opt-ins **with their authored rationale**
    /// — the whole [`Satisfies`](crate::document::Satisfies) clause,
    /// not just the name coverage reads. The read family (`why`/`requirements`) narrates
    /// the *why* a custom member fills a requirement, so it
    /// needs the rationale the decidable [`satisfies`](Unit::satisfies) name-vec drops.
    /// Empty when the member authors none.
    pub satisfies_clauses: Vec<crate::document::Satisfies>,
    /// Whether the kind's leniency forgave this unit's frontmatter as unparseable YAML:
    /// it loads with no fields set, so its field clauses judge nothing true of it.
    pub forgiven: bool,
}

impl Extraction {
    /// Compose an extractor directly from its ordered [`Primitive`]s — the
    /// constructor a kind's declared definition supplies (`crate::builtin_kind`, a
    /// future SDK-authored custom kind). There is no `[[extraction]]` file grammar
    /// to parse it from; an empty vec is the valid
    /// vacuous extractor.
    #[must_use]
    pub fn new(primitives: Vec<Primitive>) -> Self {
        Self { primitives }
    }

    /// The composed primitives, in declaration order.
    #[must_use]
    pub fn primitives(&self) -> &[Primitive] {
        &self.primitives
    }

    /// The [`DirectiveSyntax`] this extractor composes a
    /// [`Directives`](Primitive::Directives) primitive for, [`None`] where it composes
    /// none — the **declaring-kind** test the directive traversal seeds at
    /// ([`crate::graph::classify_directives`]). One narrow predicate rather than a
    /// second consumer reading [`primitives`](Self::primitives) and re-deciding: the
    /// traversal asks one question, and the answer *names the syntax* so the seed's own
    /// grammar is what travels an import, never a hardwired `at-import`.
    #[must_use]
    pub fn directive_syntax(&self) -> Option<DirectiveSyntax> {
        self.primitives
            .iter()
            .find_map(|primitive| match primitive {
                Primitive::Directives { syntax } => Some(*syntax),
                Primitive::Field { .. }
                | Primitive::Headings
                | Primitive::Sections
                | Primitive::LineCount
                | Primitive::Placement
                | Primitive::Fenced => None,
            })
    }

    /// Run the composed extractor over a raw markdown `unit`, folding each
    /// primitive's one feature into a [`Features`]. The intrinsic `id` is always
    /// set; every other feature stays at its default until a primitive yields it.
    /// A pure function of the surface — re-running over the same unit is
    /// byte-identical, which is what makes the feature a sound gate input.
    #[must_use]
    pub fn extract(&self, unit: &Unit) -> Features {
        let mut features = Features {
            id: unit.id.clone(),
            fields: BTreeMap::new(),
            body_lines: 0,
            // Render-side extent is intrinsic to every unit, never gated behind the
            // `line_count` primitive — an `extent` clause is node-scope and decides over
            // any kind's members. The body a file member carries is read off its
            // committed projection, so its size is the rendered extent directly.
            rendered_lines: Some(extract::body_line_count(&unit.body)),
            rendered_chars: Some(unit.body.chars().count()),
            headings: Vec::new(),
            sections: Vec::new(),
            source_dir: None,
            directives: Vec::new(),
            fenced_blocks: Vec::new(),
            // Nested members are folded by [`CustomKind::extract`] after the primitives
            // run — a typed layer over `fenced_blocks`, needing the kind's declared
            // template set the primitive-only `Extraction` does not hold. Empty here on
            // purpose.
            nested_members: Vec::new(),
            // `satisfies` is a surface edge threaded through unchanged, not a
            // composed primitive, so a custom-kind member joins coverage exactly as
            // a built-in kind's does.
            satisfies: unit.satisfies.clone(),
            // A unit's own format is the file format the extraction just read it
            // back through, so nothing here observed a placement. The fact belongs to
            // an embedded value, whose format `emit` rendered ([`crate::main`]).
            edge_placements: None,
        };
        for primitive in &self.primitives {
            primitive.apply(unit, &mut features);
        }
        features
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extract::{FeatureValue, ValueType};
    use crate::test_support;

    #[test]
    fn an_any_depth_reach_rooted_where_the_unit_cannot_lie_reaches_nothing() {
        assert!(reaches_into_at_any_depth(
            "**/CLAUDE.md",
            "docs/guides/*/**"
        ));
        assert!(reaches_into_at_any_depth(
            "docs/**/*.md",
            "docs/guides/*/**"
        ));
        assert!(reaches_into_at_any_depth(
            ".claude/rules/**/*.md",
            "**/.claude/skills/*/**"
        ));
        assert!(!reaches_into_at_any_depth(
            ".claude/rules/**/*.md",
            "docs/guides/*/**"
        ));
        assert!(!reaches_into_at_any_depth(
            "domains/*/notes/**/*.md",
            "domains/*/**"
        ));
    }

    #[test]
    fn a_locus_lies_within_another_only_when_every_path_it_matches_the_other_does() {
        for (sub, base) in [
            (".claude/rules/decisions/*.md", ".claude/rules/**/*.md"),
            (".claude/rules/**/*.md", ".claude/rules/**/*.md"),
            (".claude/rules/adr-*.md", ".claude/rules/*.md"),
            (".claude/rules/decisions/**/*.md", ".claude/rules/**/*.md"),
        ] {
            assert!(locus_within(sub, base), "`{sub}` lies within `{base}`");
        }
        for (sub, base) in [
            ("docs/decisions/*.md", ".claude/rules/**/*.md"),
            (".claude/rules/**/*.md", ".claude/rules/*.md"),
            (".claude/rules/*.md", ".claude/rules/adr-*.md"),
            (".claude/rules/*.txt", ".claude/rules/**/*.md"),
            ("**/CLAUDE.md", ".claude/**/CLAUDE.md"),
        ] {
            assert!(!locus_within(sub, base), "`{sub}` lies outside `{base}`");
        }
    }

    #[test]
    fn the_locus_path_drops_a_root_dot_and_spells_the_join_with_slashes() {
        // The path face of the one join-and-spell, at the two edges the three former
        // hand-pairings each had to get right on their own: a root-locus kind's `.` is
        // dropped rather than spelled `./`, and the join boundary is `/` on every host
        // (the type's own door canonicalizes, so a Windows `Path::join` cannot fork it).
        assert_eq!(&*locus_path(".", "**/CLAUDE.md"), "**/CLAUDE.md");
        assert_eq!(
            &*locus_path(".claude-plugin", "plugin.json"),
            ".claude-plugin/plugin.json"
        );
        assert_eq!(
            &*locus_path(".claude/skills", "*/SKILL.md"),
            ".claude/skills/*/SKILL.md"
        );
    }

    #[test]
    fn the_locus_pattern_is_the_locus_path_read_as_a_glob() {
        // What makes one join honest: the two faces agree byte-for-byte over the same
        // pair, so a consumer's choice of face is a choice of type, never of spelling.
        for (root, glob) in [
            (".", "**/CLAUDE.md"),
            (".claude-plugin", "plugin.json"),
            (".claude/skills", "*/SKILL.md"),
        ] {
            assert_eq!(locus_pattern(root, glob), *locus_path(root, glob));
        }
    }

    #[test]
    fn the_workspace_locus_fence_matches_whole_components_and_spares_a_local_class() {
        // The fence the check judge and emit now share, at its three edges: the workspace
        // root itself and anything genuinely under it are buried; a sibling whose name
        // merely starts with the same bytes is not; and a `local` class is spared
        // wherever it roots, which is the divergence the fold closed.
        assert!(at_locus_is_under_workspace(crate::WORKSPACE_DIR, None));
        assert!(at_locus_is_under_workspace(".temper/notes", None));
        assert!(!at_locus_is_under_workspace(".temperature", None));
        assert!(!at_locus_is_under_workspace(".claude/skills", None));
        assert!(!at_locus_is_under_workspace(
            ".temper/notes",
            Some(Commitment::Local)
        ));
    }

    #[test]
    fn enabled_plugins_splits_the_marketplace_half_off_its_composite_key() {
        // The marketplace half of `<plugin>@<marketplace>` surfaces as the `marketplace`
        // edge field; the other collection key paths carry a whole identity with no edge
        // half, and a key with no non-empty marketplace segment names none.
        assert_eq!(
            CollectionKeyPath::EnabledPlugins.identity_edge("formatter@acme"),
            Some((MARKETPLACE_FIELD, "acme".to_string()))
        );
        assert_eq!(
            CollectionKeyPath::EnabledPlugins.identity_edge("no-at-sign"),
            None
        );
        assert_eq!(
            CollectionKeyPath::EnabledPlugins.identity_edge("formatter@"),
            None
        );
        assert_eq!(
            CollectionKeyPath::ExtraKnownMarketplaces.identity_edge("acme@x"),
            None
        );
        assert_eq!(CollectionKeyPath::HooksEvent.identity_edge("a@b"), None);
    }

    #[test]
    fn every_call_syntax_vocabulary_decodes_through_the_one_split() {
        let field = |name: &str| name.to_string();

        assert_eq!(
            unit_shape_from_label("named-field(name)"),
            Some(UnitShape::NamedField {
                field: field("name")
            })
        );
        assert_eq!(
            unit_shape_from_label("named-field-or-file(name)"),
            Some(UnitShape::NamedFieldOrFile {
                field: field("name")
            })
        );
        assert_eq!(
            registration_from_label("description-trigger(description)"),
            Some(Registration::DescriptionTrigger {
                field: field("description")
            })
        );
        assert_eq!(
            registration_from_label("enablement(enabled)"),
            Some(Registration::Enablement {
                field: field("enabled")
            })
        );
        assert_eq!(
            registration_from_label("paths-listing(paths)"),
            Some(Registration::PathsListing {
                field: field("paths")
            })
        );
        assert_eq!(
            registration_from_label("on-read-beneath"),
            Some(Registration::OnReadBeneath)
        );
        assert_eq!(
            registration_from_label("selected(outputStyle)"),
            Some(Registration::Selected {
                field: field("outputStyle")
            })
        );
        assert_eq!(
            registration_from_label("paths-match(paths)"),
            Some(Registration::PathsMatch {
                field: field("paths")
            })
        );
        assert_eq!(
            registration_from_label("event(event)"),
            Some(Registration::Event {
                field: field("event")
            })
        );
        assert_eq!(
            entry_shape_from_label("scalar(enabled)"),
            Some(EntryShape::Scalar {
                field: field("enabled")
            })
        );
        assert_eq!(
            entry_shape_from_label("group-array(hooks;matcher)"),
            Some(EntryShape::GroupArray {
                member_key: field("hooks"),
                lifted_fields: vec![field("matcher")],
            })
        );

        // A name that spells a call carries no meaning bare, an unterminated call is not
        // a call, an empty argument is rejected where the vocabulary demands one, and the
        // split alone never admits a name from outside the vocabulary it decodes.
        assert_eq!(unit_shape_from_label("named-field"), None);
        assert_eq!(entry_shape_from_label("scalar"), None);
        assert_eq!(entry_shape_from_label("scalar(a"), None);
        assert_eq!(entry_shape_from_label("scalar()"), None);
        assert_eq!(entry_shape_from_label("group-array()"), None);
        assert_eq!(entry_shape_from_label("object(x)"), None);
    }

    #[test]
    fn wire_label_round_trips_through_collection_key_path_from_label() {
        let variants = vec![
            CollectionKeyPath::HooksEvent,
            CollectionKeyPath::McpServers,
            CollectionKeyPath::EnabledPlugins,
            CollectionKeyPath::ExtraKnownMarketplaces,
        ];
        for variant in variants {
            let label = variant.wire_label();
            let decoded = collection_key_path_from_label(label);
            assert_eq!(
                decoded,
                Some(variant),
                "wire_label round-trip failed for {variant:?}"
            );
        }
    }

    /// The composed `spec`-shaped extractor the worked example needs:
    /// line count, ATX headings, and file placement —
    /// markdown structure only, no body-mined references (the `references`
    /// primitive is retired; the corpus's edges are declared in member headers).
    fn spec_extraction() -> Extraction {
        Extraction::new(vec![
            Primitive::LineCount,
            Primitive::Headings,
            Primitive::Placement,
        ])
    }

    /// A raw spec-shaped unit: no frontmatter, a body carrying two headings and a
    /// filename inside a fenced block (which heading/line-count extraction skips).
    fn spec_unit() -> Unit {
        let body = "# Kinds\n\
\n\
## The extraction algebra\n\
\n\
Composed like `15-kinds.md` over `10-contracts.md`.\n\
\n\
```text\n\
`inside-a-fence.md` is illustration, not a heading\n\
```\n";
        Unit {
            forgiven: false,
            id: "15-kinds".to_string(),
            frontmatter: BTreeMap::new(),
            body: body.to_string(),
            source_path: PathBuf::from("specs/architecture/15-kinds.md"),
            satisfies: Vec::new(),
            satisfies_clauses: Vec::new(),
        }
    }

    #[test]
    fn composes_and_extracts_a_raw_unit_into_features() {
        let extraction = spec_extraction();
        let features = extraction.extract(&spec_unit());

        // The intrinsic id is always the unit id.
        assert_eq!(features.id, "15-kinds");

        // `line_count` — the whole body, counted the same way a spec projector does.
        assert_eq!(features.body_lines, 9);

        // `headings` — ATX headings in order (the fenced content is not a heading).
        assert_eq!(
            features.headings,
            vec!["Kinds".to_string(), "The extraction algebra".to_string()]
        );

        // `placement` — the folder the unit sits under (the class directory).
        assert_eq!(features.source_dir.as_deref(), Some("architecture"));

        // A frontmatter-less kind composes no `field`, and body-mined references are
        // retired — nothing lands in `fields`.
        assert!(features.fields.is_empty());
    }

    #[test]
    fn re_running_the_extractor_is_byte_identical() {
        let extraction = spec_extraction();
        let unit = spec_unit();

        // Extraction is a pure function of the surface — the soundness boundary:
        // the same unit yields the same features every run.
        let first = extraction.extract(&unit);
        let second = extraction.extract(&unit);
        assert_eq!(first, second);
    }

    #[test]
    fn a_field_primitive_projects_frontmatter_kind_preserving() {
        let extraction = Extraction::new(vec![
            Primitive::Field {
                key: "name".to_string(),
            },
            Primitive::Field {
                key: "priority".to_string(),
            },
        ]);

        let mut frontmatter = BTreeMap::new();
        frontmatter.insert("name".to_string(), JsonValue::String("demo".to_string()));
        frontmatter.insert("priority".to_string(), JsonValue::from(7));
        let unit = Unit {
            forgiven: false,
            id: "demo".to_string(),
            frontmatter,
            body: "# Demo\n".to_string(),
            source_path: PathBuf::from("skills/demo/SKILL.md"),
            satisfies: Vec::new(),
            satisfies_clauses: Vec::new(),
        };

        let features = extraction.extract(&unit);

        // The frontmatter value is projected through the shared kind-preserving
        // projector: a string stays `string`, an integer keeps `integer`.
        assert_eq!(
            features.field("name"),
            Some(FeatureValue::scalar(ValueType::String, "demo"))
        );
        assert_eq!(
            features.field("priority").map(|value| value.kind()),
            Some(ValueType::Integer)
        );
        // The body loci are untouched — this extractor composes only `field`.
        assert_eq!(features.body_lines, 0);
        assert!(features.headings.is_empty());
    }

    #[test]
    fn a_fenced_primitive_parses_and_folds_block_interiors_into_features() {
        // `fenced` is a closed-vocab, parameterless primitive — it parses into
        // `Primitive::Fenced` and folds the body's fenced blocks into `fenced_blocks`,
        // each interior paired with its info string, surrounding prose skipped.
        let extraction = Extraction::new(vec![Primitive::Fenced]);
        assert_eq!(extraction.primitives(), &[Primitive::Fenced]);

        let body = "# Doc\n\nprose\n\n```toml member.manifest\nname = \"x\"\n```\n";
        let unit = Unit {
            forgiven: false,
            id: "doc".to_string(),
            frontmatter: BTreeMap::new(),
            body: body.to_string(),
            source_path: PathBuf::from("specs/architecture/15-kinds.md"),
            satisfies: Vec::new(),
            satisfies_clauses: Vec::new(),
        };
        let features = extraction.extract(&unit);
        assert_eq!(features.fenced_blocks.len(), 1);
        assert_eq!(features.fenced_blocks[0].info, "toml member.manifest");
        assert_eq!(features.fenced_blocks[0].content, "name = \"x\"");
        // This extractor composes only `fenced` — every other locus stays at its
        // default (no headings extracted, no fields), the vacuous-composition floor.
        assert!(features.headings.is_empty());
        assert!(features.fields.is_empty());
    }

    #[test]
    fn a_field_absent_from_the_unit_is_not_yielded() {
        let extraction = Extraction::new(vec![Primitive::Field {
            key: "license".to_string(),
        }]);
        let unit = Unit {
            forgiven: false,
            id: "demo".to_string(),
            frontmatter: BTreeMap::new(),
            body: String::new(),
            source_path: PathBuf::from("skills/demo/SKILL.md"),
            satisfies: Vec::new(),
            satisfies_clauses: Vec::new(),
        };
        // A key the unit does not carry yields no feature — never a phantom entry.
        assert!(extraction.extract(&unit).field("license").is_none());
    }

    #[test]
    fn an_empty_declaration_is_a_vacuous_extractor() {
        let extraction = Extraction::new(Vec::new());
        assert!(extraction.primitives().is_empty());

        let unit = spec_unit();
        let features = extraction.extract(&unit);
        // Only the intrinsic id; every composed feature stays at its default.
        assert_eq!(features.id, "15-kinds");
        assert_eq!(features.body_lines, 0);
        assert!(features.headings.is_empty());
        assert!(features.source_dir.is_none());
        assert!(features.fields.is_empty());
    }

    /// A bare `spec` [`KindFactRow`] with every optional fact absent — the base the
    /// `from_kind_fact_row` content tests override the one column they exercise onto.
    fn spec_row() -> KindFactRow {
        KindFactRow {
            locus_root: Some("specs".to_string()),
            locus_glob: vec!["*.md".to_string()],
            ..test_support::kind_fact_row("spec")
        }
    }

    /// A bare `spec` kind — the shape a built-in or SDK-authored custom kind
    /// constructs ([`CustomKind::new`]), no file format involved.
    fn spec_kind() -> CustomKind {
        CustomKind::new(
            "spec",
            Governs {
                root: "specs".to_string(),
                globs: vec!["*.md".to_string()],
            },
            Extraction::new(Vec::new()),
        )
    }

    #[test]
    fn new_constructs_a_kind_with_every_optional_fact_absent() {
        // The constructor's defaults — nothing invented until the caller sets it.
        let kind = spec_kind();
        assert_eq!(kind.format, None);
        assert_eq!(kind.unit_shape, None);
        assert!(kind.registration.is_empty());
        assert!(kind.relationships.is_empty());
        assert!(kind.templates.is_empty());
        assert_eq!(kind.content, Content::File);
    }

    /// A memory-shaped row: two templates, the second behind an absence gate.
    fn gated_memory_row(template: &str, absent: &[&str]) -> KindFactRow {
        KindFactRow {
            name: "memo".to_string(),
            locus_root: Some(".".to_string()),
            locus_glob: vec!["**/CLAUDE.md".to_string(), "**/AGENTS.md".to_string()],
            absence_gate: vec![AbsenceGateRow {
                template: template.to_string(),
                absent: absent.iter().map(ToString::to_string).collect(),
            }],
            ..spec_row()
        }
    }

    #[test]
    fn an_absence_gate_shuts_at_launch_on_the_root_and_on_demand_only_on_its_own_subdirectory() {
        let kind = CustomKind::from_kind_fact_row(&gated_memory_row(
            "**/AGENTS.md",
            &["CLAUDE.md", ".claude/CLAUDE.md"],
        ))
        .unwrap();
        let on_disk = |files: &'static [&'static str]| move |path: &str| files.contains(&path);
        let shut = |scope, closer: &str| {
            Some(AbsenceClosure {
                scope,
                closer: closer.to_string(),
            })
        };

        assert_eq!(
            kind.absence_closer("AGENTS.md", on_disk(&[".claude/CLAUDE.md"])),
            shut(AbsenceGateScope::Launch, ".claude/CLAUDE.md")
        );
        assert_eq!(
            kind.absence_closer(".claude/AGENTS.md", on_disk(&["CLAUDE.md"])),
            shut(AbsenceGateScope::Launch, "CLAUDE.md"),
            "a `.claude/` folder is homed at the directory holding it"
        );
        assert_eq!(
            kind.absence_closer("apps/web/AGENTS.md", on_disk(&["apps/web/CLAUDE.md"])),
            shut(AbsenceGateScope::OnDemand, "apps/web/CLAUDE.md")
        );
        assert_eq!(
            kind.absence_closer(
                "apps/web/.claude/AGENTS.md",
                on_disk(&["apps/web/.claude/CLAUDE.md"])
            ),
            shut(AbsenceGateScope::OnDemand, "apps/web/.claude/CLAUDE.md")
        );
        assert_eq!(
            kind.absence_closer(
                "apps/web/AGENTS.md",
                on_disk(&["CLAUDE.md", "apps/CLAUDE.md"])
            ),
            None,
            "a subdirectory's gate never shuts on a CLAUDE.md above it"
        );
        assert_eq!(
            kind.absence_closer("AGENTS.md", on_disk(&["apps/CLAUDE.md"])),
            None,
            "a CLAUDE.md below the document never shadows it"
        );
        assert_eq!(
            kind.absence_closer("CLAUDE.md", on_disk(&["CLAUDE.md"])),
            None,
            "an ungated template's document has no gate to close"
        );
    }

    #[test]
    fn an_absence_gate_on_a_foreign_template_or_a_glob_path_refuses_at_lift() {
        for row in [
            gated_memory_row("**/README.md", &["CLAUDE.md"]),
            gated_memory_row("**/AGENTS.md", &["*.md"]),
            gated_memory_row("**/AGENTS.md", &["../CLAUDE.md"]),
            gated_memory_row("**/AGENTS.md", &[]),
        ] {
            assert!(
                matches!(
                    CustomKind::from_kind_fact_row(&row),
                    Err(LockRowError::Vocabulary { ref column, .. }) if column == ABSENCE_GATE_COLUMN
                ),
                "{:?} must refuse",
                row.absence_gate
            );
        }
    }

    #[test]
    fn from_kind_fact_row_lifts_every_declared_fact() {
        let row = KindFactRow {
            format: Some("yaml-frontmatter".to_string()),
            unit_shape: Some("directory".to_string()),
            registration: vec!["description-trigger(description)".to_string()],
            ..spec_row()
        };
        let kind = CustomKind::from_kind_fact_row(&row).unwrap();

        assert_eq!(kind.name, "spec");
        assert_eq!(
            kind.governs,
            Some(Governs {
                root: "specs".to_string(),
                globs: vec!["*.md".to_string()],
            })
        );
        assert_eq!(kind.format, Some(Format::YamlFrontmatter));
        assert_eq!(kind.unit_shape, Some(UnitShape::Directory));
        assert_eq!(
            kind.registration,
            vec![Registration::DescriptionTrigger {
                field: "description".to_string()
            }]
        );
        // The generic markdown-structure set every built-in composes — never a
        // per-kind `Field` primitive, since the row carries no field-level facts.
        assert_eq!(
            kind.extraction.primitives(),
            &[
                Primitive::LineCount,
                Primitive::Headings,
                Primitive::Sections,
                Primitive::Placement,
            ]
        );
    }

    #[test]
    fn from_kind_fact_row_rejects_an_out_of_vocabulary_label() {
        // The lock is tool-written, so a label the closed vocabulary cannot admit is a
        // corrupt lock rejected loud at load, never a channel silently dropped.
        let row = KindFactRow {
            format: Some("xml".to_string()),
            unit_shape: Some("directory".to_string()),
            registration: vec!["bogus".to_string()],
            ..spec_row()
        };
        let err = CustomKind::from_kind_fact_row(&row).unwrap_err();
        assert!(
            matches!(&err, LockRowError::Vocabulary { family, column, value }
                if family == "kind" && column == "format" && value == "xml"),
            "expected an out-of-vocabulary `format` reject, got: {err:?}"
        );
    }

    #[test]
    fn from_kind_fact_row_rejects_an_out_of_vocabulary_registration_channel() {
        // A registration set carrying one unrecognized label is corruption — the whole
        // lift rejects loud rather than dropping the bad channel and keeping the rest.
        let row = KindFactRow {
            registration: vec!["user-invoked".to_string(), "bogus".to_string()],
            ..spec_row()
        };
        let err = CustomKind::from_kind_fact_row(&row).unwrap_err();
        assert!(
            matches!(&err, LockRowError::Vocabulary { column, value, .. }
                if column == "registration" && value == "bogus"),
            "expected an out-of-vocabulary `registration` reject, got: {err:?}"
        );
    }

    #[test]
    fn from_kind_fact_row_lifts_a_multi_channel_registration_set_in_order() {
        // `skill`'s own two-channel set — both labels lift, order preserved.
        let row = KindFactRow {
            locus_root: Some(".claude/skills".to_string()),
            locus_glob: vec!["*/SKILL.md".to_string()],
            registration: vec![
                "user-invoked".to_string(),
                "description-trigger(description)".to_string(),
            ],
            ..test_support::kind_fact_row("skill")
        };
        let kind = CustomKind::from_kind_fact_row(&row).unwrap();
        assert_eq!(
            kind.registration,
            vec![
                Registration::UserInvoked,
                Registration::DescriptionTrigger {
                    field: "description".to_string()
                },
            ]
        );
    }

    #[test]
    fn from_kind_fact_row_with_no_optional_facts_yields_the_generic_defaults() {
        let row = KindFactRow {
            locus_root: Some("adr".to_string()),
            locus_glob: vec!["*.md".to_string()],
            ..test_support::kind_fact_row("adr")
        };
        let kind = CustomKind::from_kind_fact_row(&row).unwrap();
        assert_eq!(kind.format, None);
        assert_eq!(kind.unit_shape, None);
        assert!(kind.registration.is_empty());
    }

    #[test]
    fn from_kind_fact_row_with_no_content_column_is_file_content() {
        // Every built-in kind is file-content: an absent `content` column lifts to
        // `Content::File`, never a phantom empty layout.
        let row = KindFactRow {
            content: None,
            ..spec_row()
        };
        assert_eq!(
            CustomKind::from_kind_fact_row(&row).unwrap().content,
            Content::File
        );
    }

    #[test]
    fn from_kind_fact_row_lifts_a_declared_layout_in_all_three_primitives() {
        // A `layout`-content kind's row carries its ordered regions — an importing
        // prose region, a field section filling a slot, and a member collection of a
        // named kind — each lifting into its typed `LayoutRegion`.
        let row = KindFactRow {
            content: Some(crate::drift::LayoutRow {
                regions: vec![
                    crate::drift::LayoutRegionRow {
                        region: "prose".to_string(),
                        import: Some("specs/intent.md".to_string()),
                        slot: None,
                        member_kind: None,
                        key: None,
                    },
                    crate::drift::LayoutRegionRow {
                        region: "field".to_string(),
                        import: None,
                        slot: Some("intent".to_string()),
                        member_kind: None,
                        key: None,
                    },
                    crate::drift::LayoutRegionRow {
                        region: "collection".to_string(),
                        import: None,
                        slot: None,
                        member_kind: Some("invariant".to_string()),
                        key: None,
                    },
                ],
            }),
            ..spec_row()
        };
        assert_eq!(
            CustomKind::from_kind_fact_row(&row).unwrap().content,
            Content::Layout(Layout {
                regions: vec![
                    LayoutRegion::Prose {
                        import: Some("specs/intent.md".to_string()),
                    },
                    LayoutRegion::Field {
                        slot: "intent".to_string(),
                    },
                    LayoutRegion::Collection {
                        member_kind: "invariant".to_string(),
                        key: None,
                    },
                ],
            }),
        );
    }

    #[test]
    fn from_kind_fact_row_rejects_an_out_of_vocabulary_layout_region() {
        // A region whose discriminator is outside the closed three-primitive vocabulary
        // is a corrupt lock — rejected loud, never dropped from an otherwise-valid layout.
        let row = KindFactRow {
            content: Some(crate::drift::LayoutRow {
                regions: vec![
                    crate::drift::LayoutRegionRow {
                        region: "bogus".to_string(),
                        import: None,
                        slot: None,
                        member_kind: None,
                        key: None,
                    },
                    crate::drift::LayoutRegionRow {
                        region: "prose".to_string(),
                        import: None,
                        slot: None,
                        member_kind: None,
                        key: None,
                    },
                ],
            }),
            ..spec_row()
        };
        let err = CustomKind::from_kind_fact_row(&row).unwrap_err();
        assert!(
            matches!(&err, LockRowError::Vocabulary { column, value, .. }
                if column == "content" && value == "bogus"),
            "expected an out-of-vocabulary region reject, got: {err:?}"
        );
    }

    #[test]
    fn from_kind_fact_row_rejects_a_layout_region_missing_its_required_column() {
        // A `field` region carries no `slot`: the primitive's required column is absent,
        // so the present region is malformed and rejected loud, never silently dropped.
        let row = KindFactRow {
            content: Some(crate::drift::LayoutRow {
                regions: vec![crate::drift::LayoutRegionRow {
                    region: "field".to_string(),
                    import: None,
                    slot: None,
                    member_kind: None,
                    key: None,
                }],
            }),
            ..spec_row()
        };
        let err = CustomKind::from_kind_fact_row(&row).unwrap_err();
        assert!(
            matches!(&err, LockRowError::MissingColumn { family, column }
                if family == "kind" && column == "slot"),
            "expected a missing-`slot` reject, got: {err:?}"
        );
    }

    #[test]
    fn from_kind_fact_row_lifts_declared_templates_by_child_kind() {
        // Each recorded template lifts into a `Template`: an embedded layer by its child
        // kind alone, a file layer carrying the path pattern its children sit at.
        let row = KindFactRow {
            templates: vec![
                TemplateRow {
                    kind: "decision".to_string(),
                    path: None,
                },
                TemplateRow {
                    kind: "note".to_string(),
                    path: Some("notes/*.md".to_string()),
                },
            ],
            ..spec_row()
        };
        let kind = CustomKind::from_kind_fact_row(&row).unwrap();
        assert_eq!(
            kind.templates,
            vec![
                Template {
                    kind: "decision".to_string(),
                    path: None,
                },
                Template {
                    kind: "note".to_string(),
                    path: Some("notes/*.md".to_string()),
                },
            ]
        );
    }

    #[test]
    fn overlay_templates_sets_the_declared_template_set_and_leaves_extraction_untouched() {
        // Overlaying a declared template records the kind's own nesting fact only — a
        // host's actual embedded members are resolved off `Declarations::nested_members`
        // by address, never by anything this kind's own composed extraction yields.
        let kind = CustomKind::new(
            "rule",
            Governs {
                root: ".claude/rules".to_string(),
                globs: vec!["*.md".to_string()],
            },
            Extraction::new(vec![Primitive::LineCount, Primitive::Headings]),
        )
        .overlay_templates(&[TemplateRow {
            kind: "directive".to_string(),
            path: None,
        }]);

        assert_eq!(
            kind.templates,
            vec![Template {
                kind: "directive".to_string(),
                path: None,
            }]
        );
        assert_eq!(
            kind.extraction.primitives(),
            &[Primitive::LineCount, Primitive::Headings]
        );
    }

    #[test]
    fn declared_fields_names_only_field_primitives_exhaustively() {
        // `declared_fields` should only yield the keys from `Primitive::Field` variants
        // and return `None` for all other variants. This test constructs a CustomKind
        // with a mix of field and non-field primitives, verifying the exhaustive match.
        let extraction = Extraction::new(vec![
            Primitive::Field {
                key: "name".to_string(),
            },
            Primitive::Sections,
            Primitive::Field {
                key: "version".to_string(),
            },
            Primitive::LineCount,
            Primitive::Placement,
            Primitive::Headings,
            Primitive::Directives {
                syntax: DirectiveSyntax::AtImport,
            },
            Primitive::Fenced,
        ]);

        let kind = CustomKind::new(
            "test_kind",
            Governs {
                root: "test".to_string(),
                globs: vec!["*.md".to_string()],
            },
            extraction,
        );

        assert_eq!(kind.declared_fields(), vec!["name", "version"]);
    }

    #[test]
    fn a_member_inside_a_claude_folder_is_homed_where_that_folder_sits() {
        let home = |path| member_home(path).map(|home| home.to_string_lossy().into_owned());
        assert_eq!(home("CLAUDE.md").as_deref(), Some(""));
        assert_eq!(home(".claude/CLAUDE.md").as_deref(), Some(""));
        assert_eq!(home(".claude/rules/frontend/x.md").as_deref(), Some(""));
        assert_eq!(home("apps/web/CLAUDE.md").as_deref(), Some("apps/web"));
        assert_eq!(
            home("apps/web/.claude/rules/frontend/x.md").as_deref(),
            Some("apps/web")
        );
        assert_eq!(
            home(".claude/hooks/CLAUDE.md").as_deref(),
            Some(".claude/hooks")
        );
        assert_eq!(home(".claude/skills/deploy/SKILL.md").as_deref(), Some(""));
        assert_eq!(
            home("apps/web/.claude/skills/deploy/SKILL.md").as_deref(),
            Some("apps/web")
        );
        assert_eq!(
            home(".claude/skills/CLAUDE.md").as_deref(),
            Some(".claude/skills")
        );
    }
}
