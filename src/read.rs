//! The read family — one CLI verb, [`explain`], over four traversals of the
//! requirement↔`satisfies` edge and the graph `check` already carries.
//!
//! [`explain`] resolves its one positional target across three namespaces — member,
//! requirement, leaf-grain address (`(explain-target-disambiguation)`, ruled
//! 2026-07-04) — and dispatches to whichever of the four traversals below answer that
//! species: [`why`] walks the edge **forward** (this member → the requirements it
//! fills, with their authored rationale → the default contract its kind binds → its resolved
//! edges in and out); [`requirements`] walks a named requirement in **reverse** (its satisfier set
//! and coverage state, and the blast radius a removal would strand); the **impact**
//! traversal narrates the **blast radius of a removal** — what
//! strands if a member is removed or renamed: the requirements it is the sole satisfier
//! of (left unfilled), the `@import` directive edges that point at it (left unbacked),
//! and the members whose reachability was carried only through it (gone dead)
//! ([`impact_impl`]) — or, at leaf grain, a leaf's citations reported separately from
//! its (nonexistent) fallout ([`impact_leaf`]); the **context** traversal emits the
//! **declared neighborhood** — a member's nested members ([`context_member_impl`]) or a
//! leaf's siblings ([`context_leaf`]), the citers, and the requirements satisfied. All are *projections* over the
//! data `check` already computes — the opt-in `satisfies` bindings [`crate::coverage`]
//! gates, and, for the edge walk, the **gate's own resolved edge set**
//! ([`crate::graph::resolved_edges`], relationships over extracted features), never a
//! private re-derivation, so `why`'s edge narration cannot disagree with `graph::check`.
//! None adds engine semantics and none ever gates: `explain` returns narration, and
//! `main` prints it and exits zero on every input, ambiguous or unknown targets included
//! (the read family is not the gate, so no exit code of its can be one CI trusts).
//!
//! The output is a **teaching surface**, not a table dump: full sentences over the author's own artifacts, in the
//! corpus's vocabulary. The narration is derived, never persisted.
//!
//! ## Scope: every opt-in kind, built-in and custom
//!
//! This tier reads every opt-in kind's members — built-in and custom alike — the
//! caller threads in as [`CustomMember`]s:
//! temper's own `spec`s, or any consumer's
//! custom kind whose member fills a requirement. The decidable
//! [`crate::extract::Features`] drops the `satisfies` rationale, so a custom member
//! arrives carrying its rationale-preserving [`crate::document::Satisfies`] clauses
//! ([`crate::kind::Unit::satisfies_clauses`]) instead — the *why* the read family
//! narrates whole. So a custom member filling a requirement is no longer silently
//! absent from either verb; the roster the read family narrates agrees with the gate.
//! Edge narration already ranges over every kind (it reads the gate's resolved edge
//! set), so only the `satisfies` walk widens here.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::{Path, PathBuf};

use serde_json::Value as JsonValue;

use crate::admissibility;
use crate::builtin_kind;
use crate::compose::{self, Edge, Requirement};
use crate::contract::{Contract, LoadMoment, Predicate};
use crate::coverage;
use crate::document::Satisfies;
use crate::drift;
use crate::extract::{self, Features, MemberAddress};
use crate::gate;
use crate::graph::{self, DIRECTIVE_FIELD, ResolvedEdge};
use crate::kind::{AbsenceGateState, CustomKind, Registration};
use crate::member_address::{self, ParsedLeaf, nested_key, parse_leaf_address};
use crate::roster;
use crate::tap;
use crate::tap::TapRecord;
use crate::telemetry;

thread_local! {
    /// Per-thread count of `build_member_index` calls. Used to verify that the index is
    /// built only on paths that need it (Telemetry-verified requirements), not unconditionally.
    static MEMBER_INDEX_BUILDS: Cell<usize> = const { Cell::new(0) };
}

/// This thread's `build_member_index` call count. Read before and after a requirement
/// narration and compare the delta to verify that the index is built only when needed.
#[must_use]
pub fn build_member_index_count() -> usize {
    MEMBER_INDEX_BUILDS.with(Cell::get)
}

/// A member as the read family sees it: its kind, its id, and the requirements it opts
/// into filling (each with its authored rationale) — the caller-threaded
/// [`CustomMember`] listing's `satisfies`, which the decidable
/// [`crate::extract::Features`] view drops the rationale from but the read family needs
/// whole. Edges are **not** carried here: `why` narrates the gate's resolved edge set
/// ([`crate::graph::resolved_edges`]) keyed on the member's `(kind, id)` node, never
/// re-derived here.
#[derive(Clone)]
struct Member {
    /// The artifact kind (`skill`, `rule`, or a custom kind's name) — part of the
    /// identity, since an id is unique only within a kind. Owned rather than
    /// `&'static`, because a custom kind's name is authored, not a built-in literal.
    kind: String,
    /// The member id (a skill's/rule's name, a custom member's id), the node the
    /// traversals key on.
    id: String,
    /// The requirements this member opts into filling, with their authored rationale.
    satisfies: Vec<Satisfies>,
}

/// A custom-kind member as the read family needs it: its
/// kind name, its id, and its rationale-carrying `satisfies` clauses. The caller
/// threads every opt-in kind's members in this way (loaded off
/// [`crate::kind::Unit::satisfies_clauses`]) — built-in and custom alike. Kept whole
/// with rationale, which the decidable [`Features`] view drops.
pub struct CustomMember {
    /// The custom kind's registered name (`spec`, `adr`, …) — the edge node's kind
    /// and what the narration prints.
    pub kind: String,
    /// The member id (its surface directory name).
    pub id: String,
    /// The rationale-preserving `satisfies` clauses this member authors.
    pub satisfies: Vec<Satisfies>,
}

/// A declared **citation** — a one-way edge from a member (the citer) to a nested
/// member's [`MemberAddress`] it names. **Obligation-free**: the
/// obligation graph ignores it, coverage never counts it, and `impact` reports it as a
/// *citation, never fallout* — deleting or rewording the cited leaf is never blocked,
/// the citer is told. **Resolution-checked** against the lock's serialized nested-member
/// leaves: `impact` reports a citation only for a leaf that resolves, exactly the
/// referential guarantee a mention carries.
///
/// The floor carries no producer yet — floor leaves carry no mentions,
/// so today's
/// caller threads an empty set and the leaf-grain report names zero citers; the mechanism
/// is proven in unit tests here.
pub struct Citation {
    /// The kind of the citer — part of its node identity, and what the narration prints.
    pub from_kind: String,
    /// The member id that declares the citation (the citer).
    pub from: String,
    /// The leaf address the citation targets — resolved against the serialized
    /// nested-member leaves before it is reported.
    pub target: MemberAddress,
}

/// Project every caller-threaded opt-in member into the read family's [`Member`]
/// view, name-sorted by its load, so every traversal below is deterministic without
/// a re-sort.
fn members(custom: &[CustomMember]) -> Vec<Member> {
    custom
        .iter()
        .map(|member| Member {
            kind: member.kind.clone(),
            id: member.id.clone(),
            satisfies: member.satisfies.clone(),
        })
        .collect()
}

/// Build an id-keyed index of members from the by_kind corpus — maps each member id
/// to the list of (kind, features) pairs bearing that id. Enables O(1) lookups by
/// member id instead of repeated linear scans of the full corpus.
fn build_member_index<'a>(
    by_kind: &BTreeMap<&'a str, &'a [Features]>,
) -> BTreeMap<&'a str, Vec<(&'a str, &'a Features)>> {
    MEMBER_INDEX_BUILDS.with(|c| c.set(c.get() + 1));
    let mut index = BTreeMap::new();
    for (&kind, features_slice) in by_kind {
        for features in *features_slice {
            index
                .entry(features.id.as_str())
                .or_insert_with(Vec::new)
                .push((kind, features));
        }
    }
    index
}

/// The target species `explain <target>` resolves a positional string into
/// (`(explain-target-disambiguation)`, ruled 2026-07-04): an explicit `member:`/
/// `requirement:`/`kind:`/`address:` qualifier always wins outright (an explicit
/// spelling is never re-checked for ambiguity); absent one, a `/`-bearing target is read
/// at **member grain first** — a nested member's identity *is* its
/// `<host-address>/<kind>/<key>` address, so a target the corpus carries by equality is
/// that member — and only a slashed target no member bears falls through to a leaf
/// address, the finer grain beneath it.
/// A bare name checks the member corpus and the requirement roster first — matching
/// both is `Ambiguous`, matching one resolves it — and only when it names **neither**
/// does it fall back to the kind set: a kind's bare name never contends with an
/// existing member or requirement of the same name, so widening the namespace here
/// cannot retarget a bare name any existing corpus already resolves.
enum Species<'a> {
    /// A member id — dispatches to [`why`] (what holds it in place) and to
    /// [`impact_impl`] and [`context_member_impl`] at member grain (its blast radius and
    /// its neighborhood).
    Member(&'a str),
    /// A requirement name — dispatches to [`requirements`] alone, whose reverse walk
    /// already carries coverage and blast radius.
    Requirement(&'a str),
    /// A kind name — dispatches to the bare-kind narration: its declared
    /// guidance/cite, the pre-member counterpart to a member's own governing-contract
    /// narration (`why`'s `narrate_governing_contract`, unchanged).
    Kind(&'a str),
    /// A declared pattern, by its `pattern:<id>` spelling — dispatches to
    /// [`narrate_pattern`]: its area and the members it produces.
    Pattern(&'a drift::PatternRow),
    /// A leaf address (`<member>/<kind>/<key>/<child-path>`) — dispatches to
    /// [`impact_leaf`] and [`context_leaf`] at leaf grain (citations vs. fallout, and the
    /// leaf's neighborhood).
    Leaf(&'a str),
    /// The bare name matches both a member and a requirement — `explain` never
    /// guesses, so the caller must retry with one of the listed qualified spellings.
    Ambiguous(Vec<String>),
    /// The bare name matches no member, no requirement, no kind, and carries no
    /// leaf-address slash — a clean "nothing by this name" read, not a namespace
    /// preference.
    NotFound(&'a str),
}

/// Resolve `target` into its [`Species`] over the same corpus [`explain`]'s caller
/// already assembled for `check` — `by_kind` (every opt-in kind's [`Features`]) for
/// member existence, `roster` (the composed requirement namespace) for requirement
/// existence, `contracts` (every kind's resolved default contract, built-in and
/// custom/embedded alike) for kind existence. A bare name in both member and
/// requirement is `Ambiguous`; a bare name in exactly one of the three resolves to it;
/// a bare name in none, absent a `/`, is `NotFound`. A **member address** — any odd
/// segment count — is settled at member grain alone, resolving against the corpus or
/// refusing there, and an even-count leaf address is settled at leaf grain. A bare
/// **nested-member key** is a
/// fourth reading, matched through the address parser; it and the kind check run only
/// once member and requirement both miss — a bare name already meaning something in this
/// corpus keeps meaning that, so a later namespace can only claim a name that was
/// `NotFound` before. A key more than one host carries names nothing and comes back
/// `Ambiguous`, listing every carrier's full address.
fn resolve<'a>(
    by_kind: &BTreeMap<&str, &'a [Features]>,
    roster: &BTreeMap<String, Requirement>,
    contracts: &BTreeMap<String, Contract>,
    patterns: &'a [drift::PatternRow],
    target: &'a str,
) -> Species<'a> {
    if let Some(name) = target.strip_prefix("member:") {
        return Species::Member(name);
    }
    if let Some(name) = target.strip_prefix("requirement:") {
        return Species::Requirement(name);
    }
    if let Some(name) = target.strip_prefix("kind:") {
        // The one qualifier whose namespace is checked here: `member:`/`requirement:`
        // hand a missing name to a traversal that says so in its own voice, while a
        // kind's narration would read "no guidance declared" — the *declared-but-silent*
        // answer — for a kind nothing declares. The check is `contracts`, the same
        // oracle the bare-name fallthrough below resolves a kind against, so the two
        // spellings agree on which kinds exist.
        return if contracts.contains_key(name) {
            Species::Kind(name)
        } else {
            Species::NotFound(target)
        };
    }
    if let Some(address) = target.strip_prefix("address:") {
        return Species::Leaf(address);
    }
    if let Some(id) = target.strip_prefix("pattern:") {
        return patterns
            .iter()
            .find(|pattern| pattern.id == id)
            .map_or(Species::NotFound(target), Species::Pattern);
    }

    // A nested member's own address is its identity, so it resolves by equality against
    // the composed corpus — at **any** depth, since the segment count decides the grain
    // and an odd count is member grain however deep it runs. Read before the
    // `<kind>:<name>` split below, whose first `:` would take the *host*'s kind for the
    // member's and miss. Terminal: an even-count leaf address is the branch below's, and
    // a member address no member bears refuses here rather than falling through to a leaf
    // reader that would call a well-formed member address malformed.
    if nested_key(target).is_some() {
        return if by_kind
            .values()
            .flat_map(|members| members.iter())
            .any(|features| features.id == target)
        {
            Species::Member(target)
        } else {
            Species::NotFound(target)
        };
    }

    // The leaf grain — an even count — ahead of the `<kind>:<name>` split for the same
    // reason: the canonical leaf address opens with a host address, whose first `:` the
    // split below would take for the leaf's own and answer `NotFound` under a member's
    // kind. A malformed `/`-bearing target still reaches the leaf branch further down,
    // where the leaf reader narrates the malformation in its own voice.
    if parse_leaf_address(target).is_some() {
        return Species::Leaf(target);
    }

    if let Some((kind_str, name)) = member_address::parse_host_address(target)
        && by_kind.contains_key(kind_str)
    {
        let members = by_kind[kind_str];
        if members.iter().any(|f| f.id == name) {
            return Species::Member(name);
        }
        return Species::NotFound(target);
    }

    if target.contains('/') {
        return Species::Leaf(target);
    }

    let member_kinds: Vec<&str> = by_kind
        .iter()
        .filter_map(|(kind, members)| {
            if members.iter().any(|f| f.id == target) {
                Some(*kind)
            } else {
                None
            }
        })
        .collect();
    let is_requirement = roster.contains_key(target);

    // A bare **key** also names a nested member. Since an embedded member's identity is
    // its whole `<host-address>/<kind>/<key>` address, the short form matches through the
    // address parser rather than by equality — the same reading an edge's bare identity
    // gets (`crate::graph`), so `explain` and the gate resolve one spelling one way.
    let nested: Vec<&'a str> = by_kind
        .values()
        .flat_map(|members| members.iter())
        .filter(|features| nested_key(&features.id) == Some(target))
        .map(|features| features.id.as_str())
        .collect();

    match (member_kinds.len(), is_requirement) {
        // The nested namespace is consulted last among the member-grain ones and before
        // the kind namespace, by the rule above it: a bare name already meaning a
        // top-level member or a requirement keeps meaning that, so a key can only claim a
        // name that was `NotFound`. Carried by more than one host it names nothing —
        // `explain` never guesses, so every carrier's full address comes back as the
        // spelling to retry with.
        (0, false) if nested.len() > 1 => Species::Ambiguous(
            nested
                .into_iter()
                .map(std::string::ToString::to_string)
                .collect(),
        ),
        (0, false) if !nested.is_empty() => Species::Member(nested[0]),
        (0, false) if contracts.contains_key(target) => Species::Kind(target),
        (0, false) => Species::NotFound(target),
        (0, true) => Species::Requirement(target),
        (1, false) => Species::Member(target),
        (_, false) => Species::Ambiguous(
            member_kinds
                .into_iter()
                .map(|kind| member_address::address_of(kind, target))
                .collect(),
        ),
        (1, true) => Species::Ambiguous(vec![
            format!("member:{target}"),
            format!("requirement:{target}"),
        ]),
        (_, true) => {
            let mut ambiguous = member_kinds
                .into_iter()
                .map(|kind| member_address::address_of(kind, target))
                .collect::<Vec<_>>();
            ambiguous.push(format!("requirement:{target}"));
            Species::Ambiguous(ambiguous)
        }
    }
}

/// `temper explain <target>` — the one read verb: resolve `target`'s [`Species`] and dispatch to whichever
/// of the four traversals answer it, so the single verb answers every read question
/// `why`/`requirements`/`impact`/`context` used to split across four CLI spellings. A
/// read, never a gate — the caller prints this and exits zero on every input, an
/// ambiguous or unrecognized target included.
///
/// `roster` is the requirement namespace `check` gates; `contracts` are the resolved
/// contracts the gate judges with, keyed by kind, so [`why`] can name a member's
/// clauses by the addresses their findings print and a bare kind name resolves against
/// its keys; `kind_facts` is the `kind` family a bare-kind narration reads — the declared
/// `cite`, locus, body layout and nesting templates, none of which `Contract` (name,
/// clauses, guidance) has a column for, so they travel as the rows themselves rather than
/// widening `Contract` for this one caller. The caller assembles it: `explain_target`
/// lays the embedded built-in lock's rows under the committed lock's, name-keyed, so a
/// built-in kind the harness has no member of — and therefore no committed row for —
/// still narrates its floor facts; `edges` is the
/// declared relationship set [`why`]'s edge walk resolves; `mention_edges` is the
/// already-resolved mention edge set the same walk folds in, so a member's only
/// outgoing reference being a mention still narrates rather than reading "it points at
/// no member"; `registrations`,
/// `repo_files`, and `directive_edges` are the exact reachability/directive inputs
/// the blast-radius strand ([`impact_impl`]) ranges over; `citations` are the declared one-way edges a
/// leaf-grain answer reports separately from fallout. Every one is the identical input
/// the gate's own predicates range over, so `explain` cannot disagree
/// with a green `check`.
///
/// `tap_records` and `tap_older_version` are the per-machine tap log's readout — the
/// evidence `field` narrates for a member target. They join to members through the
/// same `by_kind` corpus above, never a private read, so a green `check` and a field
/// strand cannot disagree. `load_conditions` is each member's declared load condition,
/// what the field strand judges its loads against; a member absent from it is not
/// judged.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn explain(
    custom: &[CustomMember],
    roster: &BTreeMap<String, Requirement>,
    contracts: &BTreeMap<String, Contract>,
    kind_facts: &[drift::KindFactRow],
    by_kind: &BTreeMap<&str, &[Features]>,
    edges: &[Edge],
    mention_edges: &[ResolvedEdge],
    registrations: &BTreeMap<&str, Vec<Registration>>,
    repo_files: &[String],
    gated: &graph::AbsenceGated,
    directive_edges: &[ResolvedEdge],
    citations: &[Citation],
    tap_records: &[TapRecord],
    tap_older_version: usize,
    patterns: &[drift::PatternRow],
    target: &str,
    path_to_id: &BTreeMap<String, String>,
    load_conditions: &telemetry::LoadConditions,
) -> String {
    match resolve(by_kind, roster, contracts, patterns, target) {
        Species::Member(name) => {
            let member_index = build_member_index(by_kind);
            let mut out = why_impl(
                custom,
                roster,
                contracts,
                by_kind,
                edges,
                mention_edges,
                &member_index,
                name,
            );
            out.push('\n');
            // The resolved declared references, beside the directive arcs: the two edge
            // families the gate's `reachable` propagates liveness along.
            let resolved = graph::resolved_edges(edges, by_kind).resolved;
            out.push_str(&impact_impl(
                roster,
                &admissibility::requirement_kinds(kind_facts),
                by_kind,
                registrations,
                &resolved,
                repo_files,
                gated,
                directive_edges,
                &member_index,
                name,
            ));
            out.push('\n');
            out.push_str(&context_member_impl(
                by_kind,
                citations,
                &member_index,
                name,
            ));
            let has_declared_telemetry = declares_telemetry(roster);
            // The field strand is evidence, not a gate: an absent/empty log narrates
            // nothing (an empty string), so it is only joined when the tap log carried
            // records to narrate, or when the lock declares tap registrations.
            let field_strand = telemetry::field(
                tap_records,
                tap_older_version,
                &member_index,
                name,
                has_declared_telemetry,
                path_to_id,
                load_conditions.get(name),
                std::time::SystemTime::now(),
            );
            if !field_strand.is_empty() {
                out.push('\n');
                out.push_str(&field_strand);
            }
            out
        }
        Species::Requirement(name) => requirements(
            custom,
            roster,
            by_kind,
            &admissibility::requirement_kinds(kind_facts),
            &graph::resolved_edges(edges, by_kind).resolved,
            tap_records,
            tap_older_version,
            name,
            path_to_id,
        ),
        Species::Kind(name) => narrate_kind(name, contracts, kind_facts, by_kind),
        Species::Pattern(pattern) => narrate_pattern(pattern),
        Species::Leaf(address) => {
            let member_index = build_member_index(by_kind);
            let mut out = impact_leaf(by_kind, citations, address);
            out.push('\n');
            out.push_str(&context_leaf(by_kind, citations, &member_index, address));
            out
        }
        Species::Ambiguous(spellings) => format!(
            "`{target}` names more than one thing in the surface. `explain` never \
             guesses which you mean — retry with one of its qualified spellings:\n{}\n",
            spellings
                .iter()
                .map(|spelling| format!("  • `{spelling}`"))
                .collect::<Vec<_>>()
                .join("\n")
        ),
        Species::NotFound(name) => format!(
            "No member, requirement, kind, pattern, or leaf address named `{name}` is in \
             the surface. `explain` reads the authored surface's members, its requirement \
             roster, its kind set, its declared patterns (`pattern:<id>`), and leaf-grain \
             addresses (`<member>/<kind>/<key>/<child-path>`); check the name.\n"
        ),
    }
}

/// Whether the roster declares a telemetry verifier — the lock's tap registrations, the
/// declared wiring a reader states an empty population against.
#[must_use]
fn declares_telemetry(roster: &BTreeMap<String, Requirement>) -> bool {
    roster
        .values()
        .any(|req| matches!(req.verifier, Some(compose::Verifier::Telemetry { .. })))
}

/// The scopes an `explain` invocation joined beside the host, as the overview narrates
/// them: each joined lock's requirements, patterns and members, and the host's own
/// top-level members to stand beside them.
///
/// Read, never judged: whether two differently named domains overlap is review,
/// so the overview sets both scopes side by side and decides nothing about them.
pub struct JoinedScopes<'a> {
    /// Every lock the invocation joined, as `--layer` spelled it.
    pub locks: &'a [String],
    /// The joined locks' requirement rows, each marked by its layer.
    pub requirements: &'a [compose::JoinedRequirement],
    /// The joined locks' pattern rows, each marked by its layer.
    pub patterns: &'a [compose::JoinedPattern],
    /// The joined locks' top-level members, each marked by its layer.
    pub members: &'a [compose::JoinedMember],
    /// The host's own top-level members, as `(kind, name)`: the built-in and custom kinds'
    /// discovered members, embedded ones excluded, as a joined lock's member rows are its
    /// top-level ones.
    pub host_members: &'a [(String, String)],
}

/// The scope mark a joined line carries.
fn layer_mark(layer: &str) -> String {
    format!("[layer `{layer}`]")
}

/// The scope mark a host line carries when a layer is joined.
const HOST_MARK: &str = "[host]";

/// `explain`'s no-target answer: the harness's requirements, patterns and kinds, one line
/// each, every line naming the qualified target that narrates it.
///
/// With `joined` scopes, the requirements and patterns of both scopes stand side by side,
/// each line marked by its scope, and a context-members section lists both scopes'
/// members the same way. Lines sort by name before scope, so a name both scopes carry
/// reads as adjacent lines. A joined line names no target: `explain` resolves targets in
/// the host's corpus alone. Without `joined`, the overview narrates the host alone,
/// unmarked. Kinds with members come
/// first; the memberless ones share one line naming each `kind:<k>` target. It ends with
/// `freshness`, each tap population's last-record age ([`telemetry::freshness`]). A kind is every one
/// `contracts` carries — the same set `kind:` resolves against, so a line never names a
/// target that answers `NotFound`; its member count reads off `by_kind`, and a
/// requirement's coverage reads through the same join `check` counts.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn overview(
    contracts: &BTreeMap<String, Contract>,
    roster: &BTreeMap<String, Requirement>,
    patterns: &[drift::PatternRow],
    by_kind: &BTreeMap<&str, &[Features]>,
    edges: &[ResolvedEdge],
    requirement_kinds: &BTreeSet<String>,
    freshness: &str,
    joined: Option<&JoinedScopes<'_>>,
) -> String {
    fn plural(count: usize, noun: &str) -> String {
        format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
    }
    /// Write a section's sorted lines under its heading, or the empty marker.
    fn section(out: &mut String, heading: &str, mut lines: Vec<(String, u8, String, String)>) {
        let _ = writeln!(out, "\n{heading} ({}):", lines.len());
        if lines.is_empty() {
            out.push_str("  (none declared)\n");
        }
        // By name, then host before any layer, then layer by spelling.
        lines.sort();
        for (_, _, _, line) in lines {
            let _ = writeln!(out, "  • {line}");
        }
    }
    // The host's scope mark, present only when another scope stands beside it.
    let host_mark = if joined.is_some() {
        format!("{HOST_MARK} ")
    } else {
        String::new()
    };
    let mut out = match joined {
        None => String::from(
            "The harness's surface. Each line names the `temper explain` target that \
             narrates it.\n",
        ),
        Some(scopes) => format!(
            "The harness's surface beside the joined {} {}. Each line is marked by its \
             scope — `{HOST_MARK}` for this harness, `[layer …]` for a joined lock — and a \
             host line names the `temper explain` target that narrates it. Whether two \
             scopes' differently named entries overlap is for review to read.\n",
            if scopes.locks.len() == 1 {
                "layer"
            } else {
                "layers"
            },
            backticked(scopes.locks)
        ),
    };

    let mut requirement_lines: Vec<(String, u8, String, String)> = roster
        .iter()
        .map(|(name, requirement)| {
            let filled = coverage::fill_count(
                requirement,
                by_kind.values().flat_map(|members| members.iter()),
                edges,
                requirement_kinds,
            );
            let state = coverage_state(requirement, filled);
            (
                name.clone(),
                0,
                String::new(),
                format!("{host_mark}`{name}` — {state}; ask `temper explain requirement:{name}`"),
            )
        })
        .collect();
    let mut pattern_lines: Vec<(String, u8, String, String)> = patterns
        .iter()
        .map(|pattern| {
            (
                pattern.id.clone(),
                0,
                String::new(),
                format!(
                    "{host_mark}`{}` — {}, producing {}; ask `temper explain pattern:{}`",
                    pattern.id,
                    pattern.title,
                    plural(pattern.members.len(), "member"),
                    pattern.id
                ),
            )
        })
        .collect();
    if let Some(scopes) = joined {
        requirement_lines.extend(scopes.requirements.iter().map(|joined| {
            let posture = if joined.row.required {
                "required"
            } else {
                "advisory"
            };
            (
                joined.row.name.clone(),
                1,
                joined.layer.clone(),
                format!(
                    "{} `{}` — {posture} in the joined layer, whose own gate judges its fill",
                    layer_mark(&joined.layer),
                    joined.row.name
                ),
            )
        }));
        pattern_lines.extend(scopes.patterns.iter().map(|joined| {
            (
                joined.row.id.clone(),
                1,
                joined.layer.clone(),
                format!(
                    "{} `{}` — {}, producing {}",
                    layer_mark(&joined.layer),
                    joined.row.id,
                    joined.row.title,
                    plural(joined.row.members.len(), "member")
                ),
            )
        }));
    }
    section(&mut out, "Requirements", requirement_lines);
    section(&mut out, "Patterns", pattern_lines);
    if let Some(scopes) = joined {
        // Keyed `<kind> <name>` so one kind's members of both scopes read together.
        let mut member_lines: Vec<(String, u8, String, String)> = scopes
            .host_members
            .iter()
            .map(|(kind, name)| {
                (
                    format!("{kind} {name}"),
                    0,
                    String::new(),
                    format!("{HOST_MARK} {kind} `{name}`; ask `temper explain member:{name}`"),
                )
            })
            .collect();
        member_lines.extend(scopes.members.iter().map(|joined| {
            (
                format!("{} {}", joined.row.kind, joined.row.name),
                1,
                joined.layer.clone(),
                format!(
                    "{} {} `{}`",
                    layer_mark(&joined.layer),
                    joined.row.kind,
                    joined.row.name
                ),
            )
        }));
        section(&mut out, "Context members", member_lines);
    }
    let _ = writeln!(out, "\nKinds ({}):", contracts.len());
    let mut memberless = Vec::new();
    for kind in contracts.keys() {
        let count = by_kind
            .get(kind.as_str())
            .map_or(0, |members| members.len());
        if count == 0 {
            memberless.push(format!("`kind:{kind}`"));
            continue;
        }
        let _ = writeln!(
            out,
            "  • `{kind}` — {}; ask `temper explain kind:{kind}`",
            plural(count, "member")
        );
    }
    if !memberless.is_empty() {
        let _ = writeln!(
            out,
            "  • {} with no members — ask `temper explain` with any of {}",
            plural(memberless.len(), "kind"),
            memberless.join(", ")
        );
    }
    out.push('\n');
    out.push_str(freshness);
    out
}

