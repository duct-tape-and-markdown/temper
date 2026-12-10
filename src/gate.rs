//! The gate verb: linting a harness against the active contract.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::admissibility;
use crate::builtin_kind;
use crate::check;
use crate::compose;
use crate::contract::{self, Contract};
use crate::coverage;
use crate::coverage_note;
use crate::dial;
use crate::drift;
use crate::engine;
use crate::extract;
use crate::graph;
use crate::import;
use crate::install;
use crate::kind::{self, CustomKind};
use crate::member_address;
use crate::roster;

/// One kind's discovered members as [`two_greens_dispatch`] judges them: their features,
/// and the documented field defaults the kind's format reads them at.
#[derive(Clone, Copy)]
struct Members<'a> {
    features: &'a [extract::Features],
    field_defaults: &'a engine::FieldDefaults,
    /// Each member's load moment, the registration fact a `loads` guard reads.
    load_moments: &'a engine::LoadMoments,
    /// The ids of the members whose frontmatter the kind's leniency forgave.
    forgiven: &'a BTreeSet<String>,
    /// The kind's registration channels, for an at-locus kind — the facts a `loads`
    /// guard's moment is read from. [`None`] for an embedded kind, whose members load
    /// with their host and whose `loads` guard the locus already refuses.
    channels: Option<&'a [kind::Registration]>,
}

/// Dispatch a single kind through the shared "two-greens" contract validation:
/// admissibility (contract checks the definition) then conformance (artifacts
/// check the contract), the members read at their kind's documented field defaults.
/// Returns the contract as dialed at the kind's own enforcement mode, and the collected
/// diagnostics.
///
/// The dial's softening is inert under `block`, and whether it binds is each member's
/// own mode's to decide ([`compose::EnforcementModes::for_member`]): a member whose mode
/// falls on the other side of `block` from its kind's is judged by the contract dialed at
/// its own.
#[allow(clippy::too_many_arguments)]
fn two_greens_dispatch(
    kind: &str,
    mut contract: Contract,
    mut inherited: Vec<contract::Clause>,
    locus: &engine::Locus,
    members: Members<'_>,
    dial: Option<&dial::Dial>,
    modes: &compose::EnforcementModes,
    dialed: &mut BTreeSet<String>,
) -> (Contract, Vec<check::Diagnostic>) {
    let mut diagnostics = Vec::new();
    let kind_mode = modes.for_kind(kind);
    let softening_inert = |mode| mode == compose::EnforcementMode::Block;
    // The members whose own mode reads the dial the other way from their kind's, with the
    // undialed contract their judge is dialed from. Empty without a dial or an override,
    // the common case, which then clones nothing.
    let diverging: Vec<extract::Features> = match dial {
        Some(_) => members
            .features
            .iter()
            .filter(|member| {
                let mode = modes.for_member(&member_address::address_of(kind, &member.id));
                softening_inert(mode) != softening_inert(kind_mode)
            })
            .cloned()
            .collect(),
        None => Vec::new(),
    };
    let undialed = (!diverging.is_empty()).then(|| (contract.clone(), inherited.clone()));

    if let Some(dial) = dial {
        dialed.extend(dial.apply(kind_mode, &mut contract.clauses));
        dialed.extend(dial.apply(kind_mode, &mut inherited));
    }

    // Inherited clauses passed admissibility at their base's own dispatch; a subkind
    // member is judged by them and its own together, so `closed-keys` admits both
    // contracts' declared keys.
    diagnostics.extend(engine::admissibility(&contract, locus));
    if let Some(channels) = members.channels {
        diagnostics.extend(engine::contentless_loads_guards(
            &contract,
            kind,
            !channels.iter().any(carries_content),
        ));
    }
    // A peer clause decides over the kind's whole by-kind selection, which only exists
    // once every dispatcher has run: `engine::judge_members` judges it there, so an
    // inherited one is withheld here with the kind's own, `when`-nested ones included.
    let whole = |contract: &Contract, inherited: Vec<contract::Clause>| {
        let mut whole = Contract {
            clauses: inherited,
            ..contract.clone()
        };
        whole.clauses.extend(contract.clauses.iter().cloned());
        whole.clauses = engine::split_peer_clauses(whole.clauses).0;
        whole
    };
    let validate = |contract: &Contract, features: &[extract::Features]| {
        engine::validate_as_read(
            contract,
            features,
            members.field_defaults,
            members.load_moments,
            members.forgiven,
        )
    };
    let kind_whole = whole(&contract, inherited);
    match (dial, undialed) {
        (Some(dial), Some((mut own_contract, mut own_inherited))) => {
            let own_mode = if softening_inert(kind_mode) {
                compose::EnforcementMode::Warn
            } else {
                compose::EnforcementMode::Block
            };
            dialed.extend(dial.apply(own_mode, &mut own_contract.clauses));
            dialed.extend(dial.apply(own_mode, &mut own_inherited));
            let diverging_ids: BTreeSet<&str> =
                diverging.iter().map(|member| member.id.as_str()).collect();
            let at_kind: Vec<extract::Features> = members
                .features
                .iter()
                .filter(|member| !diverging_ids.contains(member.id.as_str()))
                .cloned()
                .collect();
            diagnostics.extend(validate(&kind_whole, &at_kind));
            diagnostics.extend(validate(&whole(&own_contract, own_inherited), &diverging));
        }
        _ => diagnostics.extend(validate(&kind_whole, members.features)),
    }

    (contract, diagnostics)
}

/// Every discovered member of a **committed** kind, across both at-locus dispatchers,
/// split by the content class that decides which lock evidence answers for it: a layout
/// document's whole trace is the declaration rows `emit` lowered it into, a file
/// document's is its projection provenance row.
#[derive(Default)]
struct CommittedMemberSites {
    /// Members of a layout-content kind.
    layout: Vec<drift::LayoutMemberSite>,
    /// Members of a file-content kind at a governed locus.
    file: Vec<drift::LocusMemberSite>,
}

/// Which of `CommittedMemberSites`'s two populations a kind's members join, or `None`
/// for a kind neither asks about. Public because the guard reads the same answer
/// (`temper guard`'s governed loci are exactly the [`SiteClass::File`] kinds), so the
/// verb that judges one write and the verb that judges the tree cannot classify a kind
/// two ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteClass {
    /// A layout-content kind: its members' lock evidence is a declaration row.
    Layout,
    /// A file-content kind at a governed locus: its members' evidence is a provenance row.
    File,
}

/// The content class `kind`'s discovered members belong to, or `None` where the lock is
/// owed no per-member evidence about them.
///
/// The file arm's three conjuncts each carry weight. `Content::File` drops the four
/// registration kinds — a hook, an installed plugin, a known marketplace, an MCP server
/// are `Content::Fields` members of a host manifest, whose lock residue is a
/// `[[declaration.registration]]` row and never a provenance row, so asking the
/// provenance rows about them would forge a finding over every one of them. `governs`
/// drops a nested-file child, whose path composes from its host and which holds no
/// rollup row of its own. `commitment` drops a local-locus kind, whose rows are derived
/// at read time ([`compose::assemble_lock_family`]) and were never the lock's to carry.
///
/// The one answer `check` and `temper guard` both read: a kind the guard binds a locus
/// for is a kind whose members `check` asks the lock about, and no other.
#[must_use]
pub fn site_class(kind: &CustomKind) -> Option<SiteClass> {
    if kind.commitment == Some(kind::Commitment::Local) {
        return None;
    }
    match kind.content {
        kind::Content::Layout(_) => Some(SiteClass::Layout),
        kind::Content::File if kind.governs.is_some() => Some(SiteClass::File),
        kind::Content::File | kind::Content::Fields => None,
    }
}

/// Every member whose template's absence gate is closed on disk under `harness_root`,
/// with the reason [`graph::reachable`] names: which gate shut — launch or on demand —
/// and the document whose presence shut it. The shut half of [`absence_gate_states`].
fn absence_gated(
    harness_root: &Path,
    overlaid_builtin_kinds: &BTreeMap<String, CustomKind>,
    builtin: &BTreeMap<String, compose::KindUnitsAndFeatures>,
    custom: &[(CustomKind, compose::KindUnitsAndFeatures)],
) -> graph::AbsenceGated {
    shut_gates(
        &absence_gate_states(harness_root, overlaid_builtin_kinds, builtin, custom),
        overlaid_builtin_kinds,
    )
}

/// The shut members of a gate-state map, each with the reason the reach judge names —
/// a built-in kind's ([`kind::AbsenceClosure::builtin_reason`]) naming the default
/// instruction-files assumption its gate is judged at.
pub(crate) fn shut_gates(
    states: &BTreeMap<graph::Node, kind::AbsenceGateState>,
    overlaid_builtin_kinds: &BTreeMap<String, CustomKind>,
) -> graph::AbsenceGated {
    states
        .iter()
        .filter_map(|(node, state)| match state {
            kind::AbsenceGateState::Shut(closure) => {
                let reason = if overlaid_builtin_kinds.contains_key(&node.0) {
                    closure.builtin_reason()
                } else {
                    closure.reason()
                };
                Some((node.clone(), reason))
            }
            kind::AbsenceGateState::Open(_) => None,
        })
        .collect()
}

/// The absence-gate state of every member whose template carries one, open or shut, as
/// it stands on disk under `harness_root`. The built-ins pair with their discovered units
/// exactly as [`committed_member_sites`] pairs them, so the judge and the site walk
/// range over one member set.
pub(crate) fn absence_gate_states(
    harness_root: &Path,
    overlaid_builtin_kinds: &BTreeMap<String, CustomKind>,
    builtin: &BTreeMap<String, compose::KindUnitsAndFeatures>,
    custom: &[(CustomKind, compose::KindUnitsAndFeatures)],
) -> BTreeMap<graph::Node, kind::AbsenceGateState> {
    let builtin_pairs = overlaid_builtin_kinds
        .iter()
        .filter_map(|(name, kind)| builtin.get(name).map(|uaf| (kind, uaf)));
    let custom_pairs = custom.iter().map(|(kind, uaf)| (kind, uaf));
    builtin_pairs
        .chain(custom_pairs)
        .flat_map(|(kind, uaf)| {
            kind_absence_gate_states(harness_root, kind, uaf)
                .into_iter()
                .map(|(id, state)| ((kind.name.clone(), id), state))
        })
        .collect()
}

/// [`absence_gate_states`] over one kind's units, by unit id — empty where no template
/// of the kind carries a gate.
fn kind_absence_gate_states(
    harness_root: &Path,
    kind: &CustomKind,
    uaf: &compose::KindUnitsAndFeatures,
) -> BTreeMap<String, kind::AbsenceGateState> {
    if kind.absence_gates.is_empty() {
        return BTreeMap::new();
    }
    uaf.units
        .iter()
        .filter_map(|unit| {
            let source_path = crate::path::relativize_walked(&unit.source_path, harness_root)?;
            let state = kind.absence_gate(&source_path, |candidate| {
                harness_root.join(candidate).is_file()
            })?;
            Some((unit.id.clone(), state))
        })
        .collect()
}

/// The [home](kind::member_home) of every member whose kind registers
/// [`OnReadBeneath`](kind::Registration::OnReadBeneath) or a
/// [`PathsListing`](kind::Registration::PathsListing), harness-relative and `/`-joined
/// — the empty string for the harness root. The placement those channels read, paired with the discovered units exactly as [`absence_gate_states`] pairs them.
pub(crate) fn read_beneath_homes(
    harness_root: &Path,
    overlaid_builtin_kinds: &BTreeMap<String, CustomKind>,
    builtin: &BTreeMap<String, compose::KindUnitsAndFeatures>,
    custom: &[(CustomKind, compose::KindUnitsAndFeatures)],
) -> BTreeMap<graph::Node, String> {
    let builtin_pairs = overlaid_builtin_kinds
        .iter()
        .filter_map(|(name, kind)| builtin.get(name).map(|uaf| (kind, uaf)));
    let custom_pairs = custom.iter().map(|(kind, uaf)| (kind, uaf));
    builtin_pairs
        .chain(custom_pairs)
        .flat_map(|(kind, uaf)| {
            kind_read_beneath_homes(harness_root, kind, uaf)
                .into_iter()
                .map(|(id, home)| ((kind.name.clone(), id), home))
        })
        .collect()
}

/// [`read_beneath_homes`] over one kind's units, by unit id — empty where the kind
/// registers neither [`OnReadBeneath`](kind::Registration::OnReadBeneath) nor a
/// [`PathsListing`](kind::Registration::PathsListing), whose nested member is listed once
/// a file beneath its home is read.
fn kind_read_beneath_homes(
    harness_root: &Path,
    kind: &CustomKind,
    uaf: &compose::KindUnitsAndFeatures,
) -> BTreeMap<String, String> {
    if !kind.registration.iter().any(|channel| {
        matches!(
            channel,
            kind::Registration::OnReadBeneath | kind::Registration::PathsListing { .. }
        )
    }) {
        return BTreeMap::new();
    }
    uaf.units
        .iter()
        .filter_map(|unit| {
            let source_path = crate::path::relativize_walked(&unit.source_path, harness_root)?;
            let home = kind::member_home(&source_path)?;
            Some((
                unit.id.clone(),
                crate::path::HarnessRelativePath::from_path(home).to_string(),
            ))
        })
        .collect()
}

/// Where a member sits, as its load moment reads it: the absence gate its template
/// carries, if any, its [home](kind::member_home) where [`read_beneath_homes`] gives it
/// one, and the edge fields under which
/// a committed member selects it ([`selections`]).
#[derive(Clone, Copy)]
pub(crate) struct Placement<'a> {
    pub gate: Option<&'a kind::AbsenceGateState>,
    pub home: Option<&'a str>,
    pub selected_by: &'a [String],
}

/// Each selected member's selecting edge fields, by `(kind, id)` — what a
/// [`Selected`](kind::Registration::Selected) channel reads.
pub(crate) type Selections = BTreeMap<graph::Node, Vec<String>>;

/// The [`Selections`] over every field a declared [`Selected`](kind::Registration::Selected)
/// channel names, read off the corpus's declared `edges` through
/// [`graph::selected_members`] — the one derivation the `loads` guard and `explain` share.
pub(crate) fn selections<'k>(
    channels: impl IntoIterator<Item = &'k kind::Registration>,
    edges: &[compose::Edge],
    by_kind: &BTreeMap<&str, &[extract::Features]>,
) -> Selections {
    let fields: BTreeSet<&str> = channels
        .into_iter()
        .filter_map(|channel| match channel {
            kind::Registration::Selected { field } => Some(field.as_str()),
            _ => None,
        })
        .collect();
    let mut selections = Selections::new();
    for field in fields {
        for node in graph::selected_members(edges, by_kind, field) {
            selections.entry(node).or_default().push(field.to_string());
        }
    }
    selections
}

/// When one registration channel loads `member` into context — the one derivation both
/// the `loads` guard ([`member_load_moment`]) and `explain`'s narration read. **On
/// demand** where an [`Always`](kind::Registration::Always) member sits behind an
/// on-demand absence gate, an [`OnReadBeneath`](kind::Registration::OnReadBeneath)
/// member is homed below the harness root, or a
/// [`PathsMatch`](kind::Registration::PathsMatch) member declares globs or waits on a
/// sibling subdirectory registration, and wherever an invoking channel
/// ([`UserInvoked`](kind::Registration::UserInvoked),
/// [`DescriptionTrigger`](kind::Registration::DescriptionTrigger),
/// [`PathsListing`](kind::Registration::PathsListing)) loads the body on invocation —
/// its listing is the listing budget's, never the load — and wherever an
/// [`OnRead`](kind::Registration::OnRead) member waits on its host's read; else **at
/// launch**. A
/// [`Selected`](kind::Registration::Selected) member loads at launch where a committed
/// edge under its field selects it, and has no moment the tree can show where none does.
/// [`None`] for a channel whose member's content never enters context
/// ([`carries_content`]).
pub(crate) fn channel_load_moment(
    channel: &kind::Registration,
    channels: &[kind::Registration],
    member: &extract::Features,
    placement: Placement<'_>,
) -> Option<contract::LoadMoment> {
    use contract::LoadMoment::{Launch, OnDemand};
    if !carries_content(channel) {
        return None;
    }
    let beneath_a_subdirectory = placement.home.is_some_and(|home| !home.is_empty());
    let on_demand = match channel {
        kind::Registration::Always => matches!(
            placement.gate,
            Some(
                kind::AbsenceGateState::Open(kind::AbsenceGateScope::OnDemand)
                    | kind::AbsenceGateState::Shut(kind::AbsenceClosure {
                        scope: kind::AbsenceGateScope::OnDemand,
                        ..
                    })
            )
        ),
        kind::Registration::OnReadBeneath => beneath_a_subdirectory,
        kind::Registration::PathsMatch { field } => {
            !graph::declared_globs(member, field).is_empty()
                || (beneath_a_subdirectory && channels.contains(&kind::Registration::OnReadBeneath))
        }
        kind::Registration::UserInvoked
        | kind::Registration::DescriptionTrigger { .. }
        | kind::Registration::PathsListing { .. }
        | kind::Registration::OnRead => true,
        kind::Registration::Selected { field } => {
            return placement.selected_by.contains(field).then_some(Launch);
        }
        kind::Registration::Event { .. }
        | kind::Registration::Connection
        | kind::Registration::Enablement { .. }
        | kind::Registration::Registry => unreachable!("refused by `carries_content` above"),
    };
    Some(if on_demand { OnDemand } else { Launch })
}

/// Whether `channel` carries its member's own content into context — the one test behind
/// both [`channel_load_moment`]'s [`None`] and the refusal of a `loads` guard over a kind
/// none of whose channels does. An event's handler executes, a connected server, an
/// enabled plugin and a registered marketplace reach the world, and none of them enters
/// context as content; every other channel loads its member at some moment.
fn carries_content(channel: &kind::Registration) -> bool {
    !matches!(
        channel,
        kind::Registration::Event { .. }
            | kind::Registration::Connection
            | kind::Registration::Enablement { .. }
            | kind::Registration::Registry
    )
}

/// A member's [load moment](contract::LoadMoment) over every channel its kind
/// registers: on demand where any loading channel is, at launch where all are, and
/// [`None`] where none of them loads it — a `loads` guard is silent over that member.
pub(crate) fn member_load_moment(
    channels: &[kind::Registration],
    member: &extract::Features,
    placement: Placement<'_>,
) -> Option<contract::LoadMoment> {
    channels
        .iter()
        .filter_map(|channel| channel_load_moment(channel, channels, member, placement))
        .max()
}

/// Each of one kind's members' [load moment](contract::LoadMoment), by member id —
/// [`member_load_moment`] at the member's placement on disk under `harness_root`.
fn load_moments(
    harness_root: &Path,
    kind: &CustomKind,
    uaf: &compose::KindUnitsAndFeatures,
    selections: &Selections,
) -> engine::LoadMoments {
    let homes = kind_read_beneath_homes(harness_root, kind, uaf);
    let gates = kind_absence_gate_states(harness_root, kind, uaf);
    uaf.units
        .iter()
        .zip(&uaf.features)
        .filter_map(|(unit, features)| {
            let placement = Placement {
                gate: gates.get(&unit.id),
                home: homes.get(&unit.id).map(String::as_str),
                selected_by: selections
                    .get(&(kind.name.clone(), features.id.clone()))
                    .map_or(&[], Vec::as_slice),
            };
            member_load_moment(&kind.registration, features, placement)
                .map(|moment| (features.id.clone(), moment))
        })
        .collect()
}