/// Narrate a declared pattern as a unit: what it is, the area it declares, and each member
/// it produces with the surface that member fills.
fn narrate_pattern(pattern: &drift::PatternRow) -> String {
    let mut out = format!("Pattern `{}` — {}.\n\n", pattern.id, pattern.title);
    if pattern.area.is_empty() {
        out.push_str("It declares no area: its members are the whole of it.\n");
    } else {
        out.push_str("Its area:\n");
        for line in &pattern.area {
            out.push_str(&format!("  • {line}\n"));
        }
    }
    let count = pattern.members.len();
    out.push_str(&format!(
        "\nIt produces {count} member{}, each filling its surface:\n",
        if count == 1 { "" } else { "s" }
    ));
    for row in &pattern.members {
        out.push_str(&format!("  • `{}` — {}\n", row.member, row.surface));
    }
    out.push_str("\nAsk `temper explain <member>` for what holds any one of them in place.\n");
    out
}

/// `explain`'s **why** strand — narrate everything that holds `member` in place: the
/// requirements it `satisfies` (each with its authored rationale and the requirement's
/// own `prose`), the default contract its kind binds, and its resolved edges in and out.
/// A read, never a
/// gate — the caller prints this and exits zero on every input, including a name no
/// member bears.
///
/// The edge walk ranges over the **gate's own resolved edge set** — `by_kind` (the
/// by-kind [`Features`] corpus) and `edges` (the declared `[[kind.<name>.relationships]]`
/// set) are the *same* two the `check` arm builds, and `why` runs them through the
/// identical [`graph::resolved_edges`] the gate's `check`/`acyclic`/`degree` range over,
/// folding in `mention_edges` — the already-resolved mention edges `graph::degree` also
/// ranges over — so a member whose only outgoing reference is a mention narrates it
/// rather than reading "it points at no member".
/// So `why`'s edge narration cannot disagree with the gate: a
/// `routes_to` edge the gate resolves is the exact edge `why` narrates, and a member
/// with no resolved edge stays silent. The **containment** family rides the same walk
/// ([`graph::containment_edges`]) and narrates in its own voice — a host contains the
/// embedded members its body composes, a derived incidence rather than a declared
/// field — so a family the gate can count is never one the read leaves unsaid.
///
/// The `roster` is the requirement namespace `check` gates, so a `satisfies` link
/// narrates as filled exactly when a green `check` counts it covered.
#[must_use]
pub fn why(
    custom: &[CustomMember],
    roster: &BTreeMap<String, Requirement>,
    contracts: &BTreeMap<String, Contract>,
    by_kind: &BTreeMap<&str, &[Features]>,
    edges: &[Edge],
    mention_edges: &[ResolvedEdge],
    member: &str,
) -> String {
    let member_index = build_member_index(by_kind);
    why_impl(
        custom,
        roster,
        contracts,
        by_kind,
        edges,
        mention_edges,
        &member_index,
        member,
    )
}

/// Narrate the default contract `kind` binds, and every clause in it **by address** —
/// the same label each clause's findings print, so the author who wants to dial one
/// reads its name here and spells it straight into the dial rather than guessing at it.
///
/// The clause is named, never explained: its predicate and severity are the finding's to
/// state and its guidance's to teach. A kind the caller threaded no contract for narrates
/// the binding alone — a read never gates, so an unmodeled kind is silence, not a finding.
fn narrate_governing_contract(
    out: &mut String,
    contracts: &BTreeMap<String, Contract>,
    kind: &str,
) {
    let _ = writeln!(
        out,
        "Governing default contract: its `{kind}` kind binds the `{kind}` default \
         contract, whose clauses check it.",
    );
    let Some(contract) = contracts.get(kind) else {
        out.push('\n');
        return;
    };
    if let Some(guidance) = &contract.guidance {
        let _ = writeln!(out, "  ‣ {guidance}");
    }
    if contract.clauses.is_empty() {
        let _ = writeln!(
            out,
            "That contract declares no clauses, so nothing about this member's own \
             surface is checked.\n"
        );
        return;
    }
    let _ = writeln!(
        out,
        "Its clauses, by the address each one's findings report under:"
    );
    for clause in &contract.clauses {
        let _ = writeln!(out, "  • `{}`", clause.label);
        // A `when` body clause reports under its own address, so the promise the line
        // above makes — every address a finding here can print — is only kept by
        // listing it too, indented under the guard whose elements it judges.
        if let Predicate::When { body, .. } = &clause.predicate {
            for body_clause in body {
                let _ = writeln!(out, "    ◦ `{}`", body_clause.label);
            }
        }
    }
    out.push('\n');
}

/// `explain`'s **bare-kind** narration — the adopter's authoring entry point for a
/// kind: what it teaches, what shape a document of it takes, and what it hosts. The
/// pre-member counterpart to [`narrate_governing_contract`] — teaching at authoring
/// time (`(clause)`) rather than at a member's own moment of failure,
/// and readable with no member of `name` in the corpus yet.
///
/// Its strands, each present only when the kind declares it:
///
/// * **counsel** — the kind's guidance, its fields' counsel and their cite, marked
///   built-in or authored ([`kind_counsel`]).
/// * **clauses in force** — every clause of the kind's contract with its severity, marked
///   built-in or authored ([`narrate_clauses_in_force`]).
/// * **locus** — where a member of the kind lands ([`narrate_locus`]). Not either/or:
///   a registration kind carries a collection address *and* a locus pair, and the
///   two say different things — the address is where the member keys, the `governs`
///   pair is where the document carrying it is discovered.
/// * **hosting kinds** — the inverse of the hosted-kinds strand: which other kinds admit
///   members of this one ([`hosting_kinds`]). The row cannot say it — a hosted kind's own
///   row looks like any other — so the oracle is a scan over every other row's templates
///   and layout collections.
/// * **address form** — how a reference to a member of the kind is spelled, off
///   [`crate::member_address`]'s grammar: a top-level address for a kind with a locus of
///   its own, a nested address for one authored inside a host.
/// * **layout** — a `content`-declaring kind's regions in declared document order, plus
///   a skeleton document that fits them ([`layout_skeleton`]). The regions are the whole
///   of what [`crate::layout::Layout::read`] admits, so an author who has never seen a
///   member of the kind can still write a document the reader places.
/// * **hosted kinds** — the child kinds the row admits. An **embedded** kind (a
///   path-less `templates` entry, or a layout collection region's `member_kind`) lives
///   in the host's own body and is narrated with the leaves a member of it carries; a
///   **file** child (a `templates` entry carrying a `path`) owns its own unit and is
///   narrated with that path.
///
/// Every strand but hosted kinds renders off the declarations alone, so the whole of it
/// reaches an adopter carrying **no member of the kind at all** — the moment the
/// narration exists for. That promise rests on the caller's `kind_facts`: a built-in
/// kind's row must be there even when the harness declares none, which is why
/// [`explain_target`] lays the embedded built-in lock underneath the committed one.
///
/// A kind declaring none of them narrates a clean "nothing declared" line rather
/// than silence, so an empty result still confirms the kind resolved and was read, not
/// skipped.
fn narrate_kind(
    name: &str,
    contracts: &BTreeMap<String, Contract>,
    kind_facts: &[drift::KindFactRow],
    by_kind: &BTreeMap<&str, &[Features]>,
) -> String {
    let mut out = format!("Kind `{name}`:\n\n");
    let contract = contracts.get(name);
    let facts = kind_facts.iter().find(|row| row.name == name);
    let counsel = kind_counsel(
        facts,
        contract.and_then(|contract| contract.guidance.as_deref()),
        crate::builtin_lock::declarations()
            .kinds
            .iter()
            .find(|row| row.name == name),
    );
    let clauses = contract.map_or(&[][..], |contract| contract.clauses.as_slice());
    let layout = facts.and_then(|row| row.content.as_ref());
    let embedded = facts
        .map(admissibility::admitted_embedded_kinds)
        .unwrap_or_default();
    let file_children: Vec<&drift::TemplateRow> = facts
        .iter()
        .flat_map(|row| row.templates.iter())
        .filter(|template| template.path.is_some())
        .collect();
    let locus = facts.filter(|row| declares_a_locus(row));
    let hosts = hosting_kinds(name, kind_facts);

    if counsel.is_none()
        && clauses.is_empty()
        && layout.is_none()
        && embedded.is_empty()
        && file_children.is_empty()
        && locus.is_none()
        && hosts.is_empty()
    {
        let _ = writeln!(
            out,
            "No authoring guidance is declared for `{name}`, and it declares neither a \
             locus a member of it lands at nor a body layout, hosts no kind and is hosted \
             by none — so nothing here can say where a member lands or how a reference to \
             one is spelled.\n"
        );
        return out;
    }
    if let Some(counsel) = &counsel {
        narrate_counsel(&mut out, counsel);
    }
    narrate_clauses_in_force(&mut out, name, clauses, kind_facts);
    if let Some(row) = locus {
        narrate_locus(&mut out, name, row);
    }
    if let Some(base) = facts.and_then(|row| row.base.as_deref()) {
        let _ = writeln!(
            out,
            "`{name}` is a subkind of `{base}`: it keeps that kind's facts, and a document at \
             its locus is a `{name}` member alone, never a `{base}` one.\n"
        );
    }
    narrate_hosting_kinds(&mut out, name, &hosts);
    narrate_address_form(&mut out, name, locus.is_some(), &hosts);
    if let Some(layout) = layout {
        narrate_layout(&mut out, layout);
    }
    narrate_hosted_kinds(
        &mut out,
        name,
        &embedded,
        &file_children,
        kind_facts,
        by_kind,
    );
    out
}