/// One site walk over every discovered kind, collecting each admitted member into its
/// content class's population ([`site_class`] is the sole admission predicate).
fn committed_member_sites(
    harness_root: &Path,
    overlaid_builtin_kinds: &BTreeMap<String, CustomKind>,
    builtin: &BTreeMap<String, compose::KindUnitsAndFeatures>,
    custom: &[(CustomKind, compose::KindUnitsAndFeatures)],
) -> CommittedMemberSites {
    // A built-in's commitment is not the author's to respell, so the two dispatchers'
    // members are tagged apart here — the one fact the `local` remedy turns on.
    let builtin_pairs = overlaid_builtin_kinds
        .iter()
        .filter_map(|(name, kind)| builtin.get(name).map(|uaf| (kind, uaf, false)));
    let custom_pairs = custom.iter().map(|(kind, uaf)| (kind, uaf, true));
    let mut sites = CommittedMemberSites::default();
    for (kind, uaf, is_custom) in builtin_pairs.chain(custom_pairs) {
        let Some(class) = site_class(kind) else {
            continue;
        };
        for unit in &uaf.units {
            let Some(source_path) = crate::path::relativize_walked(&unit.source_path, harness_root)
            else {
                continue;
            };
            match class {
                SiteClass::Layout => sites.layout.push(drift::LayoutMemberSite {
                    member: member_address::address_of(&kind.name, &unit.id),
                    source_path,
                }),
                SiteClass::File => sites.file.push(drift::LocusMemberSite {
                    kind: kind.name.clone(),
                    gate: kind.absence_gate(&source_path, |candidate| {
                        harness_root.join(candidate).is_file()
                    }),
                    source_path,
                    custom: is_custom,
                }),
            }
        }
    }
    sites
}

/// Produce the merged diagnostic set for a surface `workspace` against the active
/// by-kind contracts, with the [`check::Announcement`] of the inputs that judged it —
/// the shared gate behind both `check` and the session-start
/// reporter. `harness_root` is the
/// directory a member's source path and a script verifier's path resolve against (the
/// CWD for a two-step `check`, the harness path for the one-shot gate). `layers` names
/// the policy locks this invocation joins, top of the layer stack.
pub fn gate(
    workspace: &Path,
    harness_root: &Path,
    layers: &[std::path::PathBuf],
) -> miette::Result<(Vec<check::Diagnostic>, check::Announcement)> {
    gate_in(&import::Discovery::new(harness_root), workspace, layers)
}

/// The rule id of the non-emptiness refusal (`specs/model/contract.md`,
/// "well-formedness"): a fixed check, never a clause, so it reports under its own
/// `<area>.<check>` id.
const HARNESS_EMPTY_RULE: &str = "harness.empty";

/// What [`verdict_in`] makes of a root that resolved to no member.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyHarness {
    /// `check`'s reading: a verdict over nothing reads exactly as a clean pass, so an
    /// empty root is a [`HARNESS_EMPTY_RULE`] error.
    Refuse,
    /// `install`'s discovery report: an unadopted project is where adoption starts, so
    /// an empty one is the report's ordinary input, not a failure to show before the
    /// question.
    Admit,
}

/// The non-emptiness refusal over `root`: one error naming the root the run resolved.
fn empty_harness(root: &Path) -> check::Diagnostic {
    check::Diagnostic::error(
        HARNESS_EMPTY_RULE,
        root.display().to_string(),
        format!(
            "no member to check under `{}`: a verdict over nothing would read as a clean \
             pass. Point `check` at the root that holds the harness (its `.claude/`, \
             `CLAUDE.md` or `.temper/`)",
            root.display()
        ),
    )
}

/// The gate's verdict over a caller-held run: [`gate_in`] with a load fault lowered to
/// its one `error` diagnostic ([`check::load_fault`]) rather than propagated, so a
/// harness that cannot be *loaded* still reaches the reporter as a verdict. `subject` is
/// the path the invocation named; where it is not the walked root (a workspace gated
/// against its enclosing root) the announcement states the root, and a fault names the
/// subject.
///
/// A load fault over a lock *another* engine wrote leads with the skew: the
/// `engine-matches` clause that ordinarily says so is judged inside the gate this run
/// never finished (`specs/model/pipeline.md`, "The lock"). That stamp is a failure-path
/// second lock read the healthy run never takes, best-effort — a lock that will not parse
/// passes `None`, *unknown*, never a forged stamp.
#[must_use]
pub fn verdict_in(
    discovery: &import::Discovery,
    workspace: &Path,
    layers: &[std::path::PathBuf],
    subject: &Path,
    empty: EmptyHarness,
) -> (Vec<check::Diagnostic>, check::Announcement) {
    match gate_counted(discovery, workspace, layers) {
        Ok((mut diagnostics, mut announcement, checked)) => {
            if discovery.harness() != subject {
                announcement.harness_root = Some(discovery.harness().display().to_string());
            }
            if checked == 0 && empty == EmptyHarness::Refuse {
                diagnostics.push(empty_harness(discovery.harness()));
            }
            (diagnostics, announcement)
        }
        Err(report) => {
            // A load fault is a finding like any other, so it points at the temper skill the
            // committed lock declares — read off the same document the skew lead is.
            let lock_doc = drift::read_lock_document(workspace).ok();
            let lock_engine = lock_doc.as_ref().and_then(drift::engine_from_doc);
            (
                vec![check::load_fault(
                    &report,
                    subject.display().to_string(),
                    lock_engine.as_deref(),
                )],
                check::Announcement {
                    temper_skill: lock_doc.as_ref().and_then(check::declared_temper_skill),
                    ..check::Announcement::default()
                },
            )
        }
    }
}

/// [`gate`] over a caller-held [`import::Discovery`]: the run's one tree index and bytes
/// owner, rooted at the harness the gate walks, so a verb that discovers or places
/// around its gate (`install`) reads every input through the same owners the gate does.
///
/// # Errors
///
/// As [`gate`].
fn gate_in(
    discovery: &import::Discovery,
    workspace: &Path,
    layers: &[std::path::PathBuf],
) -> miette::Result<(Vec<check::Diagnostic>, check::Announcement)> {
    gate_counted(discovery, workspace, layers)
        .map(|(diagnostics, announcement, _)| (diagnostics, announcement))
}

/// [`gate_in`] that also returns how many members the run checked
/// ([`coverage_note::checked_total`]), the count [`verdict_in`] reads its non-emptiness
/// refusal off.
fn gate_counted(
    discovery: &import::Discovery,
    workspace: &Path,
    layers: &[std::path::PathBuf],
) -> miette::Result<(Vec<check::Diagnostic>, check::Announcement, usize)> {
    let harness_root = discovery.harness();
    // The gate's one read and one parse of the committed lock, shared by every consumer
    // below — the declaration rows this tier judges against and the source-dependency
    // families further down, per the cost doctrine (pinned by
    // `gate_reads_and_parses_the_lock_once`).
    let lock_doc = drift::read_lock_document(workspace)?;
    // The assembly's own declared facts — requirements and edges — ride the lock's
    // declaration rows: `emit` is the sole producer, this is the gate's read side of them.
    // Never gated on a lock's presence — an unadopted harness's lock declares
    // nothing, so this tier is a no-op over it rather than skipped (never a
    // half-adopted state).
    // The stamp is read before any row: which engine wrote the lock decides how its rows
    // read, and a row this engine cannot lift is reported against it (`check::load_fault`).
    let lock_engine = drift::engine_from_doc(&lock_doc);
    // A built-in row another engine snapshotted is stale, never a collision: retired
    // before the family assembles, so every overlay and partition below reads the
    // embedded built-in, and reported beside the `engine-matches` finding.
    let (committed, stale_builtin_rows) = compose::committed_declarations_from_doc(&lock_doc)?;
    // `discovery` is the run's one owner of the fenced tree index, threaded through every
    // discovery call and the stray scan below; pinned at run granularity by
    // [`import::index_pass_count`].
    // The dial's softening is inert under `block`, so the modes are resolved before any
    // contract is, and off the same declarations the family assembles from — a run whose
    // gate and whose guard disagreed about the harness's own posture would be two gates.
    let modes = compose::modes_from_declarations(&committed)?;
    // Empty cache for early assembly; the populated cache is built once `lock_family` returns.
    let empty_cache: compose::ManifestCache = BTreeMap::new();
    let compose::LockFamily {
        declarations,
        joined_clauses,
        joined_requirements,
        joined_members,
        // Patterns are review's to read beside the host's — `explain` narrates them, and
        // no gate rule judges a pattern across scopes.
        joined_patterns: _,
        joined_locks,
        local_members,
        // The gate has no prose consumer — `explain` is the reader — but the destructure
        // stays `..`-free, so a row family added to the family lands here as a compile
        // error rather than a silent drop.
        local_layout_prose: _,
        dial,
        overlaid_builtin_kinds,
        declared_kinds,
    } = compose::assemble_lock_family(discovery, &committed, layers, &empty_cache)?;
    // Every address the dial reached, accumulated across the contracts and selections
    // below: an entry that reached none is the one thing a dial can be wrong about that
    // its own schema cannot catch.
    let mut dialed: BTreeSet<String> = BTreeSet::new();
    let assembly_requirements: BTreeMap<String, compose::Requirement> = {
        let rows = committed
            .requirements
            .iter()
            .map(|row| Ok((row.name.clone(), drift::requirement_from_row(row)?)))
            .collect::<Result<Vec<_>, compose::ClauseRowError>>()?;
        compose::collect_to_btree_refusing_duplicates(rows)?
    };
    let assembly_edges =
        drift::edges_from_declarations(drift::edge_declarations(&declarations, workspace))?;
    // The lifted reference edges the graph predicates and read verbs fold in alongside the
    // declared-field arcs: authored mentions (route-resolved at check — `route_mentions`
    // owns a deferred mention's dangling verdict) and layout prose imports (path-resolved
    // at emit), each lifted off the lock's own declaration family.
    let mut mention_edges = drift::mention_edges_from_declarations(&declarations);
    mention_edges.extend(drift::root_runs_edges_from_declarations(&declarations));
    // The layout-prose imports are kept in their own binding as well: they are half the
    // **import relation** `acyclic` is scoped to (`contract.md`, "well-formedness"),
    // which the mention family is not.
    let layout_import_edges = drift::import_edges_from_doc(&lock_doc)?;
    mention_edges.extend(layout_import_edges.iter().cloned());

    // The generic two-greens over EVERY embedded built-in kind, keyed by its bare row
    // label: each kind's members — resolved by
    // [`compose::kind_units_and_features`] straight off harness disk, shared with `explain`
    // so a read cannot disagree with the gate about which members
    // exist — are dispatched to its default contract and validated, so a discovered `CLAUDE.md`
    // memory member fires its `memory` clauses exactly as a skill/rule does. The resolved
    // features feed straight into `builtin_features`: every built-in's satisfies edges
    // reach the roster/graph/coverage tiers below.
    let mut diagnostics = Vec::new();
    // Per-kind checked-member counts, keyed by bare row label — carried out of
    // the dispatch loop for the advisory coverage note below,
    // so "checked N members" is stated rather than left as bare silence.
    let mut member_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut builtin_features: BTreeMap<String, Vec<extract::Features>> = BTreeMap::new();
    // Each kind's resolved contract, kept past its dispatch loop: the set clauses in it
    // bind to the kind's *whole* by-kind selection, which only exists once every
    // dispatcher has run and `by_kind` is assembled below.
    let mut contracts: BTreeMap<String, Contract> = BTreeMap::new();

    // Build a shared manifest cache: one read per manifest file, shared across all
    // manifest kinds that govern it.
    let manifest_cache = compose::build_manifest_cache(discovery, &declared_kinds)?;

    // Every clause's address is unique across the lock, decided before a single contract
    // is lifted: a clause no finding can name unambiguously cannot be judged usefully.
    diagnostics.extend(admissibility::clause_collision_diagnostics(
        &declarations,
        &joined_clauses,
    ));
    let builtin_defs = builtin_kind::definitions();
    // Every kind's members are read before any kind's contract is dispatched: a
    // `selected` channel's load moment is a fact of *another* kind's members (a settings
    // file's `outputStyle` selects the style), so the selections must exist before the
    // first `loads` guard binds.
    let builtin_units_and_features: BTreeMap<String, compose::KindUnitsAndFeatures> =
        overlaid_builtin_kinds
            .iter()
            .map(|(kind_name, kind)| {
                Ok((
                    kind_name.clone(),
                    compose::kind_units_and_features(
                        kind,
                        discovery,
                        &declarations,
                        &manifest_cache,
                        &declared_kinds,
                    )?,
                ))
            })
            .collect::<miette::Result<_>>()?;
    let (custom_rows, collisions) = compose::partition_kind_rows(&declarations, &builtin_defs)?;
    let custom_units_and_features: Vec<(CustomKind, compose::KindUnitsAndFeatures)> = custom_rows
        .iter()
        .map(|row| {
            let custom_kind = compose::published_kind_lift(&declared_kinds, &row.name)?;
            let uaf = compose::kind_units_and_features(
                custom_kind,
                discovery,
                &declarations,
                &manifest_cache,
                &declared_kinds,
            )?;
            Ok((custom_kind.clone(), uaf))
        })
        .collect::<miette::Result<_>>()?;
    let selections = {
        // The top-level corpus as read so far, borrowed: a selection is a top-level
        // member's edge, so the embedded members composed later take no part.
        let read_by_kind: BTreeMap<&str, &[extract::Features]> = builtin_units_and_features
            .iter()
            .map(|(name, uaf)| (name.as_str(), uaf.features.as_slice()))
            .chain(
                custom_units_and_features
                    .iter()
                    .map(|(kind, uaf)| (kind.name.as_str(), uaf.features.as_slice())),
            )
            .collect();
        selections(
            overlaid_builtin_kinds
                .values()
                .chain(custom_units_and_features.iter().map(|(kind, _)| kind))
                .flat_map(|kind| &kind.registration),
            &assembly_edges,
            &read_by_kind,
        )
    };
    let mut load_moments_by_kind: BTreeMap<String, engine::LoadMoments> = BTreeMap::new();
    for (kind_name, kind) in &overlaid_builtin_kinds {
        // The contract is the lock's declared `clauses` for the kind when it names any,
        // else the embedded default (`builtin_contract`). The invocation's joined clauses
        // are appended *after* that fallback decides, never folded into the rows it reads:
        // a layer's row is not this harness declaring one, so it must never be what tips a
        // built-in off its embedded default and onto a contract of the layer's alone.
        let contract = compose::with_joined_clauses(
            compose::builtin_contract(
                &declarations.clauses,
                &declarations.kinds,
                &declarations.assembly,
                kind_name,
            )?,
            &joined_clauses,
            kind_name,
        )?;
        // Every kind's contract is dialable but the dial's own: its clauses are the
        // envelope the dial document is checked against, so a machine that could soften
        // them could spell its way out of the shape that bounds it. `dial::refusals`
        // reports the entry that tried rather than leaving it silently inert.
        let skip_dial = kind_name == dial::KIND;

        let uaf = &builtin_units_and_features[kind_name];
        let features = &uaf.features;
        let forgiven = uaf.forgiven_ids();
        let moments = load_moments(harness_root, kind, uaf, &selections);
        load_moments_by_kind.insert(kind_name.clone(), moments.clone());

        let (contract, dispatch_diags) = two_greens_dispatch(
            kind_name,
            contract,
            Vec::new(),
            &engine::Locus::Document,
            Members {
                features,
                field_defaults: &kind.field_defaults,
                load_moments: &moments,
                forgiven: &forgiven,
                channels: Some(&kind.registration),
            },
            (!skip_dial).then_some(&dial),
            &modes,
            &mut dialed,
        );
        diagnostics.extend(dispatch_diags);
        diagnostics.extend(uaf.load_faults.clone());
        member_counts.insert(kind_name.clone(), features.len());
        contracts.insert(kind_name.clone(), contract);
        builtin_features.insert(kind_name.clone(), features.clone());
    }

    // Every lock-declared kind that is not one of the embedded built-ins:
    // a
    // built-in's own row is only the overlay `compose::overlay_builtin_kind` already
    // consumes, never a second kind definition. A custom kind carries no embedded
    // default — its whole default contract is the committed lock's own clause rows
    // naming it ([`compose::default_contract_from_rows`]) — but is otherwise
    // dispatched through the identical two-greens the built-in loop above runs.
    let mut custom_kinds: Vec<compose::CustomKindEntry> = Vec::new();
    // The one site among the three dispatchers that can surface a diagnostic. The
    // built-in definitions ride along so each finding can name the facts that diverge
    // from the name's owner, never the bare fact of the collision.
    diagnostics.extend(admissibility::kind_collision_diagnostics(
        &collisions,
        &builtin_defs,
    )?);
    // Two distinct kinds resolving to one `governs` locus would double-route every
    // matching document into both member sets — a document's kind is its position
    // alone, never its content — so a shared locus refuses loud here.
    diagnostics.extend(admissibility::locus_collision_diagnostics(&declared_kinds));
    diagnostics.extend(admissibility::document_locus_collision_diagnostics(
        &declared_kinds,
        discovery,
    ));
    // Two distinct kinds declaring the same collection address would silently union their
    // selections and cross-apply each other's contracts — a manifest registration at one
    // address can own only one kind, so a shared address refuses loud here.
    diagnostics.extend(admissibility::collection_address_collision_diagnostics(
        &declared_kinds,
    ));
    // A kind named for one of the lock's own root keys would have its roll-up rows
    // written at that key and then overwritten — the engine stamp erased, or the whole
    // roll-up array lost — so the name refuses loud here, beside the two collisions
    // between kinds.
    diagnostics.extend(admissibility::reserved_kind_name_diagnostics(
        &declared_kinds,
    ));
    // A declared commitment class the locus cannot carry is decided here, beside the
    // locus's other coherence check, before any member is read under a kind whose own
    // declaration does not hold together.
    diagnostics.extend(admissibility::local_locus_admissibility(&declared_kinds));
    diagnostics.extend(admissibility::registration_locus_admissibility(
        &declared_kinds,
    ));
    // An `at` locus member rooted under the workspace would emit and lock but never be
    // discoverable — discovery fences .temper/ by design — so the admissible set excludes it.
    // A relocation row that re-roots a built-in's `governs` there buries that built-in's
    // members the same way, so the judge ranges over the whole effective set.
    diagnostics.extend(admissibility::at_locus_under_workspace_admissibility(
        &declared_kinds,
    ));
    // A kind declaring more than one verbatim prose region declares a permanent no-op: only
    // the first verbatim prose region can carry text, so declaring a second or later one is
    // a malformed definition.
    diagnostics.extend(admissibility::layout_duplicate_prose_region_admissibility(
        &declared_kinds,
    ));
    diagnostics.extend(admissibility::layout_slot_key_collision_admissibility(
        &declared_kinds,
    ));
    for (row, (custom_kind, uaf)) in custom_rows.iter().zip(&custom_units_and_features) {
        let contract = compose::with_joined_clauses(
            compose::default_contract_from_rows(
                &declarations.clauses,
                &declarations.kinds,
                &row.name,
            )?,
            &joined_clauses,
            &row.name,
        )?;
        let features = &uaf.features;
        let forgiven = uaf.forgiven_ids();
        let moments = load_moments(harness_root, custom_kind, uaf, &selections);
        load_moments_by_kind.insert(row.name.clone(), moments.clone());

        let (contract, dispatch_diags) = two_greens_dispatch(
            &row.name,
            contract,
            compose::inherited_clauses(
                &declarations,
                &joined_clauses,
                &declared_kinds,
                &builtin_defs,
                &row.name,
            )?,
            &engine::Locus::Document,
            Members {
                features,
                field_defaults: &custom_kind.field_defaults,
                load_moments: &moments,
                forgiven: &forgiven,
                channels: Some(&custom_kind.registration),
            },
            Some(&dial),
            &modes,
            &mut dialed,
        );
        diagnostics.extend(dispatch_diags);
        diagnostics.extend(uaf.load_faults.clone());
        member_counts.insert(row.name.clone(), features.len());
        contracts.insert(row.name.clone(), contract);
        custom_kinds.push((custom_kind.clone(), features.clone()));
    }

    // Directive-target classing: an unbacked `@import` is the silent-context-loss failure
    // class made author-time. Its findings are judged under the root `import-backed`
    // clause once the dial has run, below; `directive_arcs` is the other half of the
    // import relation, carried down to `acyclic`.
    let graph::DirectiveClassing {
        edges: directive_arcs,
        findings: unbacked_pointers,
        reached_files: import_reached_files,
    } = graph::classify_directives(
        &compose::directive_members_from_resolved(
            // The declaring-kind flag per member: the traversal's seed set is the kinds
            // that compose the directive primitive, and every other member carries the
            // occurrences an import into it executes.
            &builtin_defs,
            &builtin_units_and_features,
            &custom_units_and_features,
        ),
        // Backing resolved by stat per cited target, over-collected the same way the
        // whole-tree walk was — an extra file can only suppress a finding, never forge
        // one — but costing the imports the corpus authored rather than the consumer's
        // tree.
        &compose::backed_on_disk(harness_root),
    );

    // The harness-contract tier: the set predicates over the parsed roster, each
    // quantified over a requirement's opt-in selection.
    // Runs unconditionally — the lock is the sole source of assembly facts, so an
    // unadopted harness's empty declarations make this tier a no-op rather than a skip.
    let edges = assembly_edges.clone();

    // Cross-family coherence: a `nested_member` row of a kind no host templates is an
    // orphan the by-kind corpus below would unmodel while the host-address read still
    // carries it. Reject it at admissibility, before the corpus is trusted.
    diagnostics.extend(admissibility::nested_member_admissibility(&declarations));

    // The same tier's coincidence judgment: one host declaring the same `(kind, key)`
    // twice spells one address for two members — a malformed lock, refused before any
    // reader has to pick between them. Two *different* hosts sharing a `(kind, key)` are
    // distinct addresses and pass here; a bare reference between them is what refuses, at
    // resolution (`graph`).
    diagnostics.extend(admissibility::nested_member_coincidence(&declarations));

    // And the same tier's grammar judgment: a key that is not one address segment spells
    // an identity a reader cuts at a different grain — a `/` makes the member's own
    // address its sibling's leaf, an empty key names nothing. The triple count above is
    // blind to it (the two triples differ), so it is refused on its own.
    diagnostics.extend(admissibility::nested_member_key_segment(&declarations));

    // And the same tier one grain up: two members of ONE kind composing to one
    // `<kind>:<name>` address. The registration key is no part of the subject — a
    // `hooks.<Event>` collection is many-members-per-key by construction, so
    // three groups keyed `PostToolUse` are three legal members and only an identical
    // (event, matcher) pair coincides. Over the at-locus corpus alone: an
    // embedded member's coincidence is the row-grain judge's above, and reporting it here
    // too would say one fault twice.
    let no_embedded_features = BTreeMap::new();
    let harness = crate::path::normalize_path(harness_root);
    let mut member_sites: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (kind, uaf) in builtin_units_and_features.iter().chain(
        custom_units_and_features
            .iter()
            .map(|(kind, uaf)| (&kind.name, uaf)),
    ) {
        for unit in &uaf.units {
            let path = unit
                .source_path
                .strip_prefix(&harness)
                .unwrap_or(&unit.source_path);
            member_sites
                .entry(member_address::address_of(kind, &unit.id))
                .or_default()
                .insert(crate::path::HarnessRelativePath::from_path(path).to_string());
        }
    }
    diagnostics.extend(admissibility::member_address_coincidence(
        &compose::assemble_by_kind(&builtin_features, &custom_kinds, &no_embedded_features),
        &member_sites,
    ));

    // The by-kind corpus every set-scope and graph predicate ranges over,
    // assembled through the same helper the read arm uses — over both its contributors:
    // the lock's own `nested_member` rows, and the embedded members each host kind's read
    // composed. A hook matcher group's handlers are the second: a registration row drops
    // its `fields` at the lock, so the manifest carrying the group is the only place
    // its handlers' values exist to be read back from.
    let composed_embedded: Vec<compose::ComposedEmbeddedMember> = builtin_units_and_features
        .values()
        .chain(custom_units_and_features.iter().map(|(_, uaf)| uaf))
        .flat_map(|uaf| uaf.composed_embedded.iter().cloned())
        .collect();
    let embedded_features =
        compose::embedded_features_by_kind_with_composed(&declarations, &composed_embedded);

    // The third dispatcher: an embedded kind's members through the identical two greens
    // the two at-locus loops above run, so a clause bound to an embedded kind is judged
    // rather than silently no-opped. Ordered here because the embedded corpus is what a
    // host's `templates` column yields, which is only assembled above. A *custom*
    // embedded kind carries no embedded default — its whole contract is the committed
    // lock's own clause rows naming it. A **built-in** one ships a default like any other
    // built-in (`handler`, the kind `hook` templates), so it takes the identical
    // declared-else-embedded fallback the at-locus built-in loop above takes; the
    // lock-rows-only reader would silently drop the contract such a kind ships with.
    for (kind, features) in &embedded_features {
        let contract = compose::with_joined_clauses(
            compose::kind_contract(&declarations, &builtin_defs, kind)?,
            &joined_clauses,
            kind,
        )?;

        let (contract, dispatch_diags) = two_greens_dispatch(
            kind,
            contract,
            compose::inherited_clauses(
                &declarations,
                &joined_clauses,
                &declared_kinds,
                &builtin_defs,
                kind,
            )?,
            &engine::Locus::Embedded(kind.clone()),
            Members {
                features,
                field_defaults: declared_kinds
                    .get(kind)
                    .map_or(&engine::FieldDefaults::new(), |kind| &kind.field_defaults),
                load_moments: &engine::LoadMoments::new(),
                forgiven: &BTreeSet::new(),
                channels: None,
            },
            Some(&dial),
            &modes,
            &mut dialed,
        );
        diagnostics.extend(dispatch_diags);
        contracts.insert(kind.clone(), contract);
    }

    // Every kind a joined clause names that this corpus declares none of. Nothing here
    // selects such a clause, so it judges nothing — but a layer must fail closed whether
    // or not the host happens to give its clauses something to range over, so the rows
    // still face the admissibility their kind's own dispatcher would have run.
    diagnostics.extend(admissibility::joined_kind_admissibility(
        &joined_clauses,
        &contracts,
    )?);
    // A root-family clause on a kind whose contract its judge never reads judges nothing.
    diagnostics.extend(admissibility::root_predicate_admissibility(&contracts));

    let by_kind = compose::assemble_by_kind(&builtin_features, &custom_kinds, &embedded_features);

    // A bare `satisfies` label an older engine wrote qualifies against this corpus, but a
    // name two kinds share is a malformed lock refused loud rather than cross-attributed.
    diagnostics.extend(admissibility::satisfies_label_admissibility(
        &declarations,
        &by_kind,
    ));
    diagnostics.extend(admissibility::precondition_admissibility(
        &declarations.areas,
        &by_kind,
    ));

    // Every opt-in-capable member's features (every built-in kind *and* each custom
    // kind's members) — the stream coverage ranges over below.
    let all_features: Vec<extract::Features> = builtin_features
        .values()
        .flatten()
        .chain(custom_kinds.iter().flat_map(|(_, features)| features))
        .cloned()
        .collect();

    diagnostics.extend(requirements_in_both_scopes(
        &committed.requirements,
        &joined_requirements,
    ));
    diagnostics.extend(same_name_members_across_scopes(&by_kind, &joined_members));

    // The one requirement namespace: the assembly's declared `[requirement.*]`
    // roster. A custom-kind member has no channel of its own to publish a
    // requirement; the SDK already unions `harness.require` and every member's `requires` into
    // `declarations.requirements` at emit time, rejecting a cross-publisher name
    // collision there.
    let requirements = assembly_requirements.clone();

    // Each requirement's own definition is validated before the roster is
    // trusted to judge the harness.
    diagnostics.extend(roster::admissibility(&requirements, &by_kind, harness_root));

    // The declared selections, whole: every requirement's opt-in selection, every
    // kind's by-kind selection, and the root member's selection over all of them. All
    // are assembled before any is judged
    // because a `membership` clause draws its allowed set from a *second* selection,
    // and the judge resolves that target off this one list — the existential and the
    // universal binding are the same algebra, so neither can be judged in isolation.
    let mut selections = roster::selections(&requirements, &by_kind);
    selections.extend(kind_selections(&contracts, &by_kind, &declared_kinds));
    // The root member's selection ranges over every discovered member of every kind —
    // the whole governed forest. Composed here rather than at its consumer so the dial
    // loop below reaches a root clause by label with no second dial site.
    let root_contract = compose::root_contract(&declarations.clauses, &declarations.assembly)?;
    // The root contract earns trust the way a kind's does, by passing admissibility
    // before it is used to check anything — the `two_greens_dispatch` half a root
    // selection has no kind dispatcher to reach. `Locus::Root` is what it is judged at:
    // the root owns no document and no field schema, so a member-grain clause here
    // reaches no judge and is refused rather than left silently unjudged.
    diagnostics.extend(engine::admissibility(&root_contract, &engine::Locus::Root));
    selections.push(engine::Selection {
        selector: engine::Selector::Root,
        clauses: root_contract.clauses,
        members: by_kind
            .iter()
            .flat_map(|(kind, features)| features.iter().map(move |feature| (*kind, feature)))
            .collect(),
    });
    // The last of the dial's four sites, and the only one over selections rather than
    // contracts. A requirement's own clauses reach a judge only here,
    // as does the each-grain narrowing clause its `kind` facet sources — both are
    // synthesized past the contracts above, so dialing those alone would leave a
    // requirement's findings the one family an author could read an address off and not
    // dial. A kind selection re-dials clauses already dialed above; `apply` is
    // idempotent, and one site over the whole list beats a second rule about which half
    // of it is fresh — the dial's own kind selection excepted, since it carries a copy of
    // the very contract the loop above holds out of reach.
    //
    // A kind selection's clauses read at its kind's mode, as its contract did above;
    // a requirement's and the root's span kinds, so they read at the root's. At the
    // member grain each satisfier is its own member, so one whose own mode falls on the
    // other side of `block` is judged by the clauses dialed at that mode instead.
    let softening_inert = |mode| mode == compose::EnforcementMode::Block;
    let mut diverging = Vec::new();
    let mut root_other_side = Vec::new();
    for selection in &mut selections {
        if selection.selector == engine::Selector::Kind(dial::KIND.to_string()) {
            continue;
        }
        let mode = match &selection.selector {
            engine::Selector::Kind(kind) => modes.for_kind(kind),
            engine::Selector::OptIn(_) | engine::Selector::Root => modes.root(),
        };
        let other_side = |clauses: &[contract::Clause], dialed: &mut BTreeSet<String>| {
            let own_mode = if softening_inert(mode) {
                compose::EnforcementMode::Warn
            } else {
                compose::EnforcementMode::Block
            };
            let mut clauses = clauses.to_vec();
            dialed.extend(dial.apply(own_mode, &mut clauses));
            clauses
        };
        if selection.selector == engine::Selector::Root {
            // A root clause indicting one member — a stale source dependency, a drifted
            // projection — reads at that member's own mode, so the other side's dialing
            // is kept beside the root's.
            root_other_side = other_side(&selection.clauses, &mut dialed);
        } else {
            let members: BTreeSet<String> = selection
                .members
                .iter()
                .map(|(kind, member)| member_address::address_of(kind, &member.id))
                .filter(|address| {
                    softening_inert(modes.for_member(address)) != softening_inert(mode)
                })
                .collect();
            if !members.is_empty() {
                diverging.push(engine::DivergingMembers {
                    selector: selection.selector.clone(),
                    clauses: other_side(&selection.clauses, &mut dialed),
                    members,
                });
            }
        }
        dialed.extend(dial.apply(mode, &mut selection.clauses));
    }
    diagnostics.extend(dial.refusals(&dialed));

    // Every dial site has run, so `dialed` is final and the three thirds are all in hand:
    // what judged this run beyond the committed harness, assembled here rather than
    // re-derived by whichever reporter renders it. The resolved root is left empty — the
    // gate is handed the workspace and the harness root, never the spelling the
    // invocation used, so divergence is the caller's to judge ([`verdict_in`]).
    let announcement = check::Announcement {
        harness_root: None,
        local_members,
        dialed_clauses: dialed.into_iter().collect(),
        left_out_clauses: compose::declared_left_out_clauses(
            &declarations,
            &builtin_defs,
            builtin_defs.keys().map(String::as_str),
        )?,
        joined_locks,
        temper_skill: check::declared_temper_skill(&lock_doc),
    };

    // The selection grain: `count` / `unique` / `membership` whole, `kind` each.
    diagnostics.extend(engine::judge(&selections, &|kind, narrowed| {
        compose::is_kind_or_subkind(&declared_kinds, kind, narrowed)
    }));

    // The member grain of the opt-in selections: a requirement's own `required`/`type`/…
    // clauses bind to its satisfiers, and `validate` above ran over kind contracts
    // alone, so this is the only judge they reach. Scoped to the opt-in half inside
    // `judge_members` — a kind selection carries the same clauses `validate` already
    // read.
    let field_defaults: BTreeMap<String, engine::FieldDefaults> = declared_kinds
        .iter()
        .filter(|(_, kind)| !kind.field_defaults.is_empty())
        .map(|(name, kind)| (name.clone(), kind.field_defaults.clone()))
        .collect();
    diagnostics.extend(engine::judge_members(
        &selections,
        &diverging,
        &field_defaults,
        &load_moments_by_kind,
    ));

    // The edge scope: build the reference graph over the declared edges and check route
    // resolution — a declared reference must resolve to a real artifact of the
    // target kind. Admissibility before conformance:
    // an edge naming no reference field or targeting an unmodeled kind is
    // reported once and skipped by the route check.
    diagnostics.extend(graph::admissibility(&edges, &by_kind));

    // The whole-input edge-resolution walk, computed once here for every consumer below:
    // its dangling half *is* the route verdict, its resolved half the arc set `degree`,
    // reachability and mention-reachability range over, and its containment half the
    // derived family `degree` and `reached-from` count only under a `contains:` filter.
    let resolved_edges_result = graph::resolved_edges(&edges, &by_kind);
    // Route resolution and import backing are clauses on the root member, opt-in through
    // the same door as `fresh`: located past the dial, so a dialed severity is the one a
    // finding carries, and silent where the root contract binds neither.
    let resolves_clause = engine::root_clause(&selections, &contract::Predicate::Resolves);
    if let Some(clause) = resolves_clause {
        diagnostics.extend(
            resolved_edges_result
                .dangling_diagnostics
                .iter()
                .cloned()
                .map(|finding| finding.under_clause(clause)),
        );
    }
    if let Some(clause) = engine::root_clause(&selections, &contract::Predicate::ImportBacked) {
        diagnostics.extend(
            unbacked_pointers
                .into_iter()
                .map(|finding| finding.under_clause(clause)),
        );
    }
    // An import target no kind claims has no kind contract to size it, so the root's
    // each-grain clauses judge it, at the moment its importers load it.
    let moment_of = |node: &graph::Node| {
        load_moments_by_kind
            .get(&node.0)
            .and_then(|moments| moments.get(&node.1))
            .copied()
    };
    let unclaimed_files: Vec<engine::UnclaimedFile> = import_reached_files
        .iter()
        .filter_map(|(path, importers)| {
            let body = discovery.bytes().read_to_string(path).ok()?;
            let relative = crate::path::relative_from_root(harness_root, path)?;
            Some(engine::UnclaimedFile {
                path: crate::path::to_canonical_spelling(&relative),
                body,
                moment: graph::imported_file_moment(importers, &directive_arcs, &moment_of),
            })
        })
        .collect();
    diagnostics.extend(engine::judge_unclaimed_files(&selections, &unclaimed_files));
    diagnostics.extend(coverage_note::off_tree_targets(
        &resolved_edges_result.off_tree,
    ));
    let resolved_edges = &resolved_edges_result.resolved;
    let containment_edges = &resolved_edges_result.containment;
    // A requirement is one node, its root-hosted member's, so a member-grain clause over
    // its kind counts the satisfies, mention and runs arcs at it beside its containment.
    let requirement_kinds = admissibility::requirement_kinds(&declarations.kinds);
    let mention_edges = graph::bind_requirement_nodes(
        mention_edges,
        &by_kind,
        &assembly_requirements,
        &requirement_kinds,
    );

    // Mention route resolution: `emit` defers a mention naming a declared kind with no
    // composed member — its row rides the lock — so `check` owns that verdict here,
    // resolving each mention's target against the discovered corpus (members) and the
    // roster (bare requirement names). A dangler fires under the `resolves` clause exactly as
    // a declared reference does.
    if let Some(clause) = resolves_clause {
        diagnostics.extend(
            graph::route_mentions(&mention_edges, &by_kind, &assembly_requirements)
                .into_iter()
                .map(|finding| finding.under_clause(clause)),
        );
    }

    // `acyclic`: the **import relation** must be well-founded — `contract.md`
    // ("well-formedness") scopes acyclicity there and nowhere else, so the declared-field
    // arcs above are NOT its input: two members whose reference fields point at each
    // other are an ordinary mutual reference. The relation is the member→member
    // `@import` edges the directive classing observed plus the layout-prose imports the
    // lock carries pre-resolved. Always-on over that whole set, like route resolution.
    let mut import_edges = directive_arcs.clone();
    import_edges.extend(layout_import_edges);
    diagnostics.extend(graph::acyclic(&import_edges));

    // `degree`: the one set predicate whose judge needs the graph — a clause bounds
    // every selected member's in/out edge count, so it takes the same selections
    // `engine::judge` reads *and* the edges, reusing the hoisted arc
    // resolution, plus the already-resolved mention edges —
    // obligation-free by default, counted only when a `degree` clause opts in.
    // An unrepresented harness carries no mention rows, so the reference a supporting doc's
    // incoming bound asks for is unfillable there: those findings fold into one coverage
    // line rather than one finding per doc.
    let represented = workspace.join(crate::LOCK_FILENAME).is_file();
    let reach_labels = supporting_doc_reach_labels(&selections);
    let (unreached_docs, degree_findings): (Vec<_>, Vec<_>) = graph::degree(
        &selections,
        resolved_edges,
        &mention_edges,
        containment_edges,
    )
    .into_iter()
    .partition(|finding| !represented && reach_labels.contains(finding.rule.as_str()));
    diagnostics.extend(degree_findings);

    // `reached-from`: `degree`'s global counterpart — a clause demands each selected
    // member lie in the forward closure of an author-named root set over a chosen field
    // set, so the first orphan of a dead chain and every member behind it are equally
    // findings. It reads the same hoisted `resolved_edges` and mention edges the two
    // graph judges around it share, and the roots resolve off the one `selections` list
    // already in hand — the opt-in, by-kind and root bindings — so no second corpus walk
    // enters the gate. Opt-in like `degree`: with no such clause, no closure walks.
    diagnostics.extend(graph::reached_from(
        &selections,
        resolved_edges,
        &mention_edges,
        containment_edges,
    ));

    // The whole-tree walk's one remaining consumer is `reachable`'s `paths-match`
    // channel, so the walk is taken only where that judge has a clause to judge under:
    // the gate decides whether to walk, off the same `selections` list and the same
    // `root_clause` door the judge itself opens, leaving the judge a pure function of
    // what it is handed.
    let registrations = registrations_by_kind(&overlaid_builtin_kinds, &custom_units_and_features);
    let placements = graph::Placements {
        gated: absence_gated(
            harness_root,
            &overlaid_builtin_kinds,
            &builtin_units_and_features,
            &custom_units_and_features,
        ),
        homes: read_beneath_homes(
            harness_root,
            &overlaid_builtin_kinds,
            &builtin_units_and_features,
            &custom_units_and_features,
        ),
    };
    let repo_files = if engine::root_clause(&selections, &contract::Predicate::Reachable).is_some()
    {
        compose::repo_file_set(
            harness_root,
            &graph::registration_globs(&registrations, &by_kind, &placements.homes),
        )
    } else {
        Vec::new()
    };

    // `reachable`: the root member's own graph-scope clause — every governed member's
    // inbound registration edge from the world node must be live, or a reachable member
    // must import it. Opt-in exactly as `degree`/`reached-from`/`mention-reachable` are,
    // and through the same door: the judge takes the one `selections` list already in
    // hand, locates its root clause there, and walks nothing where none binds — so the
    // clause's severity *and* its guidance reach the finding through one channel rather
    // than one being threaded and the other dropped. It reads the same hoisted
    // `resolved_edges` plus the directive edges the classing observed, since liveness
    // propagates along an `@import` the target format executes.
    diagnostics.extend(graph::reachable(
        &selections,
        &registrations,
        &by_kind,
        &repo_files,
        &placements,
        resolved_edges,
        &directive_arcs,
    ));

    // `mention-reachable`: the second selection predicate whose judge needs the graph —
    // each selected member's references must be able to fire where their target can be
    // invoked, which reads the *target* member's gate field. It ranges over the same
    // unified edge set `degree` does — the resolved field edges *and* the mention/import
    // family — so a rendering claim carried on a field edge is judged, never dropped.
    // Opt-in like `degree`: a selection declaring no such clause does no work.
    diagnostics.extend(graph::mention_reachable(
        &selections,
        resolved_edges,
        &mention_edges,
        &by_kind,
        // The citation-scoping index, read off each embedded member's own address — the
        // one grammar reader, which maps a `(kind, key)` two hosts carry to neither.
        &graph::embedded_hosts_by_key(&by_kind),
        &registrations,
        &placements.homes,
    ));

    // The requirement-coverage tier: the fill and dangling checks, judged under the
    // `requirement` kind's dialed contract. Kind-blind: it ranges over every
    // opt-in-capable artifact, built-in and custom alike, and over the unioned
    // requirement namespace.
    let requirement_clauses = contracts
        .get(compose::REQUIREMENT_KIND)
        .map_or(&[][..], |contract| &contract.clauses[..]);
    diagnostics.extend(coverage::check(
        &requirements,
        &all_features,
        requirement_clauses,
    ));

    // The install self-verify: temper checking its
    // *own* gate is wired. Advisory (warn) only — a not-yet-installed gate nudges
    // without failing the run, and the session-start reporter ignores warn
    // severity. It reads the hoisted `lock_doc` like every tier above it: the
    // placements it judges are the rows this workspace's lock declares emit-owned,
    // and `harness_root`'s workspace is the one `lock_doc` came off.
    diagnostics.extend(install::gate_installed(
        discovery.bytes(),
        harness_root,
        &lock_doc,
    ));

    // A `{ package, bin }` tool runs at its lockfile's version: one the lockfile does not
    // record is advisory, and a lockfile temper cannot read refuses the run by name.
    diagnostics.extend(crate::tool::unlocked_findings(
        &committed.nested_members,
        workspace,
        harness_root,
    )?);

    // The one site walk over every discovered kind, feeding both disk-vs-lock facts
    // below and the coverage note's undeclared disclosure above them.
    let sites = committed_member_sites(
        harness_root,
        &overlaid_builtin_kinds,
        &builtin_units_and_features,
        &custom_units_and_features,
    );

    // Both undeclared-member facts are asked only of a *represented* harness:
    // `read_lock_document` cannot tell an absent lock from an empty one, and where there
    // is no lock every discovered member is undeclared — so the question is the lock's
    // presence, not its contents.

    // Both halves are the root member's own `locus-declared` clause, located the way the
    // `fresh` clause below is: on the one `selections` list already in hand, past the
    // dial so a dialed severity is the one a finding carries. Where none binds, neither
    // walk runs.
    let locus_declared_clause =
        engine::root_clause(&selections, &contract::Predicate::LocusDeclared);

    // The file-locus half of the disk-vs-lock fact: a document at a represented kind's
    // governed locus the lock does not own as an emit target. Unlike the guard, a `.`-rooted locus
    // is kept: discovery already prunes by the repo's ignore rules, so the walk judged is
    // the walk made.
    let undeclared_locus = match locus_declared_clause.filter(|_| represented) {
        Some(clause) => drift::undeclared_locus_members(
            &drift::emit_owned_paths_from_doc(&lock_doc),
            &sites.file,
            clause,
        ),
        None => drift::UndeclaredLocusMembers {
            findings: Vec::new(),
            counts: BTreeMap::new(),
        },
    };

    // The wedge's coverage note: `coverage.checked` discloses which kinds checked how
    // many members, so the gate's silence never reads as "checked", and
    // `coverage.unclaimed-entry` advises on a `.claude/` entry no in-scope kind governs.
    // Neither moves the run's exit code or the session-start verdict. Scanned over the
    // run's one effective kind set, so a relocation row's new locus is the one the scan
    // excludes: the raw embedded definitions would read a relocated built-in's
    // pre-relocation locus — an advisory at the abandoned root, and silence over the real
    // stray at the new one. Threads the undeclared counts too, so the one line that says
    // what was checked cannot silently absorb an undeclared member.
    // Counted off BOTH sources a nested member reaches this run through, the two the
    // embedded corpus above is assembled from: the lock's own rows, and the members a host
    // kind's read composed. A manifest-composed handler owns no `nested_member` row, so
    // rows alone would disclose `(0 embedded)` over a harness whose hooks carry handlers —
    // the gate's silence reading as "checked" being exactly what this line exists to
    // prevent. Rows are counted whatever their kind's locus, so a nested-FILE kind's
    // members are still disclosed here as they always were.
    let mut nested_member_counts: BTreeMap<String, usize> = BTreeMap::new();
    for row in &committed.nested_members {
        *nested_member_counts.entry(row.kind.clone()).or_default() += 1;
    }
    for member in &composed_embedded {
        *nested_member_counts.entry(member.kind.clone()).or_default() += 1;
    }
    // A declared requirement is a member of the root-hosted `requirement` kind, and its
    // `nested_member` row (counted above, under its own kind) is how it reaches the lock.
    // A lock an older engine wrote carries the requirement row alone, so each requirement
    // no root-hosted row represents is counted off that row — never disclosing
    // `requirement (0)` over a harness that declares some, nor one requirement twice.
    let requirement_kinds = admissibility::requirement_kinds(&committed.kinds);
    let unrepresented = committed
        .requirements
        .iter()
        .filter(|requirement| {
            !committed.nested_members.iter().any(|row| {
                row.host == member_address::ROOT_HOST
                    && row.key == requirement.name
                    && requirement_kinds.contains(&row.kind)
            })
        })
        .count();
    if unrepresented > 0 {
        *nested_member_counts
            .entry(compose::REQUIREMENT_KIND.to_string())
            .or_default() += unrepresented;
    }
    // A file is claimed by whatever reaches it from the roster: a memory import's target
    // by its importer, a declared input by the member declaring it, and a path claim by
    // its claimant, since that is how a committed file temper does not write joins the
    // roster.
    let mut claimed_files: BTreeSet<std::path::PathBuf> =
        import_reached_files.keys().cloned().collect();
    let claimed_paths = drift::inputs_from_doc(&lock_doc)?
        .into_iter()
        .map(|input| input.source_path)
        .chain(
            drift::path_claims_from_doc(&lock_doc)?
                .into_iter()
                .map(|claim| claim.source_path),
        );
    claimed_files
        .extend(claimed_paths.map(|path| crate::path::normalize_path(&harness_root.join(&*path))));
    let checked = coverage_note::checked_total(&member_counts, &nested_member_counts);
    diagnostics.extend(coverage_note::check(
        discovery,
        &declared_kinds,
        &member_counts,
        &nested_member_counts,
        &undeclared_locus.counts,
        &claimed_files,
        unreached_docs.len(),
    ));
    if !represented {
        diagnostics.extend(coverage_note::script_note(
            discovery.bytes(),
            harness_root,
            &declared_kinds,
        ));
    }

    // The freshness facts — the root member's own `fresh` clause, whose subject is every
    // lock row a member owns: the projection's byte fingerprint here, each fingerprinted
    // source dependency below. Opt-in exactly as `reachable` is, and through the same
    // door: the clause is located on the one `selections` list already in hand — past the
    // dial, so a dialed severity is the one a finding carries — and where none binds no
    // walk runs at all. One clause reaches all three judges because drift is one
    // comparison in one vocabulary (`specs/model/pipeline.md`, "Drift"): severity, label
    // and guidance travel together rather than two channels threaded and the third
    // dropped.
    let fresh_clause = engine::root_clause(&selections, &contract::Predicate::Fresh);

    // A `fresh` finding indicts one member, so it reads the clause as that member's own
    // mode dials it.
    let fresh_findings = |members: Vec<drift::MemberFinding>| -> Vec<check::Diagnostic> {
        let other_side = root_other_side
            .iter()
            .find(|other| other.predicate == contract::Predicate::Fresh);
        members
            .into_iter()
            .map(|member| {
                match other_side.filter(|_| {
                    softening_inert(modes.for_member(&member.member))
                        != softening_inert(modes.root())
                }) {
                    Some(other) => member.finding.under_clause(other),
                    None => member.finding,
                }
            })
            .collect()
    };
    // The projection half, read off the surface `workspace`'s lock (where the members
    // were imported and the fingerprints recorded).
    if let Some(clause) = fresh_clause {
        diagnostics.extend(fresh_findings(drift::config_stale_members_from_doc(
            discovery.bytes(),
            &lock_doc,
            workspace,
            clause,
        )));
    }

    // The second disk-vs-lock fact, over declaration rows rather than fingerprints: a
    // committed layout document discovery found that the lock declares no member for. Its
    // body reaches nothing — no collection member, no captured prose, no leaf address —
    // and every downstream read of it is silently empty, so the cause is named here. Its
    // file-locus counterpart was decided above, where the coverage note reads its counts.
    if let Some(clause) = locus_declared_clause.filter(|_| represented) {
        diagnostics.extend(drift::undeclared_layout_members_from_doc(
            &lock_doc,
            &sites.layout,
            clause,
        ));
    }
    diagnostics.extend(undeclared_locus.findings);

    // The source-dependency half of the same `fresh` clause: a fingerprinted
    // layout-import, composed-prose include, declared-input or program-module target whose
    // bytes no longer match the lock — the target moved and `emit` has not re-run — and a
    // path claim whose file has gone. All read the pre-parsed lock document, so another
    // family costs no read and no parse.
    if let Some(clause) = fresh_clause {
        diagnostics.extend(fresh_findings(
            drift::source_dependency_stale_members_from_doc(
                &lock_doc,
                &drift::harness_root_of(workspace),
                clause,
            )?,
        ));
    }

    // The lock's own engine stamp against the binary reading it — the root member's
    // `engine-matches` clause, located through the same door `fresh` and
    // `locus-declared` above take: the one `selections` list already in hand, past the
    // dial so a dialed severity is the one a finding carries, and where none binds no
    // comparison runs. Offline and lock-only, so it needs neither the site walk nor a
    // second read: `engine_from_doc` lifts the stamp off the already-parsed document.
    //
    // Two absences are *unknown* rather than mismatched, and both stay silent. A lock
    // recording no stamp — one written before the stamp existed, or carrying a
    // malformed one — reads `None`, and reporting there would substantiate a verdict
    // from absent evidence. A harness with no committed lock at all has no stamp to
    // compare either: `read_lock_document` cannot tell an absent lock from an empty one,
    // so the question is the lock's presence, exactly as it is for the undeclared-member
    // facts above.
    if let Some(clause) = engine::root_clause(&selections, &contract::Predicate::EngineMatches)
        .filter(|_| represented)
        && let Some(recorded) = lock_engine.as_deref()
        && !crate::engine_agrees(recorded)
    {
        diagnostics.push(crate::check::Diagnostic::from_clause(
            clause,
            crate::LOCK_FILENAME,
            format!(
                "the committed lock records engine version {recorded}, but this gate is \
                 running engine version {}: the declaration rows being read were compiled \
                 by a compiler this binary is not. Re-run `emit` to rewrite the lock whole \
                 in this engine's canonical form",
                crate::ENGINE_STAMP
            ),
        ));
        // A built-in row the other engine snapshotted was retired at load, so the gate
        // judged the embedded built-in; say which, so the stale lock is not read as
        // having been honored.
        for kind in &stale_builtin_rows {
            diagnostics.push(crate::check::Diagnostic::from_clause(
                clause,
                crate::LOCK_FILENAME,
                format!(
                    "the committed lock, written by engine version {recorded}, snapshots \
                     built-in kind `{kind}` with facts this engine's embedded `{kind}` no \
                     longer carries: the gate read the embedded built-in instead. The lock \
                     wants a re-emit — re-run `emit` to rewrite it in this engine's \
                     canonical form"
                ),
            ));
        }
    }

    Ok((diagnostics, announcement, checked))
}