/// A kind's counsel as `explain` narrates it — the kind's own guidance, its fields', the
/// cite backing them — and whether temper ships it or the program authored it.
struct KindCounsel<'a> {
    guidance: Option<&'a str>,
    fields: &'a BTreeMap<String, String>,
    cite: Option<&'a str>,
    built_in: bool,
}

/// The counsel in force over a kind: the row's own when it declares any, else the shipped
/// row's for a built-in name. A relocation carries only the counsel it declares, so one
/// declaring none still reads its base's here, marked built-in, while its guidance rule
/// projects nothing. Own counsel equal to the shipped row's is the built-in's, imported.
fn kind_counsel<'a>(
    row: Option<&'a drift::KindFactRow>,
    contract_guidance: Option<&'a str>,
    shipped: Option<&'a drift::KindFactRow>,
) -> Option<KindCounsel<'a>> {
    static NO_FIELDS: BTreeMap<String, String> = BTreeMap::new();
    let guidance = row
        .and_then(|row| row.guidance.as_deref())
        .or(contract_guidance);
    let fields = row.map_or(&NO_FIELDS, |row| &row.field_guidance);
    let cite = row.and_then(|row| row.cite.as_deref());
    if guidance.is_some() || !fields.is_empty() {
        let built_in = shipped.is_some_and(|shipped| {
            shipped.guidance.as_deref() == guidance && shipped.field_guidance == *fields
        });
        return Some(KindCounsel {
            guidance,
            fields,
            cite,
            built_in,
        });
    }
    if let Some(shipped) =
        shipped.filter(|shipped| shipped.guidance.is_some() || !shipped.field_guidance.is_empty())
    {
        return Some(KindCounsel {
            guidance: shipped.guidance.as_deref(),
            fields: &shipped.field_guidance,
            cite: shipped.cite.as_deref(),
            built_in: true,
        });
    }
    cite.map(|cite| KindCounsel {
        guidance: None,
        fields,
        cite: Some(cite),
        built_in: false,
    })
}

/// `built-in` for what temper ships, `authored` for what the program declares.
fn provenance(built_in: bool) -> &'static str {
    if built_in { "built-in" } else { "authored" }
}

/// Narrate a kind's counsel under its provenance mark: its own guidance, each counselled
/// field, then the cite backing them.
fn narrate_counsel(out: &mut String, counsel: &KindCounsel<'_>) {
    let _ = writeln!(out, "Its counsel ({}):", provenance(counsel.built_in));
    if let Some(guidance) = counsel.guidance {
        let _ = writeln!(out, "  ‣ {guidance}");
    }
    if !counsel.fields.is_empty() {
        let _ = writeln!(out, "  Its fields' counsel:");
        for (field, guidance) in counsel.fields {
            let _ = writeln!(out, "    • `{field}`: {guidance}");
        }
    }
    if let Some(cite) = counsel.cite {
        let _ = writeln!(out, "  [source: {cite}]");
    }
    out.push('\n');
}

/// Narrate every clause in force over a kind by the address its findings report under,
/// with its severity and whether temper ships it: a clause structurally equal to one in
/// the shipped default contract of the kind or a base it inherits from is built-in, and
/// any other — composed, re-severitied, or the program's own — is authored.
fn narrate_clauses_in_force(
    out: &mut String,
    name: &str,
    clauses: &[crate::contract::Clause],
    kind_facts: &[drift::KindFactRow],
) {
    if clauses.is_empty() {
        let _ = writeln!(out, "No clause is in force over `{name}`.\n");
        return;
    }
    let mut shipped: Vec<crate::contract::Clause> = Vec::new();
    let mut at = Some(name);
    // A base chain cycles only in a malformed lock; the bound fences it.
    for _ in 0..=kind_facts.len() {
        let Some(kind) = at else { break };
        if let Some(contract) = crate::builtin::contract(kind) {
            for clause in contract.clauses {
                if let Predicate::When { body, .. } = &clause.predicate {
                    shipped.extend(body.iter().cloned());
                }
                shipped.push(clause);
            }
        }
        at = kind_facts
            .iter()
            .find(|row| row.name == kind)
            .and_then(|row| row.base.as_deref());
    }
    let mark = |clause: &crate::contract::Clause| {
        let built_in = shipped.iter().any(|candidate| {
            candidate.label == clause.label
                && candidate.severity == clause.severity
                && candidate.predicate == clause.predicate
        });
        format!(
            "`{}` ({}, {})",
            clause.label,
            clause.severity.label(),
            provenance(built_in)
        )
    };
    let _ = writeln!(
        out,
        "The clauses in force over it, each by the address its findings report under:"
    );
    for clause in clauses {
        let _ = writeln!(out, "  • {}", mark(clause));
        if let Predicate::When { body, .. } = &clause.predicate {
            for body_clause in body {
                let _ = writeln!(out, "    ◦ {}", mark(body_clause));
            }
        }
    }
    out.push('\n');
}

/// Whether the row declares anything about **where a member of the kind lands** — the
/// term [`narrate_kind`]'s "nothing declared" guard tests, so a kind whose whole
/// declaration is its locus still narrates rather than falling to the empty line.
///
/// Wider than the locus pair alone: the collection address is the locus of a member
/// that keys inside a host manifest, and the registration channels and commitment class
/// are facts *about* that landing — how a member reaches the session, and whether the
/// document it lands in is committed.
fn declares_a_locus(row: &drift::KindFactRow) -> bool {
    row.locus_root.is_some()
        || !row.locus_glob.is_empty()
        || row.collection_address.is_some()
        || !row.registration.is_empty()
        || row.commitment.is_some()
}

/// Narrate where a member of the kind lands — the strand an adopter with no member of it
/// yet reads first, and the one no corpus read can answer.
///
/// The collection address and the locus pair are **not** alternatives: a registration
/// kind (`hook`) carries both, and they answer different questions. The address says where
/// the member keys — under which key path of the manifest its locus glob names. The
/// locus pair says where the *document* carrying it is discovered, which for a
/// registration kind is the host manifest and for a file-locus kind is the member's own unit. A file-locus kind
/// therefore shows the locus line alone, and neither reading is invented from the
/// other's absence.
fn narrate_locus(out: &mut String, name: &str, row: &drift::KindFactRow) {
    let _ = writeln!(out, "Where a member of it lands:");
    if let (Some(address), Some(manifest)) = (&row.collection_address, row.sole_glob()) {
        let _ = writeln!(
            out,
            "  • keyed at `{}` inside the `{manifest}` manifest — a member of `{name}` is one \
             entry under that key, never a document of its own.",
            address.key_path
        );
    }
    // The pair is presence-coupled in every row a kind lift accepts; a half-declared one
    // still names the half it carries rather than going silent on the whole locus.
    // Each template renders, so a several-template locus names every place it governs.
    let discovered: Vec<String> = match row.locus_root.as_deref() {
        Some(root) if row.locus_glob.is_empty() => vec![format!("{root}/")],
        Some(root) => row
            .locus_glob
            .iter()
            .map(|glob| crate::kind::locus_pattern(root, glob))
            .collect(),
        None => row.locus_glob.clone(),
    };
    let discovered = (!discovered.is_empty()).then(|| discovered.join("` or `"));
    if let Some(discovered) = discovered {
        if row.collection_address.is_some() {
            let _ = writeln!(
                out,
                "  • inside the host document discovered at `{discovered}` — the manifest \
                 the entry above keys into."
            );
        } else {
            let _ = writeln!(
                out,
                "  • in its own document, discovered at `{discovered}`."
            );
        }
    }
    // The lock's recorded resolution, never a re-derivation: explain reads the answer
    // emit placed by.
    for cede in &row.ceded {
        let _ = writeln!(
            out,
            "  • never under `{}`: `{}` holds that claim, the more specific one.",
            cede.pattern, cede.to
        );
    }
    if !row.registration.is_empty() {
        let _ = writeln!(
            out,
            "  • reaching the session on {} — the declared registration channel{} a member \
             of it is read through.",
            backticked(&row.registration),
            crate::display::plural(row.registration.len())
        );
    }
    match row.commitment.as_deref() {
        None => {}
        Some("local") => {
            let _ = writeln!(
                out,
                "  • per-machine and uncommitted (`local`): the kind is declared and \
                 reviewed, a member's document is not."
            );
        }
        Some(other) => {
            let _ = writeln!(out, "  • under the `{other}` commitment class.");
        }
    }
    out.push('\n');
}

/// How a host admits members of the kind it hosts — the two loci a nesting template
/// declares, kept apart because they land a member in different places.
enum Hosting<'a> {
    /// In the host's own body: a path-less `templates` entry, or a layout collection
    /// region naming the kind.
    Embedded,
    /// As a file child at the declared path pattern, relative to the host's own unit.
    File(&'a str),
}

/// One kind that hosts members of the kind being narrated, and how it admits them.
struct HostingKind<'a> {
    /// The hosting kind's name.
    host: &'a str,
    /// Where a member of the hosted kind lands inside it.
    via: Hosting<'a>,
}

/// The kinds that host members of `name` — the **inverse** of
/// [`crate::admissibility::admitted_embedded_kinds`],
/// read off exactly the same two columns, in row order.
///
/// The scan takes path-**bearing** templates as well as path-less ones: a file child is
/// still a hosted member, addressed under its host (`skill:test-skill/supporting-doc/…`)
/// exactly as an embedded value is. Reading only the path-less entries would leave a
/// file-child kind's hosts unnamed and [`narrate_address_form`] with nothing to spell.
///
/// A row naming itself is skipped: a self-hosting kind's members must still root
/// somewhere, so it is no evidence about the top-level form.
fn hosting_kinds<'a>(name: &str, kind_facts: &'a [drift::KindFactRow]) -> Vec<HostingKind<'a>> {
    let mut hosts: Vec<HostingKind<'a>> = Vec::new();
    for row in kind_facts.iter().filter(|row| row.name != name) {
        let templated = row
            .templates
            .iter()
            .find(|template| template.kind == name)
            .map(|template| match template.path.as_deref() {
                Some(path) => Hosting::File(path),
                None => Hosting::Embedded,
            });
        let via = templated.or_else(|| {
            row.content.as_ref().and_then(|content| {
                content
                    .regions
                    .iter()
                    .any(|region| region.member_kind.as_deref() == Some(name))
                    .then_some(Hosting::Embedded)
            })
        });
        if let Some(via) = via {
            hosts.push(HostingKind {
                host: &row.name,
                via,
            });
        }
    }
    hosts
}