/// The labels of the `supporting-doc` by-kind selection's incoming-bounded `degree`
/// clauses — the findings an unrepresented harness folds into its coverage line.
fn supporting_doc_reach_labels<'s>(selections: &'s [engine::Selection]) -> BTreeSet<&'s str> {
    selections
        .iter()
        .filter(|selection| {
            selection.selector
                == engine::Selector::Kind(crate::builtin_kind::SUPPORTING_DOC.to_string())
        })
        .flat_map(|selection| &selection.clauses)
        .filter(|clause| {
            matches!(
                clause.predicate,
                contract::Predicate::Degree {
                    incoming: Some(_),
                    ..
                }
            )
        })
        .map(|clause| clause.label.as_str())
        .collect()
}

/// Every kind's **by-kind selection**: its whole member population — the universal
/// binding — bound to its own contract's clauses.
///
/// The clause set is the contract entire, not the set clauses alone: `engine::judge`
/// reads the ones that range over the selection and `engine::validate` has already read
/// the member-grain ones off the identical contract, so the two judges split one
/// declaration rather than two filtered copies of it. That second half is why
/// `engine::judge_members` — the member-grain pass over a selection — reads only a
/// by-kind selection's peer clauses, the ones `engine::validate` was not handed: judging
/// the rest again would double-report every one. A kind in `by_kind` with no contract of its own declares no
/// clause to judge and contributes no selection.
///
/// A base's selection binds its subkinds' members beside its own, each tagged with its
/// own kind; a subkind's selection carries its own clauses alone, so an inherited set
/// clause judges the base's whole population once.
fn kind_selections<'a>(
    contracts: &BTreeMap<String, Contract>,
    by_kind: &BTreeMap<&'a str, &'a [extract::Features]>,
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<engine::Selection<'a>> {
    by_kind
        .keys()
        // The `requirement` kind's clauses bind each requirement's own opt-in selection,
        // never the population of requirements: `coverage::check` judges them there.
        .filter(|kind| **kind != compose::REQUIREMENT_KIND)
        .filter_map(|kind| {
            let contract = contracts.get(*kind)?;
            Some(engine::Selection {
                selector: engine::Selector::Kind((*kind).to_string()),
                clauses: contract.clauses.clone(),
                members: by_kind
                    .iter()
                    .filter(|(member_kind, _)| {
                        compose::is_kind_or_subkind(declared_kinds, member_kind, kind)
                    })
                    .flat_map(|(member_kind, features)| {
                        features.iter().map(move |feature| (*member_kind, feature))
                    })
                    .collect(),
            })
        })
        .collect()
}