/// Narrate the kinds that host members of `name`. Silent when none do — a top-level kind
/// has no host strand, not an empty heading.
fn narrate_hosting_kinds(out: &mut String, name: &str, hosts: &[HostingKind<'_>]) {
    if hosts.is_empty() {
        return;
    }
    let _ = writeln!(
        out,
        "Kinds that host it — a member of `{name}` is authored inside a member of one of \
         these:"
    );
    for host in hosts {
        match host.via {
            Hosting::Embedded => {
                let _ = writeln!(
                    out,
                    "  • `{}` — embedded in the host's own body.",
                    host.host
                );
            }
            Hosting::File(path) => {
                let _ = writeln!(
                    out,
                    "  • `{}` — as a file child, at `{path}` under the host's unit.",
                    host.host
                );
            }
        }
    }
    out.push('\n');
}

/// Narrate how a reference to a member of the kind is spelled — the second line an adopter
/// with no member yet needs, and the one that decides whether an authored reference
/// resolves at all.
///
/// Both forms come from [`crate::member_address`], the grammar's one home, rather than a
/// second hand-spelling here: a top-level member takes its kind's own
/// `<kind>:<name>` address, a hosted one the `<host-address>/<kind>/<key>` form —
/// an embedded value and a nested-file child alike, since a file child's declaration row
/// carries the same host-qualified address an embedded member's does.
///
/// A kind that is both (a locus of its own *and* a host) spells both, rather than the
/// narration arbitrating between two true forms; a kind that is neither spells none,
/// because nothing declared says what a reference to it would look like.
fn narrate_address_form(out: &mut String, name: &str, has_locus: bool, hosts: &[HostingKind<'_>]) {
    if !has_locus && hosts.is_empty() {
        return;
    }
    let _ = writeln!(out, "How a reference to a member of it is spelled:");
    if has_locus {
        let _ = writeln!(
            out,
            "  • `{}` — its own top-level address: the kind, then the member's identity.",
            member_address::host_address(name, "<name>")
        );
    }
    if !hosts.is_empty() {
        let _ = writeln!(
            out,
            "  • `{}` — under the host member's own `<kind>:<name>` address, then this \
             kind and the member's key among its host's members of it.",
            member_address::nested_address("<host-address>", name, "<key>")
        );
    }
    out.push('\n');
}

/// Narrate a `content`-declaring kind's layout: its regions in declared document order,
/// then a skeleton document that fits them.
///
/// Two truths the region list states because only the reader knows them: the document's
/// preamble binds to the **first** verbatim prose region wherever that region is
/// declared (a later one reads empty), and a heading-bound region takes the *next*
/// unconsumed top-level heading whatever its title — the layout never names a heading.
fn narrate_layout(out: &mut String, layout: &drift::LayoutRow) {
    if layout.regions.is_empty() {
        let _ = writeln!(
            out,
            "Its body is a declared layout that declares no region: a member's document \
             admits no heading at all, and no region reads its prose.\n"
        );
        return;
    }
    let _ = writeln!(
        out,
        "Its body is a declared layout, read as these regions in declared document order:"
    );
    let mut preamble_taken = false;
    for (index, region) in layout.regions.iter().enumerate() {
        let position = index + 1;
        match region.region.as_str() {
            "prose" => {
                if let Some(import) = &region.import {
                    let _ = writeln!(
                        out,
                        "  {position}. prose — the contents of `{import}`, spliced in at \
                         emit; nothing is authored here."
                    );
                } else if preamble_taken {
                    let _ = writeln!(
                        out,
                        "  {position}. prose — reads empty: the preamble binds to the \
                         first verbatim prose region, which an earlier one already took."
                    );
                } else {
                    preamble_taken = true;
                    let _ = writeln!(
                        out,
                        "  {position}. prose — the document's preamble, verbatim: the \
                         span before its first heading, wherever this region is declared."
                    );
                }
            }
            "field" => {
                // A `field` row with no `slot` is refused when the lock lifts it
                // (`kind::layout_region_from_row`), so the fallback names the malformed
                // row rather than inventing a slot for it.
                let slot = region.slot.as_deref().unwrap_or("<no slot declared>");
                let _ = writeln!(
                    out,
                    "  {position}. field `{slot}` — the next top-level heading, whatever \
                     its title; its span fills the `{slot}` slot."
                );
            }
            "collection" => {
                let member_kind = region
                    .member_kind
                    .as_deref()
                    .unwrap_or("<no member kind declared>");
                let keying = match region.key.as_deref() {
                    None => "keyed by its slugged heading".to_string(),
                    Some(key) => format!(
                        "keyed by the span under its own `{key}` sub-heading, which a \
                         retitle leaves untouched"
                    ),
                };
                let _ = writeln!(
                    out,
                    "  {position}. collection of `{member_kind}` — the next top-level \
                     heading, whatever its title; each child heading under it is one \
                     `{member_kind}` member, {keying}."
                );
            }
            other => {
                let _ = writeln!(
                    out,
                    "  {position}. `{other}` — a region primitive outside the three this \
                     read narrates."
                );
            }
        }
    }
    let _ = writeln!(out, "\nA document that fits it:\n");
    for line in layout_skeleton(&layout.regions) {
        if line.is_empty() {
            out.push('\n');
        } else {
            let _ = writeln!(out, "    {line}");
        }
    }
    out.push('\n');
}

/// The skeleton document a layout's `regions` admit — the scaffold an author fills in,
/// with every position the reader binds marked and nothing invented.
///
/// Headings are placeholders because a layout declares none: a region binds the next
/// heading whatever its title, so the skeleton can only say *that* a heading belongs
/// there. The preamble leads whatever position its region takes — it is the span before
/// the first heading, which is where the reader looks for it regardless.
fn layout_skeleton(regions: &[drift::LayoutRegionRow]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if regions
        .iter()
        .any(|region| region.region == "prose" && region.import.is_none())
    {
        lines.push("<the preamble — verbatim prose, before any heading>".to_string());
        lines.push(String::new());
    }
    for region in regions {
        match region.region.as_str() {
            "field" => {
                let slot = region.slot.as_deref().unwrap_or("<slot>");
                lines.push("# <heading>".to_string());
                lines.push(format!("<the span filling the `{slot}` field>"));
                lines.push(String::new());
            }
            "collection" => {
                let member_kind = region.member_kind.as_deref().unwrap_or("<member kind>");
                lines.push("# <heading>".to_string());
                lines.push("## <heading>".to_string());
                if let Some(key) = region.key.as_deref() {
                    lines.push(format!("### {key}"));
                    lines.push(format!(
                        "<one `{member_kind}` member, keyed by this span; its other \
                         sub-headings are its leaves>"
                    ));
                } else {
                    lines.push(format!(
                        "<one `{member_kind}` member; its own sub-headings are its leaves>"
                    ));
                }
                lines.push(String::new());
            }
            _ => {}
        }
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

/// Narrate the child kinds a host admits: the embedded ones with the leaves a member of
/// each carries, then the file children with the path their units sit at. Silent when
/// the kind hosts neither — a kind that nests nothing has no strand, not an empty
/// heading.
///
/// Two sources answer "what leaves", and the declaration outranks the corpus:
/// the child's own `kind` row carries a leaf set derived at emit from the member value
/// type — *the type is the declaration* — so where the row declares one it is rendered
/// whether or not a member exists, which is the whole point: an adopter reads what a
/// child carries before authoring one. Where the row declares none, the fallback is the
/// union of what the members of it in this surface carry today, read off `by_kind` — the
/// same corpus the gate ranges over, whose embedded entries are both of that corpus's
/// contributors: the lock's `nested_member` rows lifted leaf-by-leaf into fields, and the
/// members a host kind's own read composed
/// ([`crate::compose::embedded_features_by_kind_with_composed`]), never a second read of
/// the lock.
fn narrate_hosted_kinds(
    out: &mut String,
    name: &str,
    embedded: &[&str],
    file_children: &[&drift::TemplateRow],
    kind_facts: &[drift::KindFactRow],
    by_kind: &BTreeMap<&str, &[Features]>,
) {
    if !embedded.is_empty() {
        let _ = writeln!(
            out,
            "Kinds it hosts in its own body — a member of `{name}` admits these, and no \
             other:"
        );
        for kind in embedded {
            let declared = kind_facts
                .iter()
                .find(|row| row.name == *kind)
                .map(|row| row.leaves.as_slice())
                .filter(|leaves| !leaves.is_empty());
            if let Some(declared) = declared {
                let _ = writeln!(
                    out,
                    "  • `{kind}` — the leaves a member of it carries: {}",
                    backticked(declared)
                );
                continue;
            }
            let leaves = corpus_leaves(by_kind, kind);
            if leaves.is_empty() {
                let _ = writeln!(
                    out,
                    "  • `{kind}` — no member of it is in this surface yet, so it carries \
                     no leaf to show."
                );
            } else {
                let _ = writeln!(
                    out,
                    "  • `{kind}` — the leaves its members carry today: {}",
                    backticked(&leaves)
                );
            }
        }
        out.push('\n');
    }
    if !file_children.is_empty() {
        let _ = writeln!(
            out,
            "Kinds it hosts as file children — each owns its own unit, under that of a \
             member of `{name}`:"
        );
        for template in file_children {
            let path = template.path.as_deref().unwrap_or("<no path declared>");
            let _ = writeln!(out, "  • `{}` — at `{path}`", template.kind);
        }
        out.push('\n');
    }
}

/// A comma-separated inline list of code-spanned names — the one spelling every
/// narrated name set takes.
pub(crate) fn backticked(names: &[String]) -> String {
    names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Every leaf name the members of `kind` in this surface carry, deduplicated and
/// sorted — the fields an embedded member's `nested_member` row lifted into.
fn corpus_leaves(by_kind: &BTreeMap<&str, &[Features]>, kind: &str) -> Vec<String> {
    let mut leaves: Vec<String> = by_kind
        .get(kind)
        .into_iter()
        .flat_map(|members| members.iter())
        .flat_map(|features| features.fields.keys().cloned())
        .collect();
    leaves.sort();
    leaves.dedup();
    leaves
}

/// Implementation of [`why`] using a pre-built member index.
#[must_use]
#[allow(clippy::too_many_arguments)]
fn why_impl(
    custom: &[CustomMember],
    roster: &BTreeMap<String, Requirement>,
    contracts: &BTreeMap<String, Contract>,
    by_kind: &BTreeMap<&str, &[Features]>,
    edges: &[Edge],
    mention_edges: &[ResolvedEdge],
    member_index: &BTreeMap<&str, Vec<(&str, &Features)>>,
    member: &str,
) -> String {
    let walk = graph::resolved_edges(edges, by_kind);
    let mut resolved = walk.resolved;
    let (resolved_mentions, dangling_mentions) =
        graph::partition_mentions(mention_edges, by_kind, roster);
    resolved.extend(resolved_mentions);
    // The derived containment family, off the same walk the gate's `degree` counts
    // — kept beside the resolved set rather than folded into it,
    // because containment is an incidence a body composes, never a reference field an
    // author declared, and the two narrate in different voices.
    let containment = walk.containment;

    let mut matches: Vec<Member> = members(custom)
        .into_iter()
        .filter(|m| m.id == member)
        .collect();
    if let Some(indexed_members) = member_index.get(member) {
        for (kind, features) in indexed_members {
            if !matches.iter().any(|m| m.kind == *kind) {
                matches.push(Member {
                    kind: kind.to_string(),
                    id: member.to_string(),
                    satisfies: features
                        .satisfies
                        .iter()
                        .cloned()
                        .map(Satisfies::new)
                        .collect(),
                });
            }
        }
    }

    if matches.is_empty() {
        return format!(
            "No member named `{member}` is in the surface. `why` reads the authored \
             surface's members; check the name.\n"
        );
    }

    let mut out = String::new();
    for (index, member_obj) in matches.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        why_one(
            &mut out,
            member_obj,
            roster,
            contracts,
            &resolved,
            &containment,
            &dangling_mentions,
        );
    }
    out
}

/// Name either endpoint of an edge in `why`'s voice, one species at a time. The species
/// is the graph's ([`graph::node_species`], the one classifier), so the narration cannot
/// come to disagree with the gate about what a node is; the *wording* is `explain`'s, and
/// it is the vocabulary `specs/model/contract.md` ("Read verbs") already enumerates — a
/// member, a requirement, a leaf.
///
/// Only a member carries a kind to name, so only a member reads `` `id` (kind) ``. The
/// two reserved nodes are named by species instead: the reserved embedded-leaf kind is
/// a marker distinct from every artifact kind, and spelling it in the kind slot would
/// tell a reader the surface declares a kind called `embedded`.
fn narrate_node(node: &graph::Node) -> String {
    let (kind, id) = node;
    match graph::node_species(node) {
        graph::NodeSpecies::Member => format!("`{id}` ({kind})"),
        graph::NodeSpecies::Requirement => format!("requirement `{id}`"),
        graph::NodeSpecies::EmbeddedLeaf => format!("leaf `{id}`"),
    }
}

/// Narrate one matched member into `out` — the full forward walk for a single
/// `(kind, id)` node.
fn why_one(
    out: &mut String,
    member: &Member,
    roster: &BTreeMap<String, Requirement>,
    contracts: &BTreeMap<String, Contract>,
    resolved: &[ResolvedEdge],
    containment: &[ResolvedEdge],
    dangling_mentions: &[ResolvedEdge],
) {
    let _ = writeln!(
        out,
        "Member `{}` ({}) — everything that holds it in place:\n",
        member.id, member.kind
    );

    // Forward walk: the requirements this member fills, each with its authored
    // rationale and the requirement's own `prose`.
    if member.satisfies.is_empty() {
        let _ = writeln!(
            out,
            "It fills no requirements — it opts into no `satisfies` link, so it is \
             governed by its kind's default contract alone.\n"
        );
    } else {
        let _ = writeln!(out, "Requirements it satisfies:");
        for satisfies in &member.satisfies {
            narrate_filled(out, satisfies, roster);
        }
        out.push('\n');
    }

    narrate_governing_contract(out, contracts, &member.kind);

    // The edges in and out — the member's node in the **gate's resolved edge set**
    // (`crate::graph::resolved_edges`), not a private re-derivation.
    // A dangling declared reference resolves to no node, so it appears in neither list —
    // route resolution is the gate's finding to report, not `why`'s. A dangling *mention*
    // is narrated below its own way: the gate's `route_mentions` verdict, surfaced as
    // teaching rather than silently dropped.
    let node: (String, String) = (member.kind.clone(), member.id.clone());

    // A fill claim's arc is narrated above, by the requirement it fills.
    let outgoing: Vec<&ResolvedEdge> = resolved
        .iter()
        .filter(|edge| edge.from == node && edge.field != crate::kind::SATISFIES_EDGE_FIELD)
        .collect();
    let contains: Vec<&ResolvedEdge> = containment
        .iter()
        .filter(|edge| edge.from == node)
        .collect();
    if outgoing.is_empty() && contains.is_empty() {
        let _ = writeln!(
            out,
            "Edges out: it points at no member (it declares no resolved reference and its \
             body composes none)."
        );
    } else {
        let _ = writeln!(
            out,
            "Edges out (the resolved references it declares and the members its body \
             composes, the exact set the gate ranges over):"
        );
        for edge in outgoing {
            let _ = writeln!(
                out,
                "  • it points at {} via its `{}` field",
                narrate_node(&edge.to),
                edge.field
            );
        }
        // Containment's own voice: the incidence is derived from the kinds this host
        // admits and the members its body composes, so naming a field here would name a
        // declaration no author wrote.
        for edge in contains {
            let _ = writeln!(
                out,
                "  • it contains {} — an embedded member its body composes",
                narrate_node(&edge.to)
            );
        }
    }

    // Dangling mentions out: a deferred mention whose target is absent from the discovered
    // corpus. It fired the gate's `root.resolves` finding, so it reads as dangling here, not
    // as a resolved edge.
    for edge in dangling_mentions.iter().filter(|edge| edge.from == node) {
        let _ = writeln!(
            out,
            "  • it mentions {}, which resolves to nothing in the surface — a \
             dangling mention `check` reports.",
            narrate_node(&edge.to)
        );
    }

    let incoming: Vec<&ResolvedEdge> = resolved.iter().filter(|edge| edge.to == node).collect();
    let contained_by: Vec<&ResolvedEdge> =
        containment.iter().filter(|edge| edge.to == node).collect();
    if incoming.is_empty() && contained_by.is_empty() {
        let _ = writeln!(out, "Edges in: no member points at it.");
    } else {
        let _ = writeln!(
            out,
            "Edges in (the resolved references that point at it and the host whose body \
             composes it):"
        );
        for edge in incoming {
            if edge.field == crate::kind::SATISFIES_EDGE_FIELD {
                let _ = writeln!(
                    out,
                    "  • {} satisfies it — it opts in via its `satisfies` link",
                    narrate_node(&edge.from)
                );
                continue;
            }
            let _ = writeln!(
                out,
                "  • {} points at it via its `{}` field",
                narrate_node(&edge.from),
                edge.field
            );
        }
        for edge in contained_by {
            let _ = writeln!(
                out,
                "  • {} contains it — its body composes this member",
                narrate_node(&edge.from)
            );
        }
    }
}

/// Narrate one `satisfies` link of a member's forward walk: the requirement it fills,
/// its authored rationale, and — resolving the link — the requirement's own `prose`
/// and whether it is required, or that the link dangles when no such requirement is
/// declared (the same referential fault [`crate::coverage`] gates, surfaced as teaching).
fn narrate_filled(out: &mut String, satisfies: &Satisfies, roster: &BTreeMap<String, Requirement>) {
    let rationale = satisfies.rationale.as_deref().map_or_else(
        || "no rationale authored".to_string(),
        |r| format!("\"{r}\""),
    );
    let _ = writeln!(out, "  • `{}` — {rationale}", satisfies.requirement);

    match roster.get(&satisfies.requirement) {
        Some(requirement) => {
            if let Some(prose) = &requirement.prose {
                let _ = writeln!(out, " It means: \"{prose}\".");
            }
            let obligation = if requirement.required {
                "It is required — at least one member must fill it."
            } else {
                "It is advisory — leaving it unfilled never gates."
            };
            let _ = writeln!(out, "      {obligation}");
        }
        None => {
            let _ = writeln!(
                out,
                "      This link dangles: no requirement `{}` is declared, so it is a \
                 silent no-op the gate reports.",
                satisfies.requirement
            );
        }
    }
}

/// `explain`'s **impact** strand at **member grain** — narrate the deterministic **blast
/// radius** of removing or renaming `target`: the graph
/// payoff promised, given a verb. Three strands, each read off the graph
/// data `check` already carries — no second build, no new engine semantics:
///
/// 1. **Requirements left unfilled** — a requirement `target` satisfies whose *only*
///    satisfier is `target`, so removing it drops coverage to zero (an error for a
///    `required` one, silent for an advisory).
/// 2. **Directive edges left unbacked** — an `@import` from another member that
///    resolves to `target`'s file; removing the file leaves that import backing
///    nothing, the silent-context-loss class made author-time.
/// 3. **Reachability that dies with it** — a member live now only because `target`
///    references or imports it (its own registration dead); removing `target` unreaches
///    it ([`graph::reachability_orphaned`], the same closure over the same arc set the
///    gate's `reachable` runs).
///
/// `target` is a member address — a bare name, or a nested member's own
/// `<host-address>/<kind>/<key>` identity. [`resolve`] settles the grain by the address
/// grammar, so a leaf address lands on [`impact_leaf`] and never arrives here; either
/// member spelling resolves by one `member_index` lookup, the index keying on
/// `Features::id`, which *is* the whole address.
///
/// A read, never a gate: the caller prints this and exits zero on every input, a name no
/// member bears included. `roster` is the namespace `check` gates; `by_kind`,
/// `registrations`, `resolved_edges`, `repo_files`, and `directive_edges` are the exact
/// graph inputs the
/// gate's predicates range over, so the read cannot disagree with a
/// green `check`.
#[must_use]
#[allow(clippy::too_many_arguments)]
fn impact_impl(
    roster: &BTreeMap<String, Requirement>,
    requirement_kinds: &BTreeSet<String>,
    by_kind: &BTreeMap<&str, &[Features]>,
    registrations: &BTreeMap<&str, Vec<Registration>>,
    resolved_edges: &[ResolvedEdge],
    repo_files: &[String],
    gated: &graph::AbsenceGated,
    directive_edges: &[ResolvedEdge],
    member_index: &BTreeMap<&str, Vec<(&str, &Features)>>,
    target: &str,
) -> String {
    let matches: Vec<(&str, &Features)> = member_index
        .get(target)
        .map(|v| v.iter().map(|(k, f)| (*k, *f)).collect())
        .unwrap_or_default();

    if matches.is_empty() {
        return format!(
            "No member named `{target}` is in the surface. `impact` reads the authored \
             surface's members; check the name.\n"
        );
    }

    let mut out = String::new();
    for (index, (kind, features)) in matches.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        impact_one_impl(
            &mut out,
            kind,
            features,
            roster,
            requirement_kinds,
            by_kind,
            registrations,
            resolved_edges,
            repo_files,
            gated,
            directive_edges,
        );
    }
    out
}

/// Resolve a parsed leaf address against the lock's **serialized nested-member leaves**
/// ([`Features::embedded_leaves`]) — the tier-1, offline read the leaf-grain `impact` stands
/// on. Returns the matched leaf's outer kind and authored value, or `None` when no
/// member's nested member carries that `(kind, key, child-path)`. Ranges over every
/// outer kind's members, since a leaf may live in any nested-member-bearing kind.
pub fn resolve_leaf<'a>(
    by_kind: &BTreeMap<&str, &'a [Features]>,
    parsed: &ParsedLeaf<'_>,
) -> Option<(String, &'a str)> {
    // Two head spellings resolve. A member's own id answers the `features.id` test: a
    // **nested** member's id *is* its whole host-qualified address (`crate::compose`'s
    // `host_qualified`), which is what the SDK's leaf writer heads today, and a lock
    // committed before that writer heads a top-level member's bare id. The
    // `parse_host_address` branch below carries the canonical top-level head
    // `<kind>:<name>`, which that bare id used to share. Cut once, ahead of the scan —
    // the head is the same for every member — and cut by the grammar's own reader, so
    // which member a head names is the reading every other consumer of the address gets.
    if parsed.member == member_address::ROOT_HOST {
        let value = root_hosted_leaves(by_kind, parsed.kind, parsed.key)
            .into_iter()
            .find_map(|(child_path, value)| (child_path == parsed.child_path).then_some(value))?;
        return Some((member_address::ROOT_HOST.to_string(), value));
    }
    let qualified = member_address::parse_host_address(parsed.member);
    for (&outer_kind, members) in by_kind {
        for features in *members {
            let named = features.id == parsed.member
                || qualified.is_some_and(|(kind, name)| kind == outer_kind && name == features.id);
            if !named {
                continue;
            }
            for (address, value) in features.embedded_leaves() {
                if address.kind == parsed.kind
                    && address.key == parsed.key
                    && address.child_path == parsed.child_path
                {
                    return Some((outer_kind.to_string(), value));
                }
            }
        }
    }
    None
}

/// `explain`'s **impact** strand at a leaf address — narrate a nested member's leaf at
/// **leaf grain**:
/// resolve the
/// leaf against the lock's serialized nested-member leaves, then report its **citations separately
/// from fallout**. A leaf is obligation-free — its
/// citations neither gate nor block a rewrite — so the fallout line states exactly that,
/// distinct from the citation list a join/reachability member-grain report would carry.
///
/// A read, never a gate: an ill-formed or unresolved address is narrated plainly and the
/// caller still exits zero (the read family is never the gate).
fn impact_leaf(
    by_kind: &BTreeMap<&str, &[Features]>,
    citations: &[Citation],
    target: &str,
) -> String {
    let Some(parsed) = parse_leaf_address(target) else {
        return format!(
            "`{target}` is not a well-formed leaf address. A leaf address is \
             `<member>/<kind>/<key>/<child-path>` — the member, the nested member's kind and \
             key, and the child path within it (`chosen`, or `rejected.baked-projection.because`).\n"
        );
    };

    let Some((outer_kind, value)) = resolve_leaf(by_kind, &parsed) else {
        return format!(
            "No leaf `{target}` is in the surface's serialized nested-member leaves. `impact` \
             reads leaf grain off the lock's serialized nested members — check the member, \
             kind, key, and child path; a document carrying no nested members is not \
             represented at leaf grain.\n"
        );
    };

    let ParsedLeaf {
        member,
        kind,
        key,
        child_path,
    } = parsed;

    let mut out = String::new();
    let _ = writeln!(out, "Leaf `{target}` ({outer_kind}) — leaf grain:\n");
    let _ = writeln!(
        out,
        "It is the `{child_path}` leaf of the `{kind}` member `{key}` in member `{member}`.",
    );
    let _ = writeln!(out, "Authored value: \"{value}\"\n");

    // Citations — the declared one-way edges naming this leaf, resolution-checked (we only
    // reach here for a leaf that resolves) and obligation-free. Reported *separately* from
    // fallout: a citation is never fallout. The shared
    // helper is reused by `context` at the same grain.
    narrate_citers(&mut out, citations, member, kind, key, child_path);
    out.push('\n');

    // Fallout — a leaf carries none: deleting or rewording it is never blocked by its
    // citations, the whole point of the obligation-free annotation class.
    let _ = writeln!(
        out,
        "Fallout: none — a leaf is obligation-free. Deleting or rewording it is never \
         blocked by its citations; the citer is told (`45-governance.md`, address grain), \
         which is the point."
    );
    out.push('\n');

    // Coverage — the leaf-grain answer names what it cannot see: the disclosure ships WITH the found answer, not only in the
    // not-found error, so an incomplete answer never wears complete clothes.
    disclose_coverage(&mut out, by_kind);

    out
}

/// Select citations matching a predicate — the shared filter both `narrate_citers` and
/// `context_member_one_impl` use to identify relevant citations. Extracted so the two call sites
/// cannot disagree on what cites a leaf or member, exactly as the edge walk shares the
/// gate's resolved set.
fn select_citers<F>(citations: &[Citation], predicate: F) -> Vec<&Citation>
where
    F: Fn(&Citation) -> bool,
{
    citations
        .iter()
        .filter(|citation| predicate(citation))
        .collect()
}

/// Narrate the **citations** naming a leaf — the declared one-way edges (obligation-free,
/// resolution-checked) both `impact` and `context` report at leaf grain.
/// Shared so the two verbs cannot disagree on
/// what cites a leaf, exactly as the edge walk shares the gate's resolved set.
fn narrate_citers(
    out: &mut String,
    citations: &[Citation],
    member: &str,
    kind: &str,
    key: &str,
    child_path: &str,
) {
    let citers = select_citers(citations, |citation| {
        citation.target.member == member
            && citation.target.kind == kind
            && citation.target.key == key
            && citation.target.child_path == child_path
    });
    if citers.is_empty() {
        let _ = writeln!(
            out,
            "Citations (declared one-way edges that name this leaf — obligation-free): none \
             — no member cites it."
        );
    } else {
        let _ = writeln!(
            out,
            "Citations (declared one-way edges that name this leaf — obligation-free):"
        );
        for citation in citers {
            let _ = writeln!(
                out,
                "  • `{}` ({}) cites it — a resolved citation, obligation-free.",
                citation.from, citation.from_kind
            );
        }
    }
}

/// Append the shared **coverage disclosure** every leaf-grain answer closes with:
/// the count of members carrying no serialized nested-member leaves —
/// the documents that carry no nested members a leaf-grain read cannot represent. Under
/// the gradient a mixed-posture corpus is the standing state, not an edge case, so an
/// answer hiding its blind spot erodes the verb exactly as a false gate-block erodes the
/// gate. Shared by `impact`'s and `context`'s leaf-grain answers, so the
/// disclosure is one wording that ships WITH the verb, never after.
fn disclose_coverage(out: &mut String, by_kind: &BTreeMap<&str, &[Features]>) {
    let leafless = by_kind
        .values()
        .flat_map(|members| members.iter())
        .filter(|features| features.embedded_leaves().is_empty())
        .count();
    let (noun, verb) = if leafless == 1 {
        ("document", "carries")
    } else {
        ("documents", "carry")
    };
    let _ = writeln!(
        out,
        "Coverage: {leafless} {noun} {verb} no nested members — not represented at leaf grain \
         (carrying no serialized nested-member leaves)."
    );
}

/// Narrate a nested member's leaf neighborhood: its nested-member slot and authored
/// value, its **siblings** (the other leaves of the same nested member), the members
/// that **cite** it, and the requirements its member **satisfies** — then the shared
/// coverage disclosure. Resolved against the lock's serialized nested-member leaves
/// exactly as [`impact_leaf`] resolves them, so the two verbs agree on what a leaf's
/// neighborhood is.
fn context_leaf(
    by_kind: &BTreeMap<&str, &[Features]>,
    citations: &[Citation],
    member_index: &BTreeMap<&str, Vec<(&str, &Features)>>,
    address: &str,
) -> String {
    let Some(parsed) = parse_leaf_address(address) else {
        return format!(
            "`{address}` is not a well-formed leaf address. A leaf address is \
             `<member>/<kind>/<key>/<child-path>` — the member, the nested member's kind and \
             key, and the child path within it (`chosen`, or `rejected.baked-projection.because`).\n"
        );
    };

    let Some((outer_kind, value)) = resolve_leaf(by_kind, &parsed) else {
        return format!(
            "No leaf `{address}` is in the surface's serialized nested-member leaves. \
             `context` reads leaf grain off the lock's serialized nested members — check the \
             member, kind, key, and child path; a document carrying no nested members is not \
             represented at leaf grain.\n"
        );
    };

    let ParsedLeaf {
        member,
        kind,
        key,
        child_path,
    } = parsed;

    let mut out = String::new();
    let _ = writeln!(
        out,
        "Leaf `{address}` ({outer_kind}) — its declared neighborhood:\n"
    );
    let _ = writeln!(
        out,
        "Nested-member slot: the `{child_path}` leaf of the `{kind}` member `{key}` in member `{member}`."
    );
    let _ = writeln!(out, "Authored value: \"{value}\"\n");

    // Siblings — the other leaves of the same nested member (same member, kind, key),
    // the co-resident context an author editing this leaf wants beside it.
    let siblings = sibling_leaves(by_kind, member, kind, key, child_path);
    if siblings.is_empty() {
        let _ = writeln!(
            out,
            "Siblings: none — it is the only leaf of the `{kind}` member `{key}`."
        );
    } else {
        let _ = writeln!(
            out,
            "Siblings (the other leaves of the `{kind}` member `{key}`):"
        );
        for (sibling_path, sibling_value) in siblings {
            let _ = writeln!(out, "  • `{sibling_path}` — \"{sibling_value}\"");
        }
    }
    out.push('\n');

    // Citers — the same declared one-way edges `impact` reports at leaf grain (shared helper).
    narrate_citers(&mut out, citations, member, kind, key, child_path);
    out.push('\n');

    // Satisfied requirements — the demands the member the leaf lives in opts into filling.
    narrate_satisfied_impl(&mut out, member_index, member);
    out.push('\n');

    // Coverage — the leaf-grain answer names what it cannot see, shipping WITH the verb.
    disclose_coverage(&mut out, by_kind);

    out
}

/// `explain`'s **context** strand at **member grain** — emit the **declared
/// neighborhood** of `member`: the nested members it carries, the members that cite any
/// of its leaves, and the requirements it satisfies — the pre-edit context bundle for
/// the primary author. Consumes only the lock's serialized nested-member leaves
/// (`by_kind`) and declared citations: offline, tier-1, no runtime.
///
/// `member` is a member address — a bare name, or a nested member's own
/// `<host-address>/<kind>/<key>` identity. [`resolve`] settles the grain by the address
/// grammar, so a leaf address lands on [`context_leaf`] and never arrives here. Both
/// arms are leaf-grain-aware answers, so both close with the shared
/// [`disclose_coverage`] — a mixed-posture corpus is the standing state, and an answer
/// hiding what it cannot see erodes the verb.
///
/// A read, never a gate: an unresolved address is narrated plainly and the caller still
/// exits zero.
fn context_member_impl(
    by_kind: &BTreeMap<&str, &[Features]>,
    citations: &[Citation],
    member_index: &BTreeMap<&str, Vec<(&str, &Features)>>,
    member: &str,
) -> String {
    let matches: Vec<(&str, &Features)> = member_index
        .get(member)
        .map(|v| v.iter().map(|(k, f)| (*k, *f)).collect())
        .unwrap_or_default();

    if matches.is_empty() {
        return format!(
            "No member named `{member}` is in the surface. `context` reads the authored \
             surface's members; check the name.\n"
        );
    }

    let mut out = String::new();
    for (index, (kind, features)) in matches.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        context_member_one_impl(&mut out, kind, features, citations, member_index);
    }

    disclose_coverage(&mut out, by_kind);

    out
}

/// Narrate one matched member's declared neighborhood: its nested members, citers, and
/// satisfied requirements. Called by [`context_member_impl`].
fn context_member_one_impl(
    out: &mut String,
    kind: &str,
    features: &Features,
    citations: &[Citation],
    member_index: &BTreeMap<&str, Vec<(&str, &Features)>>,
) {
    let _ = writeln!(
        out,
        "Member `{}` ({kind}) — its declared neighborhood:\n",
        features.id
    );

    if features.nested_members.is_empty() {
        let _ = writeln!(
            out,
            "Nested members: none — it carries no nested member, so it holds no leaf at leaf \
             grain."
        );
    } else {
        let _ = writeln!(out, "Nested members (the embedded members it carries):");
        for nested in &features.nested_members {
            let fields: Vec<String> = nested
                .addressed_leaves()
                .into_iter()
                .map(|(child_path, _)| child_path)
                .collect();
            let _ = writeln!(
                out,
                "  • `{}` member `{}` — leaves: {}",
                nested.kind,
                nested.key,
                fields.join(", ")
            );
        }
    }
    out.push('\n');

    let citers = select_citers(citations, |citation| citation.target.member == features.id);
    if citers.is_empty() {
        let _ = writeln!(
            out,
            "Citations (declared one-way edges naming any of its leaves — obligation-free): none \
             — no member cites it."
        );
    } else {
        let _ = writeln!(
            out,
            "Citations (declared one-way edges naming any of its leaves — obligation-free):"
        );
        for citation in citers {
            let target = &citation.target;
            let _ = writeln!(
                out,
                "  • `{}` ({}) cites `{}/{}/{}/{}` — a resolved citation, obligation-free.",
                citation.from,
                citation.from_kind,
                target.member,
                target.kind,
                target.key,
                target.child_path
            );
        }
    }
    out.push('\n');

    narrate_satisfied_impl(out, member_index, &features.id);
}

/// Narrate the requirement `name` as the root's nested member: the kind it is a member
/// of (a subkind's own name, or `requirement`), its address, and each leaf its row
/// carries — a subkind's own fields, at the address a leaf read takes. Silent when no
/// requirement kind's member carries the name (a lock an older engine wrote).
fn narrate_requirement_leaves(
    out: &mut String,
    by_kind: &BTreeMap<&str, &[Features]>,
    requirement_kinds: &BTreeSet<String>,
    name: &str,
) {
    for kind in requirement_kinds {
        let address = member_address::nested_address(member_address::ROOT_HOST, kind, name);
        let held = by_kind
            .get(kind.as_str())
            .is_some_and(|members| members.iter().any(|features| features.id == address));
        if !held {
            continue;
        }
        let _ = writeln!(out, "  A member of kind `{kind}`, at `{address}`.");
        let leaves = root_hosted_leaves(by_kind, kind, name);
        if leaves.is_empty() {
            let _ = writeln!(
                out,
                "  Leaves: none — it carries no field beyond its template.\n"
            );
            continue;
        }
        let _ = writeln!(out, "  Leaves:");
        for (child_path, value) in leaves {
            let _ = writeln!(out, "    • `{address}/{child_path}` — \"{value}\"");
        }
        out.push('\n');
    }
}

/// The leaves of the root's nested member `root/<kind>/<key>` (a tool, a requirement),
/// paired with their authored values in the lock's stable order. The root carries no
/// features of its own to hold them as embedded leaves, so they are read off the member's
/// own lifted features, whose fields are exactly its row's leaves
/// (`crate::compose`'s `embedded_member_features`). Empty when no such member is in the
/// corpus.
fn root_hosted_leaves<'a>(
    by_kind: &BTreeMap<&str, &'a [Features]>,
    kind: &str,
    key: &str,
) -> Vec<(String, &'a str)> {
    let address = member_address::nested_address(member_address::ROOT_HOST, kind, key);
    by_kind
        .get(kind)
        .into_iter()
        .flat_map(|members| members.iter())
        .filter(|features| features.id == address)
        .flat_map(|features| &features.fields)
        .filter_map(|(field, value)| Some((field.clone(), value.as_str()?)))
        .collect()
}

/// The other leaves of the nested member `(member, kind, key)` — every serialized leaf of
/// that member except the one at `child_path`, paired with its authored value in the
/// lock's stable order. The co-resident siblings `context` reports beside an addressed
/// leaf.
fn sibling_leaves<'a>(
    by_kind: &BTreeMap<&str, &'a [Features]>,
    member: &str,
    kind: &str,
    key: &str,
    child_path: &str,
) -> Vec<(String, &'a str)> {
    if member == member_address::ROOT_HOST {
        return root_hosted_leaves(by_kind, kind, key)
            .into_iter()
            .filter(|(path, _)| path != child_path)
            .collect();
    }
    let mut out = Vec::new();
    for members in by_kind.values() {
        for features in *members {
            if features.id != member {
                continue;
            }
            for (address, value) in features.embedded_leaves() {
                if address.kind == kind && address.key == key && address.child_path != child_path {
                    out.push((address.child_path, value));
                }
            }
        }
    }
    out
}

/// Narrate the requirements the member `member` opts into filling — read off each matching
/// member's serialized `satisfies` (`Features::satisfies`), the lock-only view the leaf-grain
/// read stands on. A member fills only the demands it names, so an empty set is stated plainly.
fn narrate_satisfied_impl(
    out: &mut String,
    member_index: &BTreeMap<&str, Vec<(&str, &Features)>>,
    member: &str,
) {
    let satisfied: Vec<&str> = member_index
        .get(member)
        .map(|entries| {
            entries
                .iter()
                .flat_map(|(_, features)| features.satisfies.iter().map(String::as_str))
                .collect()
        })
        .unwrap_or_default();
    if satisfied.is_empty() {
        let _ = writeln!(
            out,
            "Satisfied requirements: none — member `{member}` opts into no `satisfies` link."
        );
    } else {
        let _ = writeln!(
            out,
            "Satisfied requirements (the demands member `{member}` fills):"
        );
        for name in satisfied {
            let _ = writeln!(out, "  • `{name}`");
        }
    }
}

/// The requirements removing the member `(kind, features)` drops to a zero
/// [`coverage::fill_count`] from a nonzero one. Removal takes the member's embedded nodes
/// with it — their opt-ins and the edges they draw — so an `edges` fill reached only
/// through them strands too. The member's own `satisfies` order leads, then the roster's.
fn left_unfilled<'a>(
    kind: &str,
    features: &Features,
    roster: &'a BTreeMap<String, Requirement>,
    by_kind: &BTreeMap<&str, &[Features]>,
    resolved_edges: &[ResolvedEdge],
    requirement_kinds: &BTreeSet<String>,
) -> Vec<&'a Requirement> {
    let nested_prefix = format!("{}/", member_address::address_of(kind, &features.id));
    let removed = |node_kind: &str, id: &str| {
        (node_kind == kind && id == features.id) || id.starts_with(&nested_prefix)
    };
    let all = || by_kind.values().flat_map(|members| members.iter());
    let remaining = || {
        by_kind.iter().flat_map(|(node_kind, members)| {
            members
                .iter()
                .filter(|member| !removed(node_kind, &member.id))
        })
    };
    let remaining_edges: Vec<ResolvedEdge> = resolved_edges
        .iter()
        .filter(|edge| !removed(&edge.from.0, &edge.from.1))
        .cloned()
        .collect();

    let mut seen = BTreeSet::new();
    features
        .satisfies
        .iter()
        .filter_map(|name| roster.get(name))
        .chain(roster.values())
        .filter(|requirement| seen.insert(requirement.name.as_str()))
        .filter(|requirement| {
            coverage::fill_count(
                requirement,
                remaining(),
                &remaining_edges,
                requirement_kinds,
            ) == 0
                && coverage::fill_count(requirement, all(), resolved_edges, requirement_kinds) > 0
        })
        .collect()
}

/// Narrate one matched node's blast radius into `out` — the deterministic impact of
/// removing or renaming a member: the requirements it is the sole satisfier of, the
/// directive edges that point at it, and the members reachable only through it.
/// Called by [`impact_impl`].
#[allow(clippy::too_many_arguments)]
fn impact_one_impl(
    out: &mut String,
    kind: &str,
    features: &Features,
    roster: &BTreeMap<String, Requirement>,
    requirement_kinds: &BTreeSet<String>,
    by_kind: &BTreeMap<&str, &[Features]>,
    registrations: &BTreeMap<&str, Vec<Registration>>,
    resolved_edges: &[ResolvedEdge],
    repo_files: &[String],
    gated: &graph::AbsenceGated,
    directive_edges: &[ResolvedEdge],
) {
    let _ = writeln!(
        out,
        "Member `{}` ({kind}) — the blast radius if it is removed or renamed:\n",
        features.id
    );

    // (1) Requirements it is the sole satisfier of — removing it drops them to zero.
    let sole = left_unfilled(
        kind,
        features,
        roster,
        by_kind,
        resolved_edges,
        requirement_kinds,
    );
    if sole.is_empty() {
        let _ = writeln!(
            out,
            "Requirements left unfilled: none — every requirement it fills has another \
             satisfier, so its removal drops no requirement to zero coverage."
        );
    } else {
        let _ = writeln!(
            out,
            "Requirements left unfilled (it is the only member filling them):"
        );
        for requirement in sole {
            if requirement.required {
                let _ = writeln!(
                    out,
                    "  • `{}` — required, so removing `{}` leaves it unfilled and fails the gate.",
                    requirement.name, features.id
                );
            } else {
                let _ = writeln!(
                    out,
                    "  • `{}` — advisory, so removing `{}` leaves it unfilled but never gates.",
                    requirement.name, features.id
                );
            }
        }
    }
    out.push('\n');

    // (2) `@import` directive edges that point at this member's file — removing the file
    // unbacks each.
    let node = (kind.to_string(), features.id.clone());
    let unbacked: Vec<&ResolvedEdge> = directive_edges
        .iter()
        .filter(|edge| edge.to == node)
        .collect();
    if unbacked.is_empty() {
        let _ = writeln!(
            out,
            "Directive edges left unbacked: none — no member `@import`s it, so removing it \
             leaves no import pointing at nothing."
        );
    } else {
        let _ = writeln!(
            out,
            "Directive edges left unbacked (members that `@import` it — removing its file \
             leaves each import loading nothing):"
        );
        for edge in unbacked {
            let (from_kind, from_id) = &edge.from;
            let _ = writeln!(
                out,
                "  • `{from_id}` ({from_kind}) imports it via `@{}` — the import would be unbacked.",
                DIRECTIVE_FIELD
            );
        }
    }
    out.push('\n');

    // (3) Members reachable now only because this one carried their liveness across an
    // arc — a declared reference or an `@import` — removing it unreaches them.
    let orphaned = graph::reachability_orphaned(
        &node,
        registrations,
        by_kind,
        repo_files,
        gated,
        resolved_edges,
        directive_edges,
    );
    if orphaned.is_empty() {
        let _ = writeln!(
            out,
            "Reachability that dies with it: none — no member depends on it to reach the \
             harness, so removing it leaves every other member as reachable as before."
        );
    } else {
        let _ = writeln!(
            out,
            "Reachability that dies with it (members live now only because it references \
             or imports them):"
        );
        for (orphan_kind, orphan_id) in orphaned {
            let _ = writeln!(
                out,
                "  • `{orphan_id}` ({orphan_kind}) — its own registration is dead, and removing \
                 `{}` leaves no live member to reach it.",
                features.id
            );
        }
    }
}

/// `explain`'s **requirements** strand — narrate the requirement roster. Without a name it
/// is the forward roster view: each requirement with its satisfier set and coverage
/// state. With a name it is the reverse walk over that one requirement: its satisfiers
/// and the blast radius a removal would strand.
/// A read, never a gate — the caller prints this and exits zero on every input.
///
/// The `roster` is the requirement namespace `check` gates. `by_kind` is the same
/// decidable corpus the gate's own selections count satisfiers from,
/// so `explain` cannot report a requirement unfilled that `check`
/// counts as covered. `requirement_kinds` is `requirement` and every subkind of it, the
/// kinds a requirement's own root-hosted member — and so its leaves — may be found under.
#[must_use]
#[allow(clippy::too_many_arguments)]
fn requirements(
    custom: &[CustomMember],
    roster: &BTreeMap<String, Requirement>,
    by_kind: &BTreeMap<&str, &[Features]>,
    requirement_kinds: &BTreeSet<String>,
    edges: &[ResolvedEdge],
    tap_records: &[TapRecord],
    tap_older_version: usize,
    name: &str,
    path_to_id: &BTreeMap<String, String>,
) -> String {
    let members = members(custom);
    requirement_detail(
        &members,
        by_kind,
        requirement_kinds,
        edges,
        roster,
        tap_records,
        tap_older_version,
        name,
        path_to_id,
    )
}