/// Each kind's declared [`kind::Registration`] set, keyed by its bare row label — the
/// channel map [`graph::reachable`] asks whether a member's own inbound world edge can
/// be live. The overlaid built-ins chained with every custom kind: `explain`'s impact
/// strand reads this same derivation, so its blast radius cannot disagree with the
/// gate about which kinds carry a dead-able channel.
///
/// A kind declaring no registration contributes no entry: its members load
/// unconditionally, and the judge reads that absence as unconditional liveness rather
/// than as an empty dead set.
pub(crate) fn registrations_by_kind<'a>(
    builtin: &'a BTreeMap<String, CustomKind>,
    custom: &'a [(CustomKind, compose::KindUnitsAndFeatures)],
) -> BTreeMap<&'a str, Vec<kind::Registration>> {
    builtin
        .values()
        .chain(custom.iter().map(|(kind, _)| kind))
        .filter(|kind| !kind.registration.is_empty())
        .map(|kind| (kind.name.as_str(), kind.registration.clone()))
        .collect()
}

/// The finding label for a requirement the host and a joined layer both declare.
const REQUIREMENT_IN_BOTH_SCOPES_RULE: &str = "layer.requirement-in-both-scopes";

/// One advisory finding per requirement name this corpus declares that a joined layer
/// declares too, naming every layer that does.
///
/// The two scopes co-reside in one session, so both demands bind and nothing reconciles
/// them: whether they agree is review, and the finding is what puts the pair in front of
/// it. Advisory because a joined layer only adds findings and never decides a verdict
/// the committed harness did not.
fn requirements_in_both_scopes(
    host: &[drift::RequirementRow],
    joined: &[compose::JoinedRequirement],
) -> Vec<check::Diagnostic> {
    let host: BTreeSet<&str> = host.iter().map(|row| row.name.as_str()).collect();
    let mut shared: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for requirement in joined {
        let name = requirement.row.name.as_str();
        if host.contains(name) {
            shared
                .entry(name)
                .or_default()
                .insert(requirement.layer.as_str());
        }
    }
    shared
        .into_iter()
        .map(|(name, layers)| {
            let layers: Vec<String> = layers.iter().map(|layer| format!("`{layer}`")).collect();
            check::Diagnostic::warn(
                REQUIREMENT_IN_BOTH_SCOPES_RULE,
                name,
                format!(
                    "requirement `{name}` is declared by this harness and by the joined layer \
                     {}: both scopes load in one session and both demands bind, so read the \
                     two declarations side by side and keep one home for the demand",
                    layers.join(", ")
                ),
            )
        })
        .collect()
}