/// The reverse walk over a named requirement: its satisfiers (with the rationale
/// each authored) and the blast radius a removal would strand — the members whose
/// `satisfies` link would dangle, and, for a `required` requirement resting on a
/// single satisfier whose removal drops its fill count to zero, that removing that one
/// member leaves it unfilled and fails the gate.
#[allow(clippy::too_many_arguments)]
fn requirement_detail(
    members: &[Member],
    by_kind: &BTreeMap<&str, &[Features]>,
    requirement_kinds: &BTreeSet<String>,
    edges: &[ResolvedEdge],
    roster: &BTreeMap<String, Requirement>,
    tap_records: &[TapRecord],
    tap_older_version: usize,
    name: &str,
    path_to_id: &BTreeMap<String, String>,
) -> String {
    let satisfiers = if let Some(requirement) = roster.get(name) {
        satisfiers_of(members, by_kind, requirement)
    } else {
        satisfiers_of(
            members,
            by_kind,
            &Requirement {
                name: name.to_string(),
                prose: None,
                kind: None,
                required: false,
                clauses: Vec::new(),
                verifier: None,
                fill: compose::Fill::Satisfiers,
            },
        )
    };

    let Some(requirement) = roster.get(name) else {
        // An undeclared name is not an error here — it is a read. Narrate that it is
        // undeclared, and if any member opts into it anyway, that those links dangle.
        let mut out =
            format!("No requirement named `{name}` is published in the composed roster.\n");
        if !satisfiers.is_empty() {
            let _ = writeln!(
                &mut out,
                "\nYet {} member(s) opt into it, so each `satisfies` link dangles \
                 (a silent no-op the gate reports):",
                satisfiers.len()
            );
            for (member, _) in &satisfiers {
                let _ = writeln!(&mut out, "  • `{}` ({})", member.id, member.kind);
            }
        }
        return out;
    };

    let mut out = format!("Requirement `{name}`:\n\n");
    if let Some(prose) = &requirement.prose {
        let _ = writeln!(&mut out, "  It means: \"{prose}\".");
    }
    let _ = writeln!(
        &mut out,
        "  {}",
        coverage_state(
            requirement,
            coverage::fill_count(
                requirement,
                by_kind.values().flat_map(|members| members.iter()),
                edges,
                requirement_kinds,
            )
        )
    );
    let _ = writeln!(&mut out, "  {}\n", held_by(requirement.verifier.as_ref()));
    narrate_requirement_leaves(&mut out, by_kind, requirement_kinds, name);

    // Append field strand if the requirement has a telemetry verifier (before early return)
    let mut telemetry_strand = String::new();
    if let Some(compose::Verifier::Telemetry { events }) = &requirement.verifier {
        let member_index = build_member_index(by_kind);
        let satisfier_ids: Vec<String> = satisfiers
            .iter()
            .map(|(member, _)| member.id.clone())
            .collect();
        telemetry_strand = telemetry::requirement_field(
            tap_records,
            tap_older_version,
            &satisfier_ids,
            events,
            &member_index,
            path_to_id,
            std::time::SystemTime::now(),
        );
    }

    if satisfiers.is_empty() {
        let _ = writeln!(&mut out, "  No member satisfies it.");
        if !telemetry_strand.is_empty() {
            out.push('\n');
            out.push_str(&telemetry_strand);
        }
        return out;
    }

    let _ = writeln!(&mut out, "  Satisfied by:");
    for (member, rationale) in &satisfiers {
        let rationale = rationale.as_deref().map_or_else(
            || "no rationale authored".to_string(),
            |r| format!("\"{r}\""),
        );
        let _ = writeln!(
            &mut out,
            "    • `{}` ({}) — {rationale}",
            member.id, member.kind
        );
    }

    // Blast radius: removing the requirement strands every satisfier's opt-in link.
    let _ = writeln!(
        &mut out,
        "\n  Blast radius — removing `{name}` would strand {} `satisfies` link(s):",
        satisfiers.len()
    );
    for (member, _) in &satisfiers {
        let _ = writeln!(
            &mut out,
            "    • `{}` ({}) would dangle",
            member.id, member.kind
        );
    }

    // A required requirement resting on a single satisfier is load-bearing the other
    // direction only when removing *that member* drops the fill count to zero — under an
    // `edges` fill another edge may still reach it.
    let load_bearing = match satisfiers.as_slice() {
        [(member, _)] if requirement.required => by_kind
            .get(member.kind.as_str())
            .and_then(|features| features.iter().find(|f| f.id == member.id))
            .filter(|features| {
                left_unfilled(
                    &member.kind,
                    features,
                    roster,
                    by_kind,
                    edges,
                    requirement_kinds,
                )
                .iter()
                .any(|stranded| stranded.name == requirement.name)
            })
            .map(|_| member),
        _ => None,
    };
    if let Some(member) = load_bearing {
        let _ = writeln!(
            &mut out,
            "\n  `{name}` is required and rests on a single satisfier — removing \
             `{}` ({}) would leave it unfilled, failing the gate.",
            member.id, member.kind
        );
    }

    // Append field strand if the requirement has a telemetry verifier
    if !telemetry_strand.is_empty() {
        out.push('\n');
        out.push_str(&telemetry_strand);
    }

    out
}

/// The satisfier set of the requirement — every member whose `satisfies` opts into it,
/// paired with its authored rationale when one is available. The rationale-carrying
/// custom listing (`members`) is unioned with `by_kind` — the same opt-in join the
/// roster's own selection is built on — so a satisfier `check` counts toward coverage
/// is never missing here just because the custom listing lags `by_kind` (a `required`
/// requirement with a satisfier locked on disk narrating as unfilled is that
/// drift). A `(kind, id)` the custom listing already carries (with
/// its rationale) is not duplicated from `by_kind`, whose decidable `Features::satisfies`
/// carries none.
///
/// The opt-in join is the **only** filter: a requirement's `kind` facet never narrows
/// this set (selectors do not compose — `contract.md`, "selection"). The facet sources an
/// each-grain clause over exactly this kind-blind set ([`compose::kind_narrowing_clause`]),
/// so a wrong-kind opt-in is narrated as a satisfier the gate will indict, never dropped
/// before it can be seen. It lists opt-ins only: under an `edges` fill the count
/// ([`coverage::fill_count`]) also reaches edges this set never names.
fn satisfiers_of(
    members: &[Member],
    by_kind: &BTreeMap<&str, &[Features]>,
    requirement: &Requirement,
) -> Vec<(Member, Option<String>)> {
    let mut satisfiers: Vec<(Member, Option<String>)> = members
        .iter()
        .filter_map(|member| {
            member
                .satisfies
                .iter()
                .find(|satisfies| satisfies.requirement == requirement.name)
                .map(|satisfies| (member.clone(), satisfies.rationale.clone()))
        })
        .collect();

    for (&kind, features_slice) in by_kind {
        for features in *features_slice {
            if roster::is_satisfier(&requirement.name, features)
                && !satisfiers
                    .iter()
                    .any(|(member, _)| member.kind == kind && member.id == features.id)
            {
                satisfiers.push((
                    Member {
                        kind: kind.to_string(),
                        id: features.id.clone(),
                        satisfies: Vec::new(),
                    },
                    None,
                ));
            }
        }
    }

    satisfiers
}

/// What holds a requirement's behavioral remainder — its declared verifier, or that it
/// is unheld. Narration only: no species, and no absence of one, ever moves `check`'s
/// verdict, so an unheld requirement is never a finding unless the author attaches one.
fn held_by(verifier: Option<&compose::Verifier>) -> String {
    match verifier {
        Some(compose::Verifier::Review { prose }) => format!("Held by review: \"{prose}\"."),
        Some(compose::Verifier::Script { path }) => format!("Held by script: `{path}`."),
        Some(compose::Verifier::Telemetry { events }) => {
            let events: Vec<String> = events.iter().map(|e| format!("`{e}`")).collect();
            format!("Held by telemetry over {}.", events.join(", "))
        }
        None => "Unheld — no verifier is declared, so nothing judges its behavior \
                 (never a finding unless a clause makes it one)."
            .to_string(),
    }
}

/// The coverage-state clause for a requirement given whether it is `required` and how
/// many members satisfy it — the vocabulary the coverage gate reports in:
/// a `required` requirement with no satisfier is unfilled,
/// which `check` reports as an error; an advisory one is never a gate.
fn coverage_state(requirement: &Requirement, filled: usize) -> String {
    let (unfilled, counted) = match requirement.fill {
        compose::Fill::Satisfiers => ("no member opts in", "member(s)"),
        compose::Fill::Edges => (
            "no member opts in and no declared edge reaches it",
            "edge(s), satisfies links and declared edges alike",
        ),
    };
    match (requirement.required, filled) {
        (true, 0) => {
            format!("required, and unfilled — {unfilled}, which `check` reports as an error")
        }
        (true, count) => format!("required, filled by {count} {counted}"),
        (false, 0) => "advisory, and unfilled — never a gate".to_string(),
        (false, count) => format!("advisory, filled by {count} {counted}"),
    }
}

/// `explain`'s **source strand** — the authored module that declares `member`, off the lock's
/// [`MemberSourceRow`](crate::drift::MemberSourceRow)s: the file an agent edits to change the
/// member, since its projection is `emit`'s output. Joined by the member's address under each
/// kind carrying its id, so a name two kinds share names each declaring module.
///
/// Empty when the lock records no source for the member (a member no authored module
/// constructed, or a lock written before the family existed): a strand with nothing to name
/// is absent, never a guess.
fn source_strand(
    rows: &[drift::MemberSourceRow],
    by_kind: &BTreeMap<&str, &[Features]>,
    member: &str,
) -> String {
    let mut out = String::new();
    for (kind, members) in by_kind {
        if !members.iter().any(|features| features.id == member) {
            continue;
        }
        let address = member_address::address_of(kind, member);
        if let Some(row) = rows.iter().find(|row| row.member == address) {
            out.push_str(&format!(
                "Declared in `{}` — the authored source of `{address}`; change the member \
                 there and re-run `temper emit`, never its projection.\n",
                row.source_path
            ));
        }
    }
    out
}

/// `explain`'s **prose strand** — what a layout member's verbatim prose regions captured,
/// off the lock's own [`LayoutProseRow`](crate::drift::LayoutProseRow)s, one line per
/// capturing region named by its position among the layout's declared regions. A prose
/// region declares no slot and no key, so position is the only handle an author has on
/// *which* region took the document's preamble — the question a layout declaring its prose
/// region after a collection makes real.
///
/// Empty for a member with no captured span (every non-layout member, and a layout one
/// whose document carried no preamble), the same posture the field strand takes: a strand
/// with nothing to narrate is absent rather than a heading over nothing.
fn prose_strand(rows: &[drift::LayoutProseRow], member: &str) -> String {
    let mine: Vec<&drift::LayoutProseRow> = rows
        .iter()
        .filter(|row| {
            member_address::parse_host_address(&row.member)
                .map_or(row.member.as_str(), |(_, name)| name)
                == member
        })
        .collect();
    if mine.is_empty() {
        return String::new();
    }

    let mut out = String::new();
    let _ = writeln!(
        out,
        "Prose regions (the verbatim spans its declared layout captured):"
    );
    for row in mine {
        let _ = writeln!(out, "  • region {} — \"{}\"", row.region_index, row.prose);
    }
    out
}

/// One kind's `listing` arguments as `explain` narrates them: the listed fields, the
/// per-entry cap, and the withholding field.
type ListingArgs<'a> = (&'a Vec<String>, usize, Option<&'a str>);

/// Each kind's `listing` clause — its own contract's, else the root's where that clause
/// counts the kind — keyed by kind. `is_kind(kind, listed)` answers whether `kind` is
/// `listed` or one of its subkinds, the test the judge narrows a clause's `kinds` by.
fn listings_by_kind<'a>(
    kinds: impl IntoIterator<Item = &'a str>,
    contracts: &'a BTreeMap<String, Contract>,
    root: &'a Contract,
    is_kind: &dyn Fn(&str, &str) -> bool,
) -> BTreeMap<&'a str, ListingArgs<'a>> {
    kinds
        .into_iter()
        .filter_map(|kind| {
            let listing = contracts
                .get(kind)
                .into_iter()
                .chain(std::iter::once(root))
                .flat_map(|contract| &contract.clauses)
                .find_map(|clause| match &clause.predicate {
                    Predicate::Listing {
                        fields,
                        entry,
                        withheld_by,
                        kinds,
                        ..
                    } if kinds.is_empty() || kinds.iter().any(|listed| is_kind(kind, listed)) => {
                        Some((fields, *entry, withheld_by.as_deref()))
                    }
                    _ => None,
                })?;
            Some((kind, listing))
        })
        .collect()
}

/// Each member's declared load condition, by id — [`gate::member_load_moment`] over its
/// kind's channels at its placement (the derivation the `loads` guard reads), the globs
/// its path-matching channels declare, and the fact its kind cites. A member several kinds
/// carry takes the condition of its latest moment; one no channel loads is absent.
fn member_load_conditions(
    by_kind: &BTreeMap<&str, &[Features]>,
    registrations: &BTreeMap<&str, Vec<Registration>>,
    gates: &BTreeMap<graph::Node, AbsenceGateState>,
    homes: &BTreeMap<graph::Node, String>,
    selections: &gate::Selections,
    kind_facts: &[drift::KindFactRow],
) -> telemetry::LoadConditions {
    let mut conditions = telemetry::LoadConditions::new();
    for (&kind, members) in by_kind {
        let Some(channels) = registrations.get(kind) else {
            continue;
        };
        let cite = kind_facts
            .iter()
            .find(|row| row.name == kind)
            .and_then(|row| row.cite.clone());
        for member in *members {
            let node = (kind.to_string(), member.id.clone());
            let placement = gate::Placement {
                gate: gates.get(&node),
                home: homes.get(&node).map(String::as_str),
                selected_by: selections.get(&node).map_or(&[][..], Vec::as_slice),
            };
            let Some(moment) = gate::member_load_moment(channels, member, placement) else {
                continue;
            };
            if conditions
                .get(&member.id)
                .is_some_and(|held| held.moment >= moment)
            {
                continue;
            }
            let globs = channels
                .iter()
                .filter_map(|channel| match channel {
                    Registration::PathsMatch { field } => {
                        Some(graph::declared_globs(member, field))
                    }
                    _ => None,
                })
                .flatten()
                .collect();
            conditions.insert(
                member.id.clone(),
                telemetry::LoadCondition {
                    moment,
                    globs,
                    kind: kind.to_string(),
                    cite: cite.clone(),
                },
            );
        }
    }
    conditions
}

/// `explain`'s **load** strand — what loads `name`, when, and roughly what it costs:
/// each channel its kind registers, judged live or dead by the reach judge's own
/// [`graph::dead_registration`]; its absence gate's state where its template carries
/// one; its rendered size; and, where `listings` holds its kind, the listing entry that
/// rides every request. Every count is in characters. Empty for a name no top-level
/// member bears.
#[allow(clippy::too_many_arguments)]
fn load_strand(
    name: &str,
    by_kind: &BTreeMap<&str, &[Features]>,
    registrations: &BTreeMap<&str, Vec<Registration>>,
    listings: &BTreeMap<&str, ListingArgs>,
    gates: &BTreeMap<graph::Node, AbsenceGateState>,
    homes: &BTreeMap<graph::Node, String>,
    selections: &gate::Selections,
    repo_files: &[String],
) -> String {
    let mut out = String::new();
    for (&kind, members) in by_kind {
        let Some(member) = members.iter().find(|features| features.id == name) else {
            continue;
        };
        let listing = listings.get(kind).copied();
        let _ = writeln!(
            out,
            "`{name}` ({kind}) — what loads it, when, and what it costs:"
        );
        let node = (kind.to_string(), name.to_string());
        let gate = gates.get(&node);
        let home = homes.get(&node).map(String::as_str);
        let selected_by = selections.get(&node).map_or(&[][..], Vec::as_slice);
        match registrations
            .get(kind)
            .filter(|channels| !channels.is_empty())
        {
            None => {
                let _ = writeln!(
                    out,
                    "  • Its kind registers no channel, so the harness loads it unconditionally, wherever it is carried."
                );
            }
            Some(channels) => {
                for channel in channels {
                    let _ = writeln!(
                        out,
                        "  • {}",
                        narrate_channel(
                            channel,
                            channels,
                            member,
                            repo_files,
                            gate::Placement {
                                gate,
                                home,
                                selected_by
                            },
                            listing
                        )
                    );
                }
            }
        }
        if let Some(state) = gate {
            let _ = writeln!(out, "  • {}", narrate_gate(state));
        }
        if let Some((fields, entry, withheld_by)) = listing {
            let spelled = fields
                .iter()
                .map(|field| format!("`{field}`"))
                .collect::<Vec<_>>()
                .join(" + ");
            let _ = match crate::engine::listing_entry(member, fields, entry, withheld_by) {
                Some(chars) => writeln!(
                    out,
                    "  • Its listing entry costs {chars} characters on every request ({spelled}, cut at {entry})."
                ),
                None => writeln!(
                    out,
                    "  • It is withheld from the listing (`{}: true`), so it costs no characters until invoked.",
                    withheld_by.unwrap_or_default()
                ),
            };
        }
        let _ = match member.rendered_chars {
            Some(chars) => writeln!(
                out,
                "  • Loaded, its rendered body costs about {chars} characters of context."
            ),
            None => writeln!(
                out,
                "  • Its rendered size is unknown: nothing rendered a projection of it to measure."
            ),
        };
    }
    out
}

/// The built-in subagent names Claude Code ships: `Explore`, `Plan` and `general-purpose`,
/// plus the helper agents `claude`, `statusline-setup`, `claude-code-guide` and `web-fetch`
/// (code.claude.com/docs/en/sub-agents, "Built-in subagents", retrieved 2026-11-26).
const BUILT_IN_AGENTS: &[&str] = &[
    "Explore",
    "Plan",
    "general-purpose",
    "claude",
    "statusline-setup",
    "claude-code-guide",
    "web-fetch",
];

/// The permission rule lists whose `Read(...)`/`Edit(...)` path patterns
/// [`runtime_match_strand`] resolves, in the order the settings document names them.
const PERMISSION_LISTS: &[&str] = &["allow", "ask", "deny"];

/// `explain`'s **runtime match** strand — the strings the runtime matches against a
/// target, stated as the runtime resolves them and never judged: each `Read`/`Edit`
/// permission path pattern of a settings member with the anchor it resolves at, and an
/// agent whose `name` is a built-in agent's. Whether the rule reaches the file its author
/// meant, or the agent overrides the built-in its author meant, is the author's intent —
/// so no clause gates either, and this read only shows what the runtime will match.
/// Empty for a member that carries neither.
fn runtime_match_strand(name: &str, by_kind: &BTreeMap<&str, &[Features]>) -> String {
    let mut out = String::new();
    for (&kind, members) in by_kind {
        let Some(member) = members.iter().find(|features| features.id == name) else {
            continue;
        };
        let lines = match kind {
            "settings" | "settings-local" => permission_path_lines(member),
            "agent" => built_in_agent_line(member).into_iter().collect(),
            _ => Vec::new(),
        };
        if lines.is_empty() {
            continue;
        }
        let _ = writeln!(
            out,
            "`{name}` ({kind}) — what the runtime matches its strings against:"
        );
        for line in lines {
            let _ = writeln!(out, "  • {line}");
        }
    }
    out
}

/// One sentence per `Read(...)`/`Edit(...)` rule in a settings member's `permissions`
/// lists, naming the anchor its path pattern resolves at. The four pattern shapes and
/// the project/local `/path` anchor are the runtime's documented resolution
/// (code.claude.com/docs/en/permissions, "How path patterns match" and "Where a pattern
/// anchors", retrieved 2026-11-26): Read and Edit rules are the ones checked against
/// file paths, and both project and local settings anchor `/path` at the session's
/// primary working directory.
fn permission_path_lines(member: &Features) -> Vec<String> {
    let Some(permissions) = member.fields.get("permissions") else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for list in PERMISSION_LISTS {
        let Some(rules) = permissions.get(*list).and_then(JsonValue::as_array) else {
            continue;
        };
        for rule in rules.iter().filter_map(JsonValue::as_str) {
            let Some((tool, pattern)) = path_rule(rule) else {
                continue;
            };
            let (anchor, resolved) = resolve_path_pattern(pattern);
            lines.push(format!(
                "`permissions.{list}` rule `{rule}`: `{tool}` path pattern `{pattern}` anchors at {anchor}, so it matches `{resolved}`."
            ));
        }
    }
    lines
}

/// A `Read(<pattern>)` or `Edit(<pattern>)` rule split into its tool and path pattern;
/// `None` for any other rule, or a bare tool with no specifier.
fn path_rule(rule: &str) -> Option<(&str, &str)> {
    let (tool, rest) = rule.trim().split_once('(')?;
    let pattern = rest.strip_suffix(')')?;
    (matches!(tool, "Read" | "Edit") && !pattern.is_empty()).then_some((tool, pattern))
}

/// A path pattern's anchor, worded, and the pattern as it resolves against that anchor.
fn resolve_path_pattern(pattern: &str) -> (&'static str, String) {
    if let Some(rest) = pattern.strip_prefix("//") {
        ("the filesystem root", format!("/{rest}"))
    } else if pattern.starts_with("~/") {
        ("your home directory", pattern.to_string())
    } else if let Some(rest) = pattern.strip_prefix('/') {
        (
            "the settings source — for project and local settings, the session's primary working directory, not the filesystem root",
            format!("<primary working directory>/{rest}"),
        )
    } else {
        let rest = pattern.strip_prefix("./").unwrap_or(pattern);
        ("the current directory", format!("<cwd>/{rest}"))
    }
}

/// The sentence naming an agent whose `name` is a built-in agent's. The override is the
/// runtime's documented behavior for `Explore` (code.claude.com/docs/en/sub-agents,
/// "Built-in subagents", retrieved 2026-11-26: "A user or project subagent named
/// `Explore` overrides the built-in"); the page states it for no other built-in, so the
/// others are named as shared and the gap said.
fn built_in_agent_line(member: &Features) -> Option<String> {
    let agent = member.fields.get("name")?.as_str()?;
    let built_in = BUILT_IN_AGENTS
        .iter()
        .find(|built_in| **built_in == agent)?;
    Some(if *built_in == "Explore" {
        format!(
            "Its `name` `{agent}` is a built-in agent's name: as a user or project subagent it overrides the built-in `{agent}` agent."
        )
    } else {
        format!(
            "Its `name` `{agent}` is a built-in agent's name: it shares the name of the built-in `{agent}` agent (Claude Code documents the override for `Explore` alone)."
        )
    })
}