/// The finding label for a skill or subagent name the host and a joined layer both carry.
const SAME_NAME_ACROSS_SCOPES_RULE: &str = "layer.same-name-across-scopes";

/// One advisory finding per member of a precedence-resolved kind
/// ([`builtin_kind::SAME_NAME_PRECEDENCE`]) whose name this corpus and a joined layer both
/// carry, naming the side the runtime loads.
///
/// The joined layer stands as the personal scope and this corpus as the project. A kind
/// whose same-name members both load is never reported: nothing is shadowed.
fn same_name_members_across_scopes(
    by_kind: &BTreeMap<&str, &[extract::Features]>,
    joined: &[compose::JoinedMember],
) -> Vec<check::Diagnostic> {
    let mut shared: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
    for member in joined {
        let kind = member.row.kind.as_str();
        let name = member.row.name.as_str();
        let host_carries = by_kind
            .get(kind)
            .is_some_and(|features| features.iter().any(|f| f.id == name));
        if host_carries {
            shared
                .entry((kind, name))
                .or_default()
                .insert(member.layer.as_str());
        }
    }
    shared
        .into_iter()
        .filter_map(|((kind, name), layers)| {
            let winner = builtin_kind::SAME_NAME_PRECEDENCE
                .iter()
                .find(|(k, _)| *k == kind)
                .map(|(_, winner)| *winner)?;
            let layers: Vec<String> = layers.iter().map(|layer| format!("`{layer}`")).collect();
            let layers = layers.join(", ");
            let outcome = match winner {
                builtin_kind::SameNameWinner::Personal => format!(
                    "same-name {kind} members resolve personal over project, so the joined \
                     layer's {kind} wins and this harness's is shadowed"
                ),
                builtin_kind::SameNameWinner::Project => format!(
                    "same-name {kind} members resolve project over personal, so this \
                     harness's {kind} wins and the joined layer's is shadowed"
                ),
            };
            Some(check::Diagnostic::warn(
                SAME_NAME_ACROSS_SCOPES_RULE,
                member_address::address_of(kind, name),
                format!(
                    "{kind} `{name}` is defined by this harness and by the joined layer \
                     {layers}: {outcome}; rename one or keep a single home for it"
                ),
            ))
        })
        .collect()
}