/// The globs spelled for a sentence: each backticked, comma-joined.
fn spell_globs(globs: &[String]) -> String {
    globs
        .iter()
        .map(|glob| format!("`{glob}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One registration channel's sentence: the channel, and when it loads the member — or
/// why it never does, in the reach judge's words. `channels` is the kind's whole set, so
/// a listing channel can say when a sibling `paths-listing` channel holds it back.
fn narrate_channel(
    channel: &Registration,
    channels: &[Registration],
    member: &Features,
    repo_files: &[String],
    placement: gate::Placement<'_>,
    listing: Option<(&Vec<String>, usize, Option<&str>)>,
) -> String {
    if let Some(reason) = graph::dead_registration(channel, member, repo_files) {
        return format!("{}: dead — {reason}.", channel_label(channel));
    }
    let gate::Placement { gate, home, .. } = placement;
    let label = channel_label(channel);
    match channel {
        Registration::Always => {
            match gate::channel_load_moment(channel, channels, member, placement) {
                Some(LoadMoment::OnDemand) => format!(
                    "{label}: loaded on demand, the first time Claude reads a file in its subdirectory."
                ),
                _ if gate.is_some() => {
                    format!("{label}: loaded at launch, while its absence gate is open.")
                }
                _ => format!("{label}: loaded at launch, unconditionally."),
            }
        }
        Registration::OnReadBeneath => {
            // A sibling `paths-match` declaring globs holds the load past registration.
            let held_by = channels.iter().find_map(|sibling| match sibling {
                Registration::PathsMatch { field }
                    if !graph::declared_globs(member, field).is_empty() =>
                {
                    Some(field)
                }
                _ => None,
            });
            let (verb, hold) = match held_by {
                Some(field) => (
                    "registered",
                    format!("; its `{field}` hold the load until a match"),
                ),
                None => ("loaded", String::new()),
            };
            match (
                gate::channel_load_moment(channel, channels, member, placement),
                home,
            ) {
                (Some(LoadMoment::OnDemand), Some(home)) => format!(
                    "{label}: {verb} on demand, the first time Claude reads a file beneath `{home}/`{hold}."
                ),
                _ => {
                    let condition = if gate.is_some() {
                        "while its absence gate is open"
                    } else {
                        "since every read is beneath the working directory it sits in"
                    };
                    format!("{label}: {verb} at launch, {condition}{hold}.")
                }
            }
        }
        Registration::PathsListing { field } => {
            let globs = graph::declared_globs(member, field);
            if globs.is_empty() {
                format!("{label}: it declares no `{field}`, so it is listed from session start.")
            } else {
                format!(
                    "{label}: it joins the listing when Claude reads a file matching {}; until then nothing can invoke it, and its body still loads only on invocation.",
                    spell_globs(&globs)
                )
            }
        }
        Registration::UserInvoked => {
            format!("{label}: its body loads when it is invoked by name.")
        }
        Registration::DescriptionTrigger { field } => {
            let withheld = listing.and_then(|(fields, entry, withheld_by)| {
                crate::engine::listing_entry(member, fields, entry, withheld_by)
                    .is_none()
                    .then_some(withheld_by)
                    .flatten()
            });
            match withheld {
                Some(marker) => format!(
                    "{label}: withheld — its `{marker}` is `true`, so its `{field}` is never listed and Claude cannot invoke it on its own."
                ),
                None => {
                    let gated_by = channels.iter().find_map(|sibling| match sibling {
                        Registration::PathsListing { field: gate }
                            if !graph::declared_globs(member, gate).is_empty() =>
                        {
                            Some(gate)
                        }
                        _ => None,
                    });
                    let moment = gated_by.map_or_else(
                        || "from session start".to_string(),
                        |gate| format!("once its `{gate}` open"),
                    );
                    format!(
                        "{label}: its `{field}` is listed {moment}, and its body loads when Claude matches a request to it."
                    )
                }
            }
        }
        Registration::PathsMatch { field } => {
            let globs = graph::declared_globs(member, field);
            let on_demand = gate::channel_load_moment(channel, channels, member, placement)
                == Some(LoadMoment::OnDemand);
            if globs.is_empty() && on_demand {
                format!(
                    "{label}: it declares no `{field}`, so it loads as soon as its subdirectory registers it."
                )
            } else if globs.is_empty() {
                format!(
                    "{label}: it declares no `{field}`, so it loads at launch, unconditionally."
                )
            } else {
                format!(
                    "{label}: loaded when Claude reads a file matching {}.",
                    spell_globs(&globs)
                )
            }
        }
        Registration::Event { field } => match member.field(field) {
            Some(value) if value.as_scalar().is_some() => format!(
                "{label}: runs when the `{}` lifecycle event fires.",
                value.as_scalar().unwrap_or_default()
            ),
            _ => format!("{label}: runs at the lifecycle event its `{field}` names."),
        },
        Registration::Connection => {
            format!("{label}: reaches the session when the harness connects to it.")
        }
        Registration::Enablement { field } => {
            format!("{label}: loaded while its `{field}` entry enables it.")
        }
        Registration::Registry => format!(
            "{label}: carried in the harness's registry; whether it resolves is a fetch-time fact."
        ),
        Registration::Selected { field } => {
            match gate::channel_load_moment(channel, channels, member, placement) {
                Some(_) => format!(
                    "{label}: a committed `{field}` selects it, so it loads at launch and rides every request."
                ),
                None => format!(
                    "{label}: no committed `{field}` selects it; it loads at launch only where a setting outside the tree selects it."
                ),
            }
        }
        Registration::OnRead => {
            match gate::channel_load_moment(channel, channels, member, placement) {
                Some(LoadMoment::Launch) => format!("{label}: loads at launch."),
                Some(LoadMoment::OnDemand) => {
                    format!("{label}: loads on demand, when its skill's body directs a read of it.")
                }
                None => format!("{label}: never enters context."),
            }
        }
    }
}

/// A channel's spelling as the kind declares it (`paths-match(paths)`).
fn channel_label(channel: &Registration) -> String {
    match channel {
        Registration::Always => "`always`".to_string(),
        Registration::UserInvoked => "`user-invoked`".to_string(),
        Registration::DescriptionTrigger { field } => format!("`description-trigger({field})`"),
        Registration::PathsMatch { field } => format!("`paths-match({field})`"),
        Registration::OnReadBeneath => "`on-read-beneath`".to_string(),
        Registration::PathsListing { field } => format!("`paths-listing({field})`"),
        Registration::Event { field } => format!("`event({field})`"),
        Registration::Connection => "`connection`".to_string(),
        Registration::Enablement { field } => format!("`enablement({field})`"),
        Registration::Registry => "`registry`".to_string(),
        Registration::Selected { field } => format!("`selected({field})`"),
        Registration::OnRead => "`on-read`".to_string(),
    }
}

/// An absence gate's sentence: open, so its channels load the member, or shut and by
/// which document.
fn narrate_gate(state: &AbsenceGateState) -> String {
    match state {
        AbsenceGateState::Open(scope) => format!(
            "Its {} absence gate is open: no document that would shut it is present, so its channels load it.",
            scope.label()
        ),
        AbsenceGateState::Shut(closure) => {
            let reason = closure.reason();
            let mut chars = reason.chars();
            chars.next().map_or_else(String::new, |first| {
                format!("{}{}.", first.to_uppercase(), chars.as_str())
            })
        }
    }
}

/// Assemble the corpus for the explain verb over the harness at `harness_root` and
/// dispatch to [`explain`] with the target: read the workspace, discover all features, build contracts, rosters, and edge sets
/// exactly as `gate` does, so a read cannot disagree with the gate. With no target it
/// answers the [`overview`] instead, before the edge and reachability reads it never uses.
/// A read, never a gate — the caller prints the result and exits zero on every input.
///
/// `layers` are the locks the invocation joins, read through the same layer read `check`
/// takes: the overview narrates their requirements, patterns and members beside the
/// host's, each marked by scope. They never enter the corpus a target resolves in, so a
/// targeted read narrates the host alone.
///
/// # Errors
///
/// Propagates filesystem and corpus-assembly errors, and a named layer that cannot be
/// read whole.
pub fn explain_target(
    harness_root: &Path,
    target: Option<&str>,
    layers: &[PathBuf],
) -> miette::Result<String> {
    let workspace = harness_root.join(crate::WORKSPACE_DIR);
    // The read's one tree index owner, shared by every kind and nested host it discovers
    // ([`crate::import::Discovery`]).
    let discovery = crate::import::Discovery::new(harness_root);

    // The assembly's own declared facts, read first: the corpus below walks each
    // kind's governs locus off *this*.
    // A joined layer stands beside this corpus, never in it: its rows reach the overview
    // alone, and every target still resolves against what this corpus declares.
    // The one parsed lock every strand below reads, never the disk.
    let lock_doc = drift::read_lock_document(&workspace)?;
    // Empty cache for early assembly; will build a proper cache after lock_family returns.
    let empty_cache: compose::ManifestCache = BTreeMap::new();
    let compose::LockFamily {
        declarations,
        overlaid_builtin_kinds,
        declared_kinds,
        local_layout_prose,
        joined_requirements,
        joined_members,
        joined_patterns,
        joined_locks,
        ..
    } = compose::assemble_lock_family(
        &discovery,
        &compose::committed_declarations_from_doc(&lock_doc)?.0,
        layers,
        &empty_cache,
    )?;

    // Build a shared manifest cache for this explain invocation.
    let manifest_cache = compose::build_manifest_cache(&discovery, &declared_kinds)?;

    // Every embedded built-in kind's discovered features — the same generic loop
    // `gate`'s two-greens runs, so a memory member's declared `satisfies`
    // reaches `explain` exactly as it reaches the gate's roster/graph/coverage tiers.
    let builtin_defs = builtin_kind::definitions();
    let builtin_units_and_features = compose::builtin_units_and_features_by_kind(
        &overlaid_builtin_kinds,
        &declared_kinds,
        &discovery,
        &declarations,
        &manifest_cache,
    )?;
    let builtin_features: BTreeMap<String, Vec<extract::Features>> = builtin_units_and_features
        .iter()
        .map(|(k, uaf)| (k.clone(), uaf.features.clone()))
        .collect();

    // Each kind's resolved contract, lifted exactly as `gate` lifts it, so the clause
    // addresses `explain` narrates are the ones a finding prints.
    let mut contracts: BTreeMap<String, Contract> = BTreeMap::new();
    for kind in builtin_defs.values() {
        contracts.insert(
            kind.name.clone(),
            compose::builtin_contract(
                &declarations.clauses,
                &declarations.kinds,
                &declarations.assembly,
                &kind.name,
            )?,
        );
    }

    // Every lock-declared kind that is not a built-in — the same synthesis `gate` runs,
    // so a read cannot disagree with the gate about which kinds and
    // members exist.
    let mut custom_kinds: Vec<compose::CustomKindEntry> = Vec::new();
    let mut custom_units_and_features: Vec<(CustomKind, compose::KindUnitsAndFeatures)> =
        Vec::new();
    let mut custom_members: Vec<CustomMember> = Vec::new();
    let (custom_rows, _collisions) = compose::partition_kind_rows(&declarations, &builtin_defs)?;
    for row in custom_rows {
        let custom_kind = compose::published_kind_lift(&declared_kinds, &row.name)?.clone();
        contracts.insert(
            row.name.clone(),
            compose::kind_contract_with_bases(
                &declarations,
                &declared_kinds,
                &builtin_defs,
                &row.name,
            )?,
        );
        let uaf = compose::kind_units_and_features(
            &custom_kind,
            &discovery,
            &declarations,
            &manifest_cache,
            &declared_kinds,
        )?;
        let features = &uaf.features;
        let units = &uaf.units;
        for unit in units {
            custom_members.push(CustomMember {
                kind: custom_kind.name.clone(),
                id: unit.id.clone(),
                satisfies: unit.satisfies_clauses.clone(),
            });
        }
        custom_kinds.push((custom_kind.clone(), features.clone()));
        custom_units_and_features.push((custom_kind, uaf));
    }
    // The embedded corpus over **both** its contributors, exactly as the gate assembles it:
    // the lock's own `nested_member` rows, and the embedded members each
    // host kind's read composed. A hook matcher group's handlers are the second — a
    // registration row drops its `fields` at the lock, so the manifest carrying the
    // group is the only place its handlers' values exist to be read back from, and a read
    // that took the lock alone would answer "no member by that name" about a member the
    // gate just judged. Assembled here rather than behind a helper because both maps are
    // this read's own, and `by_kind` below is what they are for.
    let composed_embedded: Vec<compose::ComposedEmbeddedMember> = builtin_units_and_features
        .values()
        .chain(custom_units_and_features.iter().map(|(_, uaf)| uaf))
        .flat_map(|uaf| uaf.composed_embedded.iter().cloned())
        .collect();
    let embedded_features =
        compose::embedded_features_by_kind_with_composed(&declarations, &composed_embedded);
    let by_kind = compose::assemble_by_kind(&builtin_features, &custom_kinds, &embedded_features);

    // The one requirement namespace: the assembly's declared `[requirement.*]`
    // roster — a custom-kind member has no channel of its own to publish one.
    let roster: BTreeMap<String, compose::Requirement> = declarations
        .requirements
        .iter()
        .map(|row| Ok((row.name.clone(), drift::requirement_from_row(row)?)))
        .collect::<Result<_, compose::ClauseRowError>>()?;
    // The per-machine tap log at the workspace log path — the evidence the field strand
    // narrates and the overview ends with. An absent log yields an empty readout (never
    // an error).
    let mut readout = tap::read_log(discovery.bytes(), &workspace)?;
    // The project root the field strand judges against: an in-tree load an older tap
    // wrote absolute joins, and what stays absolute reads as outside the project.
    tap::relativize_against(&mut readout.records, harness_root);
    let assembly_edges =
        drift::edges_from_declarations(drift::edge_declarations(&declarations, &workspace))?;
    let requirement_kinds = admissibility::requirement_kinds(&declarations.kinds);
    let Some(target) = target else {
        // The host's top-level members — the built-in and custom kinds' own discovered
        // members, before the embedded ones fold in, as a joined lock's member rows are
        // its top-level ones.
        let host_members: Vec<(String, String)> = builtin_features
            .iter()
            .flat_map(|(kind, features)| features.iter().map(move |f| (kind, f)))
            .chain(
                custom_kinds
                    .iter()
                    .flat_map(|(kind, features)| features.iter().map(move |f| (&kind.name, f))),
            )
            .map(|(kind, feature)| (kind.clone(), feature.id.clone()))
            .collect();
        let scopes = JoinedScopes {
            locks: &joined_locks,
            requirements: &joined_requirements,
            patterns: &joined_patterns,
            members: &joined_members,
            host_members: &host_members,
        };
        // The edge walk only an `edges` fill reads.
        let resolved = if roster
            .values()
            .any(|requirement| requirement.fill == compose::Fill::Edges)
        {
            crate::graph::resolved_edges(&assembly_edges, &by_kind).resolved
        } else {
            Vec::new()
        };
        return Ok(overview(
            &contracts,
            &roster,
            &declarations.patterns,
            &by_kind,
            &resolved,
            &requirement_kinds,
            &telemetry::freshness(
                &readout.records,
                declares_telemetry(&roster),
                std::time::SystemTime::now(),
            ),
            (!joined_locks.is_empty()).then_some(&scopes),
        ));
    };
    // Authored mentions (route-resolved at check) and layout prose imports (path-resolved
    // at emit) both lift off the lock; `why` route-resolves them against this same corpus,
    // narrating a dangling mention as the gate's route finding rather than a resolved edge,
    // so a read cannot disagree with the gate.
    let mut mention_edges = drift::mention_edges_from_declarations(&declarations);
    mention_edges.extend(drift::root_runs_edges_from_declarations(&declarations));
    mention_edges.extend(drift::import_edges_from_doc(&lock_doc)?);
    let mention_edges =
        crate::graph::bind_requirement_nodes(mention_edges, &by_kind, &roster, &requirement_kinds);

    // The world's inbound registration channel set into every kind — the overlaid
    // built-ins and each custom kind — through the very derivation the gate's `reachable`
    // reads, keyed by bare kind name to join `by_kind`.
    let registrations =
        crate::gate::registrations_by_kind(&overlaid_builtin_kinds, &custom_units_and_features);

    // The whole file-set stays: `graph::reachability_orphaned` below reads it entire,
    // through `live_members`, and the read verb binds no clause to gate the walk behind.
    let repo_files = compose::repo_file_set(
        harness_root,
        &crate::graph::registration_globs(&registrations, &by_kind),
    );
    let gate_states = crate::gate::absence_gate_states(
        harness_root,
        &overlaid_builtin_kinds,
        &builtin_units_and_features,
        &custom_units_and_features,
    );
    let gated = crate::gate::shut_gates(&gate_states, &overlaid_builtin_kinds);
    let homes = crate::gate::read_beneath_homes(
        harness_root,
        &overlaid_builtin_kinds,
        &builtin_units_and_features,
        &custom_units_and_features,
    );
    // The built-in defs, for the corpus-wide fact per kind the classing needs: which
    // kinds seed the directive traversal. The edge set this narrates
    // widens with the traversal — a reached rule's own outbound `@import` shows — because
    // it *is* the gate's set, never a second enumeration.
    let directive_members = compose::directive_members_from_resolved(
        &builtin_defs,
        &builtin_units_and_features,
        &custom_units_and_features,
    );
    let directive_edges = crate::graph::classify_directives(
        &directive_members,
        &compose::backed_on_disk(harness_root),
    )
    .edges;

    // Citations — the declared one-way edges naming a leaf; the floor carries no
    // producer yet, so the set is empty.
    let citations: Vec<Citation> = Vec::new();

    // Build the path-to-id map from the lock's emit-owned entries, used to normalize
    // InstructionsLoaded record identities from paths to member IDs.
    let path_to_id: BTreeMap<String, String> = drift::emit_owned_targets_from_doc(&lock_doc)
        .into_iter()
        .map(|entry| (entry.path.to_string(), entry.name))
        .collect();

    // The floor under the committed rows is what a bare-kind narration rests on: `emit`
    // writes a `kind` row only for a kind the harness has a member of, so the committed
    // family alone leaves `explain kind:agent` on an agent-less harness with no facts at
    // all — the exact moment such a narration exists for.
    let kind_facts = drift::kind_facts_over_floor(&declarations.kinds);

    let selections =
        crate::gate::selections(registrations.values().flatten(), &assembly_edges, &by_kind);
    let load_conditions = member_load_conditions(
        &by_kind,
        &registrations,
        &gate_states,
        &homes,
        &selections,
        &kind_facts,
    );

    let mut narration = explain(
        &custom_members,
        &roster,
        &contracts,
        &kind_facts,
        &by_kind,
        &assembly_edges,
        &mention_edges,
        &registrations,
        &repo_files,
        &gated,
        &directive_edges,
        &citations,
        &readout.records,
        readout.older_version,
        &declarations.patterns,
        target,
        &path_to_id,
        &load_conditions,
    );
    // The prose strand joins here rather than inside `explain`: a captured prose region
    // is a row keyed by the host's address, not a decidable feature of the member corpus
    // every other strand ranges over, so it rides the reads this verb already made
    // instead of widening the corpus `explain` and the gate share.
    //
    // Both faces, unioned: a committed layout host's spans are lock rows off the document
    // this read already parsed, while a **local**-locus host's never enter the lock and
    // reach here only on the family's own read ([`compose::LockFamily::local_layout_prose`]).
    // One narration over the two, so an author asking about a member is told what its
    // document captured regardless of which face its kind is committed under.
    if let Species::Member(name) = resolve(
        &by_kind,
        &roster,
        &contracts,
        &declarations.patterns,
        target,
    ) {
        // What to edit comes before why it holds: the source strand leads.
        let source = source_strand(&declarations.member_sources, &by_kind, name);
        if !source.is_empty() {
            narration = format!("{source}\n{narration}");
        }
        let mut prose_rows = drift::layout_prose_from_doc(&lock_doc)?;
        prose_rows.extend(local_layout_prose);
        let strand = prose_strand(&prose_rows, name);
        if !strand.is_empty() {
            narration.push('\n');
            narration.push_str(&strand);
        }
        let root = compose::root_contract(&declarations.clauses, &declarations.assembly)?;
        let listings = listings_by_kind(
            by_kind.keys().copied(),
            &contracts,
            &root,
            &|kind, listed| compose::is_kind_or_subkind(&declared_kinds, kind, listed),
        );
        let load = load_strand(
            name,
            &by_kind,
            &registrations,
            &listings,
            &gate_states,
            &homes,
            &selections,
            &repo_files,
        );
        if !load.is_empty() {
            narration.push('\n');
            narration.push_str(&load);
        }
        let matches = runtime_match_strand(name, &by_kind);
        if !matches.is_empty() {
            narration.push('\n');
            narration.push_str(&matches);
        }
        let version = crate::tool::version_strand(
            &declarations.nested_members,
            &workspace,
            harness_root,
            name,
        )?;
        if !version.is_empty() {
            narration.push('\n');
            narration.push_str(&version);
        }
    }
    Ok(narration)
}

#[cfg(test)]
mod impact_tests {
    //! Unit proofs of the four `impact` strands over hand-built graph inputs — the
    //! directive and reachability strands especially, which need an *importer* kind
    //! (a custom kind composing a `directives` primitive and a registration) the built-in
    //! skill/rule fixtures the e2e drives don't carry. The requirement strands are also
    //! e2e-proven in `tests/it/read_verbs.rs`.

    use super::*;
    use crate::extract::EmbeddedMember;

    /// A member's [`Features`] as `impact` reads them: its id, the requirements it opts
    /// into, and its `description` field (a blank one is a dead description-trigger
    /// world-edge). Body-derived features are inert here — `impact` reads the join,
    /// directive, and registration data, all set explicitly.
    fn feature(id: &str, satisfies: &[&str], description: Option<&str>) -> Features {
        let mut fields = BTreeMap::new();
        if let Some(text) = description {
            fields.insert(
                "description".to_string(),
                serde_json::Value::String(text.to_string()),
            );
        }
        Features {
            fields,
            body_lines: 1,
            rendered_lines: Some(1),
            source_dir: Some(id.to_string()),
            satisfies: satisfies.iter().map(|s| (*s).to_string()).collect(),
            ..crate::test_support::features(id)
        }
    }

    /// A `required`/advisory requirement with everything else defaulted — the roster
    /// entry the coverage strand reads.
    fn req(name: &str, required: bool) -> Requirement {
        Requirement {
            fill: Default::default(),
            name: name.to_string(),
            prose: None,
            kind: None,
            required,
            clauses: Vec::new(),
            verifier: None,
        }
    }

    /// A `(kind, id)` → `(kind, id)` `at-import` directive edge.
    fn directive(from: (&str, &str), to: (&str, &str)) -> ResolvedEdge {
        ResolvedEdge {
            from: (from.0.to_string(), from.1.to_string()),
            field: DIRECTIVE_FIELD.to_string(),
            to: (to.0.to_string(), to.1.to_string()),
        }
    }

    #[test]
    fn a_sole_satisfier_removal_leaves_its_required_requirement_unfilled() {
        // `solo` is the only member filling the required `r1`; removing it drops coverage
        // to zero, a gate failure. `r2` has two satisfiers, so `pair-a`'s removal strands
        // nothing there.
        let roster = BTreeMap::from([
            ("r1".to_string(), req("r1", true)),
            ("r2".to_string(), req("r2", true)),
        ]);
        let skills = [
            feature("solo", &["r1"], Some("d")),
            feature("pair-a", &["r2"], Some("d")),
            feature("pair-b", &["r2"], Some("d")),
        ];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("skill", &skills[..])]);
        let registrations = BTreeMap::new();
        let index = build_member_index(&by_kind);

        let solo = impact_impl(
            &roster,
            &BTreeSet::new(),
            &by_kind,
            &registrations,
            &[],
            &[],
            &Default::default(),
            &[],
            &index,
            "solo",
        );
        assert!(
            solo.contains("Requirements left unfilled (it is the only member filling them):"),
            "{solo}"
        );
        assert!(solo.contains("`r1` — required"), "{solo}");
        assert!(solo.contains("fails the gate"), "{solo}");

        let pair = impact_impl(
            &roster,
            &BTreeSet::new(),
            &by_kind,
            &registrations,
            &[],
            &[],
            &Default::default(),
            &[],
            &index,
            "pair-a",
        );
        assert!(
            pair.contains("Requirements left unfilled: none"),
            "a non-sole satisfier strands no requirement: {pair}"
        );
    }

    #[test]
    fn removing_an_imported_member_unbacks_the_import() {
        // `hub` `@import`s `leaf`; removing `leaf`'s file leaves that import backing
        // nothing — an unbacked pointer, the silent-context-loss class made author-time.
        let empty = BTreeMap::new();
        let docs = [
            feature("hub", &[], Some("d")),
            feature("leaf", &[], Some("d")),
        ];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("doc", &docs[..])]);
        let registrations = BTreeMap::new();
        let edges = [directive(("doc", "hub"), ("doc", "leaf"))];
        let index = build_member_index(&by_kind);

        let out = impact_impl(
            &empty,
            &BTreeSet::new(),
            &by_kind,
            &registrations,
            &[],
            &[],
            &Default::default(),
            &edges,
            &index,
            "leaf",
        );
        assert!(out.contains("Directive edges left unbacked"), "{out}");
        assert!(
            out.contains("`hub` (doc) imports it via `@at-import`"),
            "{out}"
        );

        // `hub` imports but is not imported, so nothing points *at* it.
        let out = impact_impl(
            &empty,
            &BTreeSet::new(),
            &by_kind,
            &registrations,
            &[],
            &[],
            &Default::default(),
            &edges,
            &index,
            "hub",
        );
        assert!(out.contains("Directive edges left unbacked: none"), "{out}");
    }

    #[test]
    fn removing_a_live_importer_unreaches_its_dead_dependent() {
        // `leaf` has a blank `description` — its own description-trigger world-edge is
        // dead — but `hub` (live) `@import`s it, carrying its liveness. Removing `hub`
        // leaves `leaf` with no live importer, so its reachability dies.
        let empty = BTreeMap::new();
        let docs = [
            feature("hub", &[], Some("present")),
            feature("leaf", &[], Some("")),
        ];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("doc", &docs[..])]);
        let registrations = BTreeMap::from([(
            "doc",
            vec![Registration::DescriptionTrigger {
                field: "description".to_string(),
            }],
        )]);
        let edges = [directive(("doc", "hub"), ("doc", "leaf"))];
        let index = build_member_index(&by_kind);

        let out = impact_impl(
            &empty,
            &BTreeSet::new(),
            &by_kind,
            &registrations,
            &[],
            &[],
            &Default::default(),
            &edges,
            &index,
            "hub",
        );
        assert!(out.contains("Reachability that dies with it"), "{out}");
        assert!(
            out.contains("`leaf` (doc) — its own registration is dead"),
            "{out}"
        );

        // Removing `leaf` orphans nobody — it imports nothing.
        let out = impact_impl(
            &empty,
            &BTreeSet::new(),
            &by_kind,
            &registrations,
            &[],
            &[],
            &Default::default(),
            &edges,
            &index,
            "leaf",
        );
        assert!(
            out.contains("Reachability that dies with it: none"),
            "{out}"
        );
    }

    #[test]
    fn an_unknown_member_is_a_clean_read() {
        // A name no member bears is not an error — `impact` names it absent and the
        // caller still exits zero (the read family is never a gate).
        let empty = BTreeMap::new();
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
        let registrations = BTreeMap::new();
        let index = build_member_index(&by_kind);
        let out = impact_impl(
            &empty,
            &BTreeSet::new(),
            &by_kind,
            &registrations,
            &[],
            &[],
            &Default::default(),
            &[],
            &index,
            "ghost",
        );
        assert!(
            out.contains("No member named `ghost` is in the surface"),
            "{out}"
        );
        // The not-found message names no built-in kind literally.
        assert!(!out.contains("skill"), "{out}");
        assert!(!out.contains("rule"), "{out}");
    }

    #[test]
    fn why_unknown_member_names_no_built_in_kind() {
        // `why`'s not-found message for an unknown member names the authored surface
        // generically, without hardcoding `skill` or `rule`.
        let custom = Vec::new();
        let roster = BTreeMap::new();
        let contracts = BTreeMap::new();
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
        let out = why(&custom, &roster, &contracts, &by_kind, &[], &[], "ghost");
        assert!(
            out.contains("No member named `ghost` is in the surface"),
            "{out}"
        );
        assert!(!out.contains("skill"), "{out}");
        assert!(!out.contains("rule"), "{out}");
    }

    #[test]
    fn context_unknown_member_names_no_built_in_kind() {
        // `context`'s not-found message for an unknown member names the authored surface
        // generically, without hardcoding `skill` or `rule`.
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::new();
        let citations: Vec<Citation> = Vec::new();
        let index = build_member_index(&by_kind);
        let out = context_member_impl(&by_kind, &citations, &index, "ghost");
        assert!(
            out.contains("No member named `ghost` is in the surface"),
            "{out}"
        );
        assert!(!out.contains("skill"), "{out}");
        assert!(!out.contains("rule"), "{out}");
    }

    /// A nested-member-bearing member for the leaf-grain proofs — one `decision`
    /// member with a `chosen` prose leaf, the serialized shape `impact` reads at leaf
    /// grain. The e2e drives carry nested members only through a custom kind, so the
    /// leaf strand is unit-proven here beside the directive/reachability strands.
    fn nested_member(id: &str) -> Features {
        let mut features = feature(id, &[], Some("d"));
        features.nested_members = vec![EmbeddedMember {
            kind: "decision".to_string(),
            key: "surface-authority".to_string(),
            leaves: BTreeMap::from([("chosen".to_string(), "the surface is canonical".into())]),
            members: Vec::new(),
        }];
        features
    }

    #[test]
    fn a_leaf_address_reports_citations_separately_from_fallout() {
        // `impact` on a leaf address resolves the leaf against the serialized
        // nested-member leaves, reports the citing one-way edge under its own heading
        // (never fallout), and states the leaf is obligation-free — deleting or
        // rewording it is never blocked.
        let members = [nested_member("20-surface")];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);
        let citations = [Citation {
            from_kind: "spec".to_string(),
            from: "45-governance".to_string(),
            target: MemberAddress {
                member: "20-surface".to_string(),
                kind: "decision".to_string(),
                key: "surface-authority".to_string(),
                child_path: "chosen".to_string(),
            },
        }];

        let out = impact_leaf(
            &by_kind,
            &citations,
            "20-surface/decision/surface-authority/chosen",
        );

        // Resolved against the lock and reported at leaf grain.
        assert!(
            out.contains("Leaf `20-surface/decision/surface-authority/chosen` (spec)"),
            "{out}"
        );
        assert!(
            out.contains("Authored value: \"the surface is canonical\""),
            "{out}"
        );
        // Citations precede — and are distinct from — fallout.
        let citations_at = out.find("Citations (").expect("a citations heading");
        let fallout_at = out.find("Fallout:").expect("a fallout heading");
        assert!(
            citations_at < fallout_at,
            "citations are reported separately from fallout: {out}"
        );
        assert!(out.contains("`45-governance` (spec) cites it"), "{out}");
        // Obligation-free: the leaf carries no gating fallout and a rewrite is never blocked.
        assert!(out.contains("Fallout: none"), "{out}");
        assert!(out.contains("never blocked by its citations"), "{out}");
    }

    #[test]
    fn a_leaf_head_resolves_at_a_nested_host_and_at_a_bare_id_alike() {
        // Three head spellings name one leaf. A **nested** host's id *is* its whole
        // host-qualified address, the head the SDK's leaf writer spells beneath one; a
        // top-level host's is spelled `<kind>:<name>` by that same writer; and the bare
        // id a lock committed before it still reads. All three go through the grammar's
        // one reader, so none of them resolves by a second parse of its own.
        let members = [
            nested_member("20-surface"),
            nested_member("spec:20-surface/page/intro"),
        ];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);

        for head in [
            "spec:20-surface/page/intro",
            "spec:20-surface",
            "20-surface",
        ] {
            let address = format!("{head}/decision/surface-authority/chosen");
            let parsed = parse_leaf_address(&address).expect("an even count is leaf grain");
            assert_eq!(
                resolve_leaf(&by_kind, &parsed),
                Some(("spec".to_string(), "the surface is canonical")),
                "`{address}` resolves"
            );
        }

        // And a head naming no member resolves nowhere — the bare name of a nested host,
        // which is exactly what a leaf row headed off `member.name` used to spell.
        let orphan = "intro/decision/surface-authority/chosen";
        let parsed = parse_leaf_address(orphan).expect("an even count is leaf grain");
        assert_eq!(
            resolve_leaf(&by_kind, &parsed),
            None,
            "`{orphan}` names nobody"
        );
    }

    #[test]
    fn a_leaf_with_no_citation_names_zero_citers() {
        // Absent any citing edge, the leaf still resolves and reports — the citations
        // heading names none, the floor's standing state (floor leaves carry no mentions).
        let members = [nested_member("20-surface")];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);

        let out = impact_leaf(
            &by_kind,
            &[],
            "20-surface/decision/surface-authority/chosen",
        );
        assert!(out.contains("none — no member cites it"), "{out}");
        assert!(out.contains("Fallout: none"), "{out}");
    }

    #[test]
    fn an_unresolved_or_malformed_leaf_address_is_a_clean_read() {
        // Both an address naming no live leaf and an ill-formed one are reads, not gates —
        // narrated plainly so the caller still exits zero.
        let members = [nested_member("20-surface")];
        let by_kind: BTreeMap<&str, &[Features]> = BTreeMap::from([("spec", &members[..])]);

        let missing = impact_leaf(
            &by_kind,
            &[],
            "20-surface/decision/surface-authority/rejected",
        );
        assert!(
            missing.contains("No leaf `20-surface/decision/surface-authority/rejected`"),
            "{missing}"
        );

        let malformed = impact_leaf(&by_kind, &[], "20-surface/decision");
        assert!(
            malformed.contains("is not a well-formed leaf address"),
            "{malformed}"
        );
    }
}
