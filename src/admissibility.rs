//! Admissibility judges for declared-program well-formedness.
//!
//! The judges here cluster by one job: validating declared kinds, clauses, members,
//! and collisions before the corpus is trusted to model the harness. Each judge
//! answers one narrow question about the lock's coherence, running in the assembly
//! tier before any member is read.

use std::collections::{BTreeMap, BTreeSet};

use crate::builtin_kind;
use crate::builtin_kind::SKILL_TOOL;
use crate::check;
use crate::compose;
use crate::contract::Contract;
use crate::drift;
use crate::engine;
use crate::extract;
use crate::import;
use crate::kind::CustomKind;
use crate::member_address;

/// The **embedded** child kinds `row` admits, in declaration order and deduplicated: a
/// path-less `templates` entry and a layout member collection region's `member_kind`.
///
/// A template carrying a `path` templates a *file* child — the child owns a unit at that
/// pattern rather than a fence in the host's body — so its child kind is no part of the
/// embedded set.
///
/// The per-host half of [`declared_embedded_kinds`], which folds it over every row into
/// the set every `nested_member` row is gated against — so what `explain` tells an author
/// a kind admits ([`crate::read`]) is what the lock's own rows are judged against.
pub fn admitted_embedded_kinds(row: &drift::KindFactRow) -> Vec<&str> {
    let mut kinds: Vec<&str> = Vec::new();
    for template in &row.templates {
        if template.path.is_none() && !kinds.contains(&template.kind.as_str()) {
            kinds.push(&template.kind);
        }
    }
    if let Some(content) = &row.content {
        for member_kind in content
            .regions
            .iter()
            .filter_map(|region| region.member_kind.as_deref())
        {
            if !kinds.contains(&member_kind) {
                kinds.push(member_kind);
            }
        }
    }
    kinds
}

/// The embedded kinds the root member templates, whatever the lock declares: a roster
/// member of one — or of a subkind of one ([`root_hosted_kinds`]) — is a `nested_member`
/// row hosted at the root.
pub const ROOT_HOSTED_KINDS: &[&str] = &["tool", compose::REQUIREMENT_KIND];

/// The kinds whose members the root hosts: each of [`ROOT_HOSTED_KINDS`], and each kind
/// row whose `base` chain reaches one — a requirement subkind's members are the root's
/// nested members exactly as a `requirement(…)` member is.
pub fn root_hosted_kinds(kinds: &[drift::KindFactRow]) -> BTreeSet<String> {
    kinds_extending(kinds, ROOT_HOSTED_KINDS)
}

/// The kinds a declared requirement is a member of: [`compose::REQUIREMENT_KIND`] and
/// every kind row whose `base` chain reaches it.
pub fn requirement_kinds(kinds: &[drift::KindFactRow]) -> BTreeSet<String> {
    kinds_extending(kinds, &[compose::REQUIREMENT_KIND])
}

/// Each of `roots`, and each kind row whose `base` chain reaches one of them.
fn kinds_extending(kinds: &[drift::KindFactRow], roots: &[&str]) -> BTreeSet<String> {
    let bases: BTreeMap<&str, &str> = kinds
        .iter()
        .filter_map(|row| Some((row.name.as_str(), row.base.as_deref()?)))
        .collect();
    let mut reached: BTreeSet<String> = roots.iter().map(|kind| (*kind).to_string()).collect();
    for name in bases.keys() {
        // A chain is at most as long as the rows that spell it, so a cyclic `base` ends.
        let mut at = Some(*name);
        for _ in 0..=bases.len() {
            match at {
                Some(kind) if roots.contains(&kind) => {
                    reached.insert((*name).to_string());
                    break;
                }
                Some(kind) => at = bases.get(kind).copied(),
                None => break,
            }
        }
    }
    reached
}

/// The embedded kinds the lock declares, the root's included: every child kind a host names, whether through
/// its `templates` column — a *path-less* entry, the embedded layer; a `path` templates a
/// file child, which owns its own unit — or a layout member collection's `member_kind`. The set a
/// `nested_member` row's kind must belong to — a row of any other kind is an orphan no
/// host templates ([`nested_member_admissibility`]) — and the keys
/// [`embedded_features_by_kind`](crate::compose::embedded_features_by_kind) seeds its corpus with.
pub fn declared_embedded_kinds(declarations: &drift::Declarations) -> BTreeSet<String> {
    declarations
        .kinds
        .iter()
        .flat_map(|row| admitted_embedded_kinds(row).into_iter().map(String::from))
        .chain(root_hosted_kinds(&declarations.kinds))
        .collect()
}

/// The diagnostic `rule` id an orphaned `nested_member` row reports under — a committed
/// lock's cross-family incoherence, decided before the by-kind corpus is trusted to model
/// the harness.
const NESTED_MEMBER_ADMISSIBILITY_RULE: &str = "nested-member.admissibility";

/// The diagnostic `rule` id a bare `satisfies` label two kinds both claim reports under.
const SATISFIES_LABEL_ADMISSIBILITY_RULE: &str = "satisfies.admissibility";

/// Validate the lock's `nested_member` rows against the declared nesting: every row's kind
/// must be an embedded kind some host declares — a `templates` column entry or a layout
/// member collection's `member_kind`. A row of a kind no host templates is an orphan the
/// by-kind corpus would unmodel while the host-address read still carries it — the two
/// disagreeing over one committed lock. Reject it here, naming the kind and its host, the
/// same malformed-lock class as two rows wearing one label.
pub fn nested_member_admissibility(declarations: &drift::Declarations) -> Vec<check::Diagnostic> {
    let declared = declared_embedded_kinds(declarations);
    declarations
        .nested_members
        .iter()
        .filter(|row| !declared.contains(&row.kind))
        .map(|row| {
            check::Diagnostic::error(
                NESTED_MEMBER_ADMISSIBILITY_RULE,
                &row.host,
                format!(
                    "nested member `{}` under `{}` is of kind `{}`, which no host declares as a \
                     nested template — an orphaned lock row no kind's `templates` or member \
                     collection admits; declare `{}` in the `templates` of the kind that governs \
                     `{}` (or as a member collection's `member_kind`), or drop the member",
                    row.key, row.host, row.kind, row.kind, row.host
                ),
            )
        })
        .collect()
}

/// Reject a `nested_member` row whose **key is not one address segment** — empty, or
/// carrying the `/` the grammar cuts an address at
/// ([`member_address::is_one_segment`]). A member's identity *is* its
/// `<host-address>/<kind>/<key>` address, so a key carrying a separator spells an address
/// one segment longer than the member it was written for: `authority/rejected` under
/// `spec:alpha` spells `spec:alpha/decision/authority/rejected`, which is also the
/// `rejected` leaf of the sibling keyed `authority` — and the segment **count** decides
/// the grain, so that address is even and reads as a leaf by construction, no member
/// address at all. The member's own identity silently answers the sibling's leaf, and
/// nothing answers the member. An empty key spells an address that names nothing at any
/// grain.
///
/// [`nested_member_coincidence`] cannot see this: it counts `(host, kind, key)` triples,
/// and `authority` beside `authority/rejected` are two *distinct* triples whose spelled
/// addresses coincide across grains. `representation.md` ("member") makes that a refusal
/// and not a precedence rule — resolution is total, and coincident addresses are a
/// malformed lock — so the same malformed-lock class reports here, under the same rule id.
pub fn nested_member_key_segment(declarations: &drift::Declarations) -> Vec<check::Diagnostic> {
    declarations
        .nested_members
        .iter()
        .filter(|row| !member_address::is_one_segment(&row.key))
        .map(|row| {
            check::Diagnostic::error(
                NESTED_MEMBER_ADMISSIBILITY_RULE,
                &row.host,
                format!(
                    "`{}` declares a nested member keyed `{}`, which is not one address \
                     segment — the identity it spells, `{}`, is not an address a reader \
                     cuts back to this member: a `/` in the key shifts every segment \
                     beneath it by one and reads as a sibling's leaf, and an empty key \
                     names nothing. Key the member with one non-empty segment carrying \
                     no `/`",
                    row.host,
                    row.key,
                    member_address::nested_address(&row.host, &row.kind, &row.key),
                ),
            )
        })
        .collect()
}

/// Reject a host declaring the **same `(kind, key)` nested member twice** — two rows
/// spelling one address. `representation.md` ("member") makes resolution total and
/// coincident addresses a malformed lock: within one host a nested member's address *is*
/// its `(kind, key)`, so the repeat names two members with one name and nothing
/// downstream — the by-kind corpus, the host-address read, an edge target — can tell them
/// apart. Refused here, the same malformed-lock class as an orphaned row
/// ([`nested_member_admissibility`]), under the same rule id.
///
/// Two **different** hosts sharing a `(kind, key)` are not coincident — their addresses
/// differ in the host segment (`spec:alpha/invariant/x` and `spec:beta/invariant/x` are
/// distinct) — and are admissible. What is ambiguous there is a *bare* reference to the
/// key, refused at resolution naming every carrier host (`crate::graph`), never at
/// declaration.
pub fn nested_member_coincidence(declarations: &drift::Declarations) -> Vec<check::Diagnostic> {
    let mut counts: BTreeMap<(&str, &str, &str), usize> = BTreeMap::new();
    for row in &declarations.nested_members {
        *counts
            .entry((row.host.as_str(), row.kind.as_str(), row.key.as_str()))
            .or_default() += 1;
    }
    counts
        .into_iter()
        .filter(|(_, count)| *count > 1)
        .map(|((host, kind, key), count)| {
            check::Diagnostic::error(
                NESTED_MEMBER_ADMISSIBILITY_RULE,
                host,
                format!(
                    "`{host}` declares the nested member `{}` {count} times — one address \
                     naming {count} members, a coincidence no reader can resolve; a host's \
                     `(kind, key)` names exactly one of its nested members",
                    member_address::nested_address(host, kind, key),
                ),
            )
        })
        .collect()
}

/// The diagnostic `rule` id a kind whose own members coincide on one address reports
/// under — the top-member grain's counterpart to
/// [`NESTED_MEMBER_ADMISSIBILITY_RULE`], decided at the same tier and for the same
/// reason.
const MEMBER_ADMISSIBILITY_RULE: &str = "member.admissibility";

/// Reject a kind **two of whose own members compose to one member address**. The subject
/// is member identity — `<kind>:<name>` ([`member_address::host_address`]) — and not the
/// key a member happens to register at: `representation.md` ("member") makes resolution
/// total and coincident addresses a malformed lock, so a name two members of one kind
/// both wear leaves a clause finding, an edge target and the lock's own row each answering
/// with whichever was read last. Refused here naming the address and every member that
/// spells it, the same malformed-lock class as [`nested_member_coincidence`] one grain
/// down.
///
/// What can coincide follows the kind's shape, and the distinction is the whole reason
/// this judges names rather than keys. A `GroupArray` collection is
/// many-members-per-key by construction: a hook member is one matcher group,
/// its name is its event joined to its matcher, and three groups keyed `PostToolUse` are
/// three legal members — only an identical (event, matcher) pair coincides, and that pair
/// *is* one Claude Code group. The 09-03 refusal that keyed on the event alone failed this
/// repo's own self-host gate for exactly that reason. For an `Object` or `Scalar` entry
/// shape, and for a file locus, one key is one member, so a repeated key is a repeated
/// identity and refuses here directly.
///
/// Counts [`extract::Features::id`] — the member's own identity — per kind, so the subject
/// is addresses rather than names: two hosts each carrying a same-named nested **file**
/// child are two members at two `<host-address>/<kind>/<key>` addresses, and no coincidence
/// at all. An embedded kind's members are addressed the same way, and their coincidence is
/// [`nested_member_coincidence`]'s to refuse, over the rows themselves.
///
/// `sites` maps a member address to the paths its members were read from, so a
/// coincidence among documents names each of them; an address it carries no path for is
/// refused all the same.
pub fn member_address_coincidence(
    by_kind: &BTreeMap<&str, &[extract::Features]>,
    sites: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<check::Diagnostic> {
    let mut diagnostics = Vec::new();
    for (kind, members) in by_kind {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for features in *members {
            *counts.entry(features.id.as_str()).or_default() += 1;
        }
        diagnostics.extend(counts.into_iter().filter(|(_, count)| *count > 1).map(
            |(id, count)| {
                let address = member_address::address_of(kind, id);
                let read_at = sites
                    .get(&address)
                    .filter(|paths| paths.len() > 1)
                    .map(|paths| {
                        let paths: Vec<String> =
                            paths.iter().map(|path| format!("`{path}`")).collect();
                        format!(", read from {}", paths.join(" and "))
                    })
                    .unwrap_or_default();
                check::Diagnostic::error(
                    MEMBER_ADMISSIBILITY_RULE,
                    &address,
                    format!(
                        "kind `{kind}` declares {count} members that compose to the one address \
                         `{address}`{read_at} — a coincidence no reader can resolve, so every \
                         clause finding, every edge target and the lock's own row would answer \
                         with whichever was read last; give each of them a name of its own, or \
                         author the one member they already spell",
                    ),
                )
            },
        ));
    }
    diagnostics
}

/// Reject a bare `satisfies` label a same-named member of two kinds both carry. A
/// canonical row addresses its filler by `kind:name`, so a bare label is one an older
/// engine wrote; it qualifies against the live corpus where exactly one kind bears the
/// name, but a name two kinds share is the ambiguous lock the closed identity forbids —
/// refused loud here rather than cross-attributed to both members' fill sets. A
/// qualified label already names its kind and can never be ambiguous.
pub fn satisfies_label_admissibility(
    declarations: &drift::Declarations,
    by_kind: &BTreeMap<&str, &[extract::Features]>,
) -> Vec<check::Diagnostic> {
    let bare: BTreeSet<&str> = declarations
        .satisfies
        .iter()
        .map(|row| row.member.as_str())
        .filter(|member| !member.contains(':'))
        .collect();
    bare.into_iter()
        .filter_map(|member| {
            let kinds: Vec<&str> = by_kind
                .iter()
                .filter(|(_, members)| members.iter().any(|features| features.id == member))
                .map(|(kind, _)| *kind)
                .collect();
            (kinds.len() > 1).then(|| {
                let qualified = kinds
                    .iter()
                    .map(|kind| format!("`{}`", member_address::host_address(kind, member)))
                    .collect::<Vec<_>>()
                    .join(" or ");
                check::Diagnostic::error(
                    SATISFIES_LABEL_ADMISSIBILITY_RULE,
                    member,
                    format!(
                        "satisfies row `{}` is a bare member label the `{}` kinds each carry — an \
                         ambiguous lock row no single member can own; qualify it as the member it \
                         means — {qualified}",
                        member,
                        kinds.join("`, `"),
                    ),
                )
            })
        })
        .collect()
}

/// The diagnostic `rule` id a lock-declared kind row reports under when its bare name
/// matches an embedded built-in's but its declared shape does not: it can be admitted
/// neither as that built-in's relocated `governs` (the one legitimate reason a row
/// reuses a built-in's name — `row_relocates_builtin`) nor as a distinct custom kind
/// (the name is already claimed). Shares the roster's admissibility tag — a colliding
/// bare name is inadmissible, decided before anything judges the kind.
const KIND_COLLISION_RULE: &str = "kind.admissibility";

/// A [`KIND_COLLISION_RULE`] finding per colliding row from [`compose::partition_kind_rows`] —
/// refusing rather than the silent skip that dropped the row's members from every
/// corpus with no diagnostic.
///
/// # Errors
///
/// Returns a [`drift::LockRowError`] when a colliding row's own labels fall outside their
/// closed vocabulary.
pub fn kind_collision_diagnostics(
    collisions: &[&drift::KindFactRow],
    builtin_defs: &BTreeMap<String, CustomKind>,
) -> Result<Vec<check::Diagnostic>, drift::LockRowError> {
    collisions
        .iter()
        .map(|row| kind_collision_diagnostic(row, builtin_defs.get(&row.name)))
        .collect()
}

/// The finding itself, naming the shape facts that diverge from the built-in the row's
/// name claims — the row's two exits are to drop exactly those (and relocate the built-in)
/// or to change the name, and neither is choosable from the bare fact of a collision.
fn kind_collision_diagnostic(
    row: &drift::KindFactRow,
    builtin: Option<&CustomKind>,
) -> Result<check::Diagnostic, drift::LockRowError> {
    let declared = CustomKind::from_kind_fact_row(row)?;
    let mut diverging: Vec<String> = Vec::new();
    if let Some(builtin) = builtin {
        if let Some(label) = &row.format
            && declared.format != builtin.format
        {
            diverging.push(format!("`format` (`{label}`)"));
        }
        if let Some(label) = &row.unit_shape
            && declared.unit_shape != builtin.unit_shape
        {
            diverging.push(format!("`unit_shape` (`{label}`)"));
        }
        if !row.registration.is_empty() && declared.registration != builtin.registration {
            diverging.push(format!(
                "`registration` (`{}`)",
                row.registration.join("`, `")
            ));
        }
    }
    // A collision row names a built-in and diverges from it in at least one of the three
    // facts (`compose::partition_kind_rows`), so the fallback backstops an unreachable
    // empty list rather than printing a sentence with a hole in it.
    if diverging.is_empty() {
        diverging.push("`format`/`unit_shape`/`registration` shape".to_string());
    }
    Ok(check::Diagnostic::error(
        KIND_COLLISION_RULE,
        &row.name,
        format!(
            "kind `{}` collides with an embedded built-in of the same name: its declared {} \
             diverges from the built-in's, so the row is neither an admissible relocation of \
             the built-in's locus nor a distinct custom kind of its own — drop the \
             diverging facts to relocate the built-in, or rename `{}` to a name no built-in \
             claims",
            row.name,
            diverging.join(" and "),
            row.name
        ),
    ))
}

/// The diagnostic `rule` id two clause rows sharing one address report under. Sibling of
/// [`KIND_COLLISION_RULE`] and [`LOCUS_COLLISION_RULE`], one namespace down: those guard
/// the kind's bare name and its locus, this one guards the clause's own address.
const CLAUSE_COLLISION_RULE: &str = "clause.label-collision";

/// A [`CLAUSE_COLLISION_RULE`] finding per address worn by more than one clause row —
/// the whole declaration set at once, kinds' own clauses and requirements' nested ones
/// alike, since a requirement's address shares the namespace.
///
/// A clause's label is its identity: the name every one of its findings prints and the
/// only name a dial can reach it by. Two rows under one label leave both unaddressable —
/// a dial entry would silently hit whichever the reader resolved first, and a finding
/// would name a clause the author cannot tell apart from its twin. That is a malformed
/// lock, refused before it judges anything, never a collision resolved with a counter
/// that would renumber a clause's siblings every time one is inserted above it.
///
/// `joined` faces the same rule at the same depth: a layer's rows share the address space
/// they are judged in, so two of them under one label leave both unaddressable exactly as
/// the host's own twins would. A joined row can never collide with a *host* row — every
/// address a join carries, head and guarded body alike, is stamped with the layer that
/// produced it (`LAYER_QUALIFIER`) — so what fires here is a malformed layer or a
/// malformed corpus, never the join itself.
pub fn clause_collision_diagnostics(
    declarations: &drift::Declarations,
    joined: &[drift::ClauseRow],
) -> Vec<check::Diagnostic> {
    // The authoring site is the one fact a shared address cannot carry: the label already
    // exhausts owner, predicate, and field, so which declaration to edit is exactly what
    // the colliding rows differ in.
    let own = declarations.clauses.iter().map(|row| {
        let site = match row.kind.as_deref() {
            Some(kind) => format!("the `{kind}` kind's own clauses"),
            None => "a clause row naming no kind".to_string(),
        };
        (site, row)
    });
    let nested = declarations.requirements.iter().flat_map(|requirement| {
        requirement.clauses.iter().map(move |row| {
            (
                format!("requirement `{}`'s own clauses", requirement.name),
                row,
            )
        })
    });
    let layered = joined
        .iter()
        .map(|row| ("a joined layer's clauses".to_string(), row));
    let mut sites: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (site, row) in own.chain(nested).chain(layered) {
        record_site(&mut sites, row, &site);
        // A guard's body rows are ordinary clauses with addresses of their own,
        // so two of them under one label are the same unaddressable pair a kind's
        // own twins are. Guards do not nest, so one descent reaches every body row.
        for body_row in row.body.iter().flatten() {
            record_site(&mut sites, body_row, &guard_body_site(row));
        }
    }
    sites
        .into_iter()
        .filter(|(_, sites)| sites.len() > 1)
        .map(|(label, sites)| {
            check::Diagnostic::error(
                CLAUSE_COLLISION_RULE,
                label,
                format!(
                    "{} clause rows share the address `{label}` — {} — so none of them can be \
                     named: a clause's label is its identity, the id its findings print and \
                     the only name a dial reaches it by, and one address can address one \
                     clause. Keep the row you mean and drop the rest, or move one onto a \
                     field of its own",
                    sites.len(),
                    sites.join("; "),
                ),
            )
        })
        .collect()
}

/// Record one clause row's authoring site under its address, for the collision scan above.
/// A row carrying no label contributes nothing: every emitted row is stamped with one, so
/// an unlabelled row is a lock emit did not write, and the contract lift is what refuses
/// it — re-deciding that here would be a second verdict on the same fact.
fn record_site<'a>(
    sites: &mut BTreeMap<&'a str, Vec<String>>,
    row: &'a drift::ClauseRow,
    site: &str,
) {
    if let Some(label) = &row.id {
        sites
            .entry(label.as_str())
            .or_default()
            .push(format!("{site} at severity `{}`", row.severity));
    }
}

/// The authoring site of a clause in `host`'s guarded body — the host's own address, the
/// way the arms above name the kind or the requirement a colliding row hangs off. It is
/// also the owner segment every one of those body labels already carries
/// (`drift::stamp_clause_label`), so the sentence names the very prefix the reader is
/// staring at in the shared address.
fn guard_body_site(host: &drift::ClauseRow) -> String {
    match host.id.as_deref() {
        Some(label) => format!("guard `{label}`'s body clauses"),
        None => format!("an unlabelled `{}` guard's body clauses", host.predicate),
    }
}

/// The diagnostic `rule` id a kind declaring an inadmissible commitment class reports
/// under. Sibling of [`LOCUS_COLLISION_RULE`]: both guard the locus's own coherence
/// before the corpus is trusted to model the harness — that one across kinds, this one
/// within a kind.
const LOCAL_LOCUS_RULE: &str = "kind.local-locus";

/// A [`LOCAL_LOCUS_RULE`] finding per kind whose declared `local` commitment class is
/// inadmissible — the locus fence ([`CustomKind::local_locus_fault`]), raised over every
/// kind in play before their members are read.
///
/// `declared_kinds` is the run's [**effective kind
/// set**](crate::compose::LockFamily::declared_kinds), the one every judge here ranges
/// over.
pub fn local_locus_admissibility(
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<check::Diagnostic> {
    declared_kinds
        .values()
        .filter_map(|kind| {
            let fault = kind.local_locus_fault()?;
            Some(check::Diagnostic::error(
                LOCAL_LOCUS_RULE,
                &kind.name,
                format!(
                    "kind `{}` declares the `local` commitment class, but {fault} — declare a \
                     `locus` for `{}`, or drop its `local` commitment",
                    kind.name, kind.name
                ),
            ))
        })
        .collect()
}

/// The diagnostic `rule` id a kind declaring a non-empty `registration` with no file locus
/// reports under. Sibling of [`LOCAL_LOCUS_RULE`]: both guard the locus's own coherence
/// before the corpus is trusted to model the harness — that one within a kind's file
/// declaration, this one within a kind's locus declaration.
const REGISTRATION_LOCUS_RULE: &str = "kind.registration-locus";

/// A [`REGISTRATION_LOCUS_RULE`] finding per kind whose declared `registration` is
/// inadmissible under its locus — the registration fence ([`CustomKind::registration_locus_fault`]),
/// raised over the run's effective kind set before their members are read.
pub fn registration_locus_admissibility(
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<check::Diagnostic> {
    declared_kinds
        .values()
        .filter_map(|kind| {
            let fault = kind.registration_locus_fault()?;
            Some(check::Diagnostic::error(
                REGISTRATION_LOCUS_RULE,
                &kind.name,
                format!(
                    "kind `{}` declares a non-empty `registration`, but {fault} — drop the \
                     `registration` from `{}`, or give the kind a `locus` of its own",
                    kind.name, kind.name
                ),
            ))
        })
        .collect()
}

/// The diagnostic `rule` id an `at`-locus member rooted under the workspace directory reports
/// under. Sibling of [`LOCAL_LOCUS_RULE`] and [`REGISTRATION_LOCUS_RULE`]: all guard the
/// locus's own coherence before the corpus is trusted to model the harness.
const AT_LOCUS_UNDER_WORKSPACE_RULE: &str = "at-locus.under-workspace";

/// An [`AT_LOCUS_UNDER_WORKSPACE_RULE`] finding per `at`-locus member whose committed
/// `source_path` falls under `.temper/` — the same invariant emit refuses at projection
/// time, surfaced at check time over an already-committed lock.
///
/// Ranges over the whole effective kind set, a built-in's relocated locus included: the
/// invariant is the *locus*'s, not the row's, so a relocation row that re-roots a
/// built-in's `governs` under `.temper/` buries that built-in's members exactly as a
/// custom kind's own declaration would. Which locus is buried — and that a
/// [`Commitment::Local`](crate::kind::Commitment::Local) one never is — is
/// `kind::at_locus_is_under_workspace`'s call, shared with emit.
pub fn at_locus_under_workspace_admissibility(
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<check::Diagnostic> {
    let mut diagnostics = Vec::new();
    for kind in declared_kinds.values() {
        // Only an `at` locus can be under the workspace — a nested-file kind governs no
        // root at all, and the lift is what pairs the row's two locus columns into one.
        let Some(governs) = &kind.governs else {
            continue;
        };
        // The `.temper/` test and the `local`-class exemption are decided in one home,
        // the same one emit's projection pass reads, so the two faces cannot disagree
        // over which locus is buried.
        if crate::kind::at_locus_is_under_workspace(&governs.root, kind.commitment) {
            diagnostics.push(check::Diagnostic::error(
                AT_LOCUS_UNDER_WORKSPACE_RULE,
                &kind.name,
                format!(
                    "kind `{}` declares an `at` locus rooted at `{}`, which falls under the \
                     workspace directory `.temper/` — a member rooted there would emit and lock \
                     but never be discoverable by design; re-root `{}`'s `locus` outside \
                     `.temper/`",
                    kind.name, governs.root, kind.name
                ),
            ));
        }
    }
    diagnostics
}

/// The diagnostic `rule` id a kind declaring more than one verbatim prose region reports
/// under. Sibling of other layout-coherence checks: the region is a declared template,
/// and a second verbatim prose region is a permanent no-op (Layout::read lands the preamble
/// in the first one only), so declaring it is a malformed definition.
const LAYOUT_DUPLICATE_PROSE_REGION_RULE: &str = "layout.duplicate-prose-region";

/// A [`LAYOUT_DUPLICATE_PROSE_REGION_RULE`] finding per kind declaring more than one
/// verbatim (non-import) prose region in its layout — the second and every subsequent
/// prose region without an import can never carry a byte, so declaring it is a permanent
/// no-op the admissible set excludes.
pub fn layout_duplicate_prose_region_admissibility(
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<check::Diagnostic> {
    declared_kinds
        .values()
        .filter_map(duplicate_prose_region_diagnostic)
        .collect()
}

/// The [`LAYOUT_DUPLICATE_PROSE_REGION_RULE`] finding for one kind, naming the regions
/// that can never carry a byte — every verbatim prose region past the first, which is the
/// exact set an author gives an `import` or removes.
fn duplicate_prose_region_diagnostic(kind: &CustomKind) -> Option<check::Diagnostic> {
    let crate::kind::Content::Layout(layout) = &kind.content else {
        return None;
    };
    let verbatim: Vec<usize> = layout
        .regions
        .iter()
        .enumerate()
        .filter_map(|(index, region)| {
            matches!(region, crate::layout::LayoutRegion::Prose { import: None }).then_some(index)
        })
        .collect();
    let (first, dead) = verbatim.split_first()?;
    if dead.is_empty() {
        return None;
    }
    let named = dead
        .iter()
        .map(|index| format!("region {index}"))
        .collect::<Vec<_>>()
        .join(", ");
    Some(check::Diagnostic::error(
        LAYOUT_DUPLICATE_PROSE_REGION_RULE,
        &kind.name,
        format!(
            "kind `{}` declares {} verbatim prose regions, but only region {first} can carry \
             text — `Layout::read` lands the preamble there — so every later one ({named}) is a \
             permanent no-op; give each of those an `import`, or remove them from the layout",
            kind.name,
            verbatim.len(),
        ),
    ))
}

/// The diagnostic `rule` id a layout reports under when two of its field slots reduce to
/// one [`crate::layout::slot_key`]: a field binds the heading naming its slot, and no
/// heading can name just one of the two.
const LAYOUT_SLOT_KEY_COLLISION_RULE: &str = "layout.slot-key-collision";

/// A [`LAYOUT_SLOT_KEY_COLLISION_RULE`] error per group of field slots in one kind's
/// layout that share a slot key.
pub fn layout_slot_key_collision_admissibility(
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<check::Diagnostic> {
    let mut diagnostics = Vec::new();
    for kind in declared_kinds.values() {
        let crate::kind::Content::Layout(layout) = &kind.content else {
            continue;
        };
        let mut by_key: BTreeMap<String, Vec<&str>> = BTreeMap::new();
        for region in &layout.regions {
            if let crate::layout::LayoutRegion::Field { slot } = region {
                by_key
                    .entry(crate::layout::slot_key(slot))
                    .or_default()
                    .push(slot);
            }
        }
        for (key, slots) in by_key.into_iter().filter(|(_, slots)| slots.len() > 1) {
            let named = slots
                .iter()
                .map(|slot| format!("`{slot}`"))
                .collect::<Vec<_>>()
                .join(", ");
            diagnostics.push(check::Diagnostic::error(
                LAYOUT_SLOT_KEY_COLLISION_RULE,
                &kind.name,
                format!(
                    "kind `{}` declares field slots {named}, which all reduce to `{key}` once \
                     case and punctuation are dropped, so no heading can name just one of \
                     them; rename the slots so each is distinct",
                    kind.name,
                ),
            ));
        }
    }
    diagnostics
}

/// The diagnostic `rule` id for two distinct kinds resolving to the same `at`
/// (root+glob) locus. Sibling of [`KIND_COLLISION_RULE`], which guards the bare-name
/// namespace; this one guards the locus namespace — a document's kind is its position
/// alone, so two kinds selecting the same locus is a routing ambiguity, not two homes.
const LOCUS_COLLISION_RULE: &str = "kind.locus-collision";

/// The diagnostic `rule` id for two distinct kinds declaring the same `collection_address`
/// (manifest + key_path). Sibling of [`LOCUS_COLLISION_RULE`], which guards file-locus
/// collisions; this one guards manifest-registration collisions — two kinds at the same
/// address register members ambiguously, each silently union-selecting the other's members.
const COLLECTION_ADDRESS_COLLISION_RULE: &str = "kind.collection-address-collision";

/// The diagnostic `rule` id for a kind named for a root key the lock itself writes.
/// Sibling of [`LOCUS_COLLISION_RULE`] and [`COLLECTION_ADDRESS_COLLISION_RULE`], which
/// guard collisions *between* kinds; this one guards the collision between a kind and the
/// lock's own root namespace — every kind's roll-up rows ride at a root key spelled with
/// the kind's name, so a kind wearing a reserved one silently overwrites what the lock
/// keeps there.
const RESERVED_LOCK_KEY_RULE: &str = "kind.reserved-lock-key";

/// Reserved-lock-root-key findings over the **effective** kind set: the overlaid built-in
/// definitions plus the genuinely-custom rows, the same set
/// [`locus_collision_diagnostics`] judges. Emit writes each kind's roll-up rows at a
/// root lock key spelled with the kind's name, then writes its own root keys over the top
/// — the engine stamp and the `[declaration]` table (`drift::RESERVED_LOCK_ROOT_KEYS`) —
/// so a kind named `engine` erases the stamp and a kind named `declaration` loses its
/// whole roll-up array, each without a word. One error per kind wearing a reserved name,
/// naming the key, what the lock keeps there, and the one exit: rename the kind.
pub fn reserved_kind_name_diagnostics(
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<check::Diagnostic> {
    let mut diagnostics = Vec::new();
    for name in declared_kinds.values().map(|kind| kind.name.as_str()) {
        let Some((_, held)) = drift::RESERVED_LOCK_ROOT_KEYS
            .iter()
            .find(|(key, _)| *key == name)
        else {
            continue;
        };
        diagnostics.push(check::Diagnostic::error(
            RESERVED_LOCK_KEY_RULE,
            name,
            format!(
                "kind `{name}` is a reserved lock root key — the lock keeps {held} there, and \
                 every kind's roll-up rows ride at the root key its name spells, so this kind's \
                 rows and that value would overwrite one another silently; rename the kind",
            ),
        ));
    }
    diagnostics
}

/// Governs-glob-collision findings over the **effective** kind set: the built-in
/// definitions, each overlaid with any `row_relocates_builtin` row that moves its
/// locus, plus the genuinely-custom rows. Two distinct kinds resolving to the same
/// `governs` (root+glob) would silently double-route every matching document into both
/// member sets — a document's kind is its position alone (`representation.md`) — so each
/// shared locus surfaces one error naming the kinds and the glob. A relocation is
/// resolved before comparison, so moving a built-in's locus to a fresh path is never a
/// self-collision; moving it *onto* a custom kind's locus is.
///
/// Manifest kinds (a `collection_address`) are excluded: they register members at an
/// address *inside* a host manifest, never claiming the whole document, so a manifest
/// kind legitimately shares its host file with the file-locus kind that owns it whole (a
/// `hook` and a `settings.json`-owning kind coexist). The mining the spec forbids is two
/// *document* kinds contending for one file; two manifest kinds contending for one
/// collection address is a distinct, out-of-scope question.
///
/// A nested file kind falls out for a stronger reason: it governs no glob at all — its
/// members' paths compose from their host's unit and the host template's pattern — so it
/// enters no bucket and can contend with nobody. That is the whole point of the locus.
pub fn locus_collision_diagnostics(
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<check::Diagnostic> {
    let mut by_governs: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for kind in declared_kinds.values() {
        let Some(governs) = &kind.governs else {
            continue;
        };
        if kind.collection_address.is_some() {
            continue;
        }
        // Each template is its own locus: two kinds sharing any one of them collide there.
        for glob in &governs.globs {
            // A base whose subkind shares a whole template cedes every document there.
            let pattern = crate::kind::locus_pattern(&governs.root, glob);
            if kind.ceded.iter().any(|cede| cede.pattern == pattern) {
                continue;
            }
            by_governs
                .entry((governs.root.as_str(), glob.as_str()))
                .or_default()
                .push(kind.name.as_str());
        }
    }
    by_governs
        .into_iter()
        .filter(|(_, names)| names.len() > 1)
        .map(|((root, glob), mut names)| {
            names.sort_unstable();
            locus_collision_diagnostic(root, glob, &names)
        })
        .collect()
}

/// A [`LOCUS_COLLISION_RULE`] finding naming every kind that shares the
/// `root`/`glob` locus and the glob itself.
fn locus_collision_diagnostic(root: &str, glob: &str, names: &[&str]) -> check::Diagnostic {
    let named = names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ");
    check::Diagnostic::error(
        LOCUS_COLLISION_RULE,
        format!("{root}/{glob}"),
        format!(
            "kinds {named} share the locus glob `{root}/{glob}` — a document's kind is \
             its position alone, so two kinds selecting the same locus would route every \
             matching document into both member sets; give each kind a distinct `locus`",
        ),
    )
}

/// Per-document locus-collision findings: every discovered document two file kinds'
/// loci both reach, one error per document naming the kinds and the remedy — a literal
/// exclude of that path on the kind that does not own it. Judged over the documents
/// discovery actually finds, never the templates, so an overlap no document occupies
/// collides with nothing, and a kind that already excludes the path does not reach it.
///
/// Kinds sharing one template (root and glob) are left to
/// [`locus_collision_diagnostics`]: a document that only such a set reaches draws no
/// second finding here. Manifest and
/// nested-file kinds stay out for the reasons that check states.
pub fn document_locus_collision_diagnostics(
    declared_kinds: &BTreeMap<String, CustomKind>,
    disc: &import::Discovery,
) -> Vec<check::Diagnostic> {
    let harness = crate::path::normalize_path(disc.harness());
    let mut by_document: BTreeMap<String, Vec<&CustomKind>> = BTreeMap::new();
    for kind in declared_kinds.values() {
        let Some(governs) = &kind.governs else {
            continue;
        };
        if kind.collection_address.is_some() {
            continue;
        }
        for file in import::discover_kind_files(disc, kind, governs, import::LocalOverride::Honored)
        {
            let relative = file.strip_prefix(&harness).unwrap_or(&file);
            let relative = crate::path::HarnessRelativePath::from_path(relative);
            by_document
                .entry(relative.to_string())
                .or_default()
                .push(kind);
        }
    }
    by_document
        .into_iter()
        .filter(|(_, kinds)| {
            // A template every reaching kind declares is the whole-locus collision's.
            let mut shared: Option<BTreeSet<(&str, &str)>> = None;
            for governs in kinds.iter().filter_map(|kind| kind.governs.as_ref()) {
                let own: BTreeSet<(&str, &str)> = governs
                    .globs
                    .iter()
                    .map(|glob| (governs.root.as_str(), glob.as_str()))
                    .collect();
                shared = Some(match shared {
                    None => own,
                    Some(shared) => shared.intersection(&own).copied().collect(),
                });
            }
            let named: BTreeSet<&str> = kinds.iter().map(|kind| kind.name.as_str()).collect();
            named.len() > 1 && shared.is_none_or(|shared| shared.is_empty())
        })
        .map(|(document, kinds)| {
            let mut names: Vec<&str> = kinds.iter().map(|kind| kind.name.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            let named = names
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", ");
            check::Diagnostic::error(
                LOCUS_COLLISION_RULE,
                document.clone(),
                format!(
                    "document `{document}` is reached by the loci of kinds {named} — a \
                     document's kind is its position alone, so two kinds must never govern \
                     one document; add the literal path `{document}` to the `exclude` of \
                     each kind here that does not own it",
                ),
            )
        })
        .collect()
}

/// Collection-address-collision findings: two distinct kinds declaring the same
/// manifest and key_path would silently union their selections and cross-apply each
/// other's contracts. Each shared address surfaces one error naming the kinds, the
/// manifest, and the key path. Like [`locus_collision_diagnostics`], this check runs
/// over the effective kind set: the overlaid built-in kinds plus the custom rows.
pub fn collection_address_collision_diagnostics(
    declared_kinds: &BTreeMap<String, CustomKind>,
) -> Vec<check::Diagnostic> {
    let mut by_address: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for kind in declared_kinds.values() {
        let (Some(collection_address), Some(manifest)) =
            (&kind.collection_address, kind.manifest())
        else {
            continue;
        };
        by_address
            .entry((manifest, collection_address.key_path.wire_label()))
            .or_default()
            .push(kind.name.as_str());
    }
    by_address
        .into_iter()
        .filter(|(_, names)| names.len() > 1)
        .map(|((manifest, key_path), mut names)| {
            names.sort_unstable();
            collection_address_collision_diagnostic(manifest, key_path, &names)
        })
        .collect()
}

/// A [`COLLECTION_ADDRESS_COLLISION_RULE`] finding naming every kind that shares the
/// given manifest and key_path address.
fn collection_address_collision_diagnostic(
    manifest: &str,
    key_path: &str,
    names: &[&str],
) -> check::Diagnostic {
    let named = names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ");
    check::Diagnostic::error(
        COLLECTION_ADDRESS_COLLISION_RULE,
        format!("{manifest}#{key_path}"),
        format!(
            "kinds {named} declare the same `collectionAddress` (`{manifest}#{key_path}`) — \
             two manifest kinds contending for one address would register members ambiguously, \
             each silently union-selecting the other's members; give each kind a distinct address",
        ),
    )
}

/// Every kind a joined clause names that this corpus declares none of. Nothing here
/// selects such a clause, so it judges nothing — but a layer must fail closed whether
/// or not the host happens to give its clauses something to range over, so the rows
/// still face the admissibility their kind's own dispatcher would have run.
pub fn joined_kind_admissibility(
    joined: &[drift::ClauseRow],
    contracts: &BTreeMap<String, Contract>,
) -> Result<Vec<check::Diagnostic>, compose::ClauseRowError> {
    let undeclared: BTreeSet<&str> = joined
        .iter()
        .filter_map(|row| row.kind.as_deref())
        .filter(|kind| !contracts.contains_key(*kind))
        .collect();
    let mut diagnostics = Vec::new();
    for kind in undeclared {
        let contract = compose::default_contract_from_rows(joined, &[], kind)?;
        diagnostics.extend(engine::admissibility(&contract, &engine::Locus::Document));
    }
    Ok(diagnostics)
}

/// The binding a **root-family** predicate judges, or `None` for every predicate whose
/// judge reads the selection it is bound at.
///
/// Each of these is decided once over the whole input by a judge that reads its clause
/// off the root member's selection ([`engine::root_clause`]) and nowhere else — the
/// route walk (`resolves`), the import classifier (`import-backed`), the reachability
/// closure (`reachable`), the discovery walk (`locus-declared`), the lock-versus-disk
/// read (`fresh`), the lock's engine stamp (`engine-matches`). `resolves` alone has a
/// second reader: the requirement-coverage tier judges a dangling `satisfies` link under
/// the `requirement` kind's `resolves` clause ([`crate::coverage::check`]).
///
/// The match names every arm rather than defaulting, so the next root-bound predicate
/// is asked this question at compile time rather than admitted anywhere by omission.
fn judged_binding(predicate: &crate::contract::Predicate) -> Option<RootFamilyBinding> {
    use crate::contract::Predicate;
    match predicate {
        Predicate::Resolves => Some(RootFamilyBinding::RootOrRequirement),
        Predicate::ImportBacked
        | Predicate::Reachable
        | Predicate::LocusDeclared
        | Predicate::Fresh
        | Predicate::EngineMatches => Some(RootFamilyBinding::Root),
        Predicate::Required { .. }
        | Predicate::Optional { .. }
        | Predicate::Type { .. }
        | Predicate::MinLen { .. }
        | Predicate::MaxLen { .. }
        | Predicate::Range { .. }
        | Predicate::Enum { .. }
        | Predicate::Deny { .. }
        | Predicate::ForbiddenKeys { .. }
        | Predicate::ClosedKeys
        | Predicate::AllowedChars { .. }
        | Predicate::Shape { .. }
        | Predicate::Extent { .. }
        | Predicate::RequireSections { .. }
        | Predicate::MustDefine { .. }
        | Predicate::SectionContains { .. }
        | Predicate::NameMatchesDir
        | Predicate::UniqueName
        | Predicate::Unshadowed
        | Predicate::DependencyExists
        | Predicate::Count { .. }
        | Predicate::Unique { .. }
        | Predicate::Listing { .. }
        | Predicate::Membership { .. }
        | Predicate::Degree { .. }
        | Predicate::ReachedFrom { .. }
        | Predicate::Kind { .. }
        | Predicate::GlobValid { .. }
        | Predicate::MentionReachable { .. }
        | Predicate::TriggerAgrees { .. }
        | Predicate::FormatPlacesEdges
        | Predicate::Loads { .. }
        | Predicate::When { .. } => None,
    }
}

/// Where a root-family predicate's judge reads its clause ([`judged_binding`]).
#[derive(Clone, Copy)]
enum RootFamilyBinding {
    /// The root member's selection alone.
    Root,
    /// The root member's selection, or the `requirement` kind's contract.
    RootOrRequirement,
}

impl RootFamilyBinding {
    /// Whether a clause on `kind`'s contract reaches this predicate's judge.
    fn admits_kind(self, kind: &str) -> bool {
        match self {
            Self::Root => false,
            Self::RootOrRequirement => kind == compose::REQUIREMENT_KIND,
        }
    }

    /// The binding the judge reads, as the refusal names it.
    fn named(self) -> &'static str {
        match self {
            Self::Root => "the root member's contract (a clause row naming no kind)",
            Self::RootOrRequirement => {
                "the root member's contract (a clause row naming no kind) or the \
                 `requirement` kind's"
            }
        }
    }
}

/// The binding a **root-family** predicate's judge reads, as a refusal names it — or
/// `None` for a predicate judged at the selection it is bound on. No root-family judge
/// reads a requirement's opt-in selection, so the roster fence refuses every `Some`.
#[must_use]
pub fn root_family_binding(predicate: &crate::contract::Predicate) -> Option<&'static str> {
    judged_binding(predicate).map(RootFamilyBinding::named)
}

/// Refuse a **root-family** clause bound at a kind whose contract its judge never reads
/// — a vacuous clause. `resolves` on the
/// `skill` kind's `expect` lifts, dials and labels like any clause, but the route walk
/// reads only the root's `resolves`, so the skill clause would report nothing whatever
/// the tree holds: a green that judged nothing. Refused naming the binding the predicate
/// does judge, so the author moves the clause rather than drops the intent.
///
/// A selection-grain predicate whose judge reads the selection it sits on — `count`,
/// `unique`, `degree` — judges the kind's population and is no part of this family.
pub fn root_predicate_admissibility(
    contracts: &BTreeMap<String, Contract>,
) -> Vec<check::Diagnostic> {
    let mut diagnostics = Vec::new();
    for (kind, contract) in contracts {
        for clause in &contract.clauses {
            let Some(binding) = judged_binding(&clause.predicate) else {
                continue;
            };
            if binding.admits_kind(kind) {
                continue;
            }
            diagnostics.push(check::Diagnostic::error(
                &clause.label,
                &contract.name,
                format!(
                    "`{}` is bound at the `{kind}` kind, but its judge reads the clause \
                     off {} and nowhere else, so this clause would judge nothing — a \
                     vacuous clause. Bind it there instead",
                    clause.predicate.key(),
                    binding.named(),
                ),
            ));
        }
    }
    diagnostics
}

/// The diagnostic `rule` id a precondition the agent could never satisfy reports under.
const PRECONDITION_ADMISSIBILITY_RULE: &str = "precondition.admissibility";

/// The diagnostic `rule` id a precondition whose skill's path gate misses its area
/// reports under — advisory, since containment is decided by representative witness.
const PRECONDITION_REACH_RULE: &str = "precondition.reach";

/// Judge each playbook area's precondition against the members that must satisfy it:
/// refused where its skill sets `disable-model-invocation`, or where an agent that can
/// call a guarded file tool cannot call `Skill` (its `tools` omit it, or its
/// `disallowedTools` include it); advised where the skill's own `paths` gate does not
/// contain the area, so the skill is unlisted where the area refuses.
///
/// A precondition naming no composed skill is silent here: the area row's address
/// resolves nowhere, which is no satisfiability question.
pub fn precondition_admissibility(
    areas: &[drift::AreaRow],
    by_kind: &BTreeMap<&str, &[extract::Features]>,
) -> Vec<check::Diagnostic> {
    let skills = by_kind
        .get(builtin_kind::SKILL)
        .copied()
        .unwrap_or_default();
    let agents = by_kind
        .get(builtin_kind::AGENT)
        .copied()
        .unwrap_or_default();
    let mut diagnostics = Vec::new();
    for area in areas {
        let Some(address) = &area.precondition else {
            continue;
        };
        let Some(skill) = skills
            .iter()
            .find(|skill| member_address::address_of(builtin_kind::SKILL, &skill.id) == *address)
        else {
            continue;
        };
        if skill
            .fields
            .get(builtin_kind::DISABLE_MODEL_INVOCATION)
            .is_some_and(is_true)
        {
            diagnostics.push(check::Diagnostic::error(
                PRECONDITION_ADMISSIBILITY_RULE,
                &area.rule,
                format!(
                    "the precondition on `{}` requires `{address}` in context, but that skill \
                     sets `{}: true`, so the agent can never invoke it \
                     and every file tool on the area refuses for good — let the model invoke \
                     the skill, or drop the precondition",
                    area.rule,
                    builtin_kind::DISABLE_MODEL_INVOCATION
                ),
            ));
        }
        for agent in agents {
            if let Some(reason) = skill_unreachable_for(agent, &skill.id) {
                diagnostics.push(check::Diagnostic::error(
                    PRECONDITION_ADMISSIBILITY_RULE,
                    member_address::address_of(builtin_kind::AGENT, &agent.id),
                    format!(
                        "agent `{}` can call the file tools the precondition on `{}` gates, \
                         but {reason}, so it can never put `{address}` in its context and \
                         every such call on the area refuses — let the agent call `{SKILL_TOOL}`, \
                         or take the file tools away from it",
                        agent.id, area.rule
                    ),
                ));
            }
        }
        let gate = crate::graph::declared_globs(skill, "paths");
        if gate.is_empty() {
            continue;
        }
        if let Some(uncovered) = crate::graph::uncontained(&area.paths, &gate) {
            diagnostics.push(check::Diagnostic::warn(
                PRECONDITION_REACH_RULE,
                &area.rule,
                format!(
                    "the precondition on `{}` requires `{address}`, but the area glob \
                     `{uncovered}` is not in that skill's `paths` gate ({}), so the skill can \
                     be unlisted where the area refuses — widen the skill's `paths` to the \
                     area, or narrow the area",
                    area.rule,
                    gate.iter()
                        .map(|glob| format!("`{glob}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
        }
    }
    diagnostics
}

/// Why `agent` can reach a guarded file tool yet never call `Skill` for the skill named
/// `skill`, or `None` when it can call it or never reaches a guarded tool at all.
fn skill_unreachable_for(agent: &extract::Features, skill: &str) -> Option<String> {
    let tools = agent
        .fields
        .get(builtin_kind::AGENT_TOOLS)
        .map(tool_entries);
    let disallowed = agent
        .fields
        .get(builtin_kind::AGENT_DISALLOWED_TOOLS)
        .map(tool_entries)
        .unwrap_or_default();
    let allows = |name: &str| {
        tools
            .as_ref()
            .is_none_or(|tools| tools.iter().any(|entry| entry_names(entry, name, None)))
            && !disallowed
                .iter()
                .any(|entry| entry.split_once('(').is_none() && entry == name)
    };
    let gated = crate::install::GUARD_MATCHER.split('|').any(allows);
    if !gated {
        return None;
    }
    if disallowed
        .iter()
        .any(|entry| entry_names(entry, SKILL_TOOL, Some(skill)))
    {
        return Some(format!(
            "its `{}` include `{SKILL_TOOL}`",
            builtin_kind::AGENT_DISALLOWED_TOOLS
        ));
    }
    if tools.as_ref().is_some_and(|tools| {
        !tools
            .iter()
            .any(|entry| entry_names(entry, SKILL_TOOL, Some(skill)))
    }) {
        return Some(format!(
            "its `{}` omit `{SKILL_TOOL}`",
            builtin_kind::AGENT_TOOLS
        ));
    }
    None
}

/// Whether a tool-list `entry` names the tool `name`: bare, or with a parenthesized
/// argument — any argument when `argument` is `None`, else that one.
fn entry_names(entry: &str, name: &str, argument: Option<&str>) -> bool {
    match entry.split_once('(') {
        None => entry == name,
        Some((tool, rest)) => {
            tool.trim() == name
                && argument.is_none_or(|argument| rest.trim_end_matches(')').trim() == argument)
        }
    }
}

/// The entries of an agent's tool-list field: a comma-separated string or a list of
/// strings, each trimmed, blanks dropped.
fn tool_entries(value: &serde_json::Value) -> Vec<String> {
    let raw: Vec<&str> = match value {
        serde_json::Value::String(text) => text.split(',').collect(),
        serde_json::Value::Array(items) => items.iter().filter_map(|item| item.as_str()).collect(),
        _ => Vec::new(),
    };
    raw.into_iter()
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(String::from)
        .collect()
}

/// Whether a frontmatter value reads as YAML `true` — the boolean, or its string spelling.
fn is_true(value: &serde_json::Value) -> bool {
    value.as_bool() == Some(true) || value.as_str() == Some("true")
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::builtin_kind;
    use crate::extract::Features;
    use crate::test_support;

    /// A lock-shaped [`drift::ClauseRow`] at `label`, carrying only the columns a
    /// collision reads over [`test_support::clause_row`]'s defaults.
    fn clause_row(kind: Option<&str>, label: &str, severity: &str) -> drift::ClauseRow {
        drift::ClauseRow {
            id: Some(label.to_string()),
            kind: kind.map(str::to_string),
            ..test_support::clause_row("required", severity)
        }
    }

    /// The effective kind set a judge ranges over, keyed by bare name exactly as the run
    /// publishes it ([`compose::LockFamily::declared_kinds`]).
    fn kind_set(kinds: Vec<CustomKind>) -> BTreeMap<String, CustomKind> {
        kinds
            .into_iter()
            .map(|kind| (kind.name.clone(), kind))
            .collect()
    }

    /// A declared kind at `name` governing nothing — the no-locus half of the fixtures
    /// below, which the two locus fences range over.
    fn host_composed(name: &str) -> CustomKind {
        CustomKind::host_composed(name, crate::kind::Extraction::new(Vec::new()))
    }

    /// A declared kind at `name` governing `root`/`glob` — the `at`-locus half.
    fn at_locus(name: &str, root: &str, glob: &str) -> CustomKind {
        CustomKind::new(
            name,
            crate::kind::Governs {
                root: root.to_string(),
                globs: vec![glob.to_string()],
            },
            crate::kind::Extraction::new(Vec::new()),
        )
    }

    /// The one message of `findings`, or a panic naming what was found instead.
    fn only_message(findings: &[check::Diagnostic]) -> &str {
        assert_eq!(
            findings.len(),
            1,
            "expected one finding, got: {findings:#?}"
        );
        &findings[0].message
    }

    #[test]
    fn a_clause_collision_names_the_site_of_every_colliding_row() {
        let declarations = drift::Declarations {
            clauses: vec![clause_row(Some("skill"), "skill.required", "required")],
            requirements: vec![drift::RequirementRow {
                fill: Default::default(),
                name: "approved-model".to_string(),
                kind: None,
                required: true,
                clauses: vec![clause_row(None, "skill.required", "advisory")],
                verifier: None,
                prose: None,
            }],
            ..drift::Declarations::default()
        };
        let message = only_message(&clause_collision_diagnostics(&declarations, &[])).to_string();
        // The shared label is the one thing both rows already agree on: what the author
        // needs is which two declarations to open.
        assert!(
            message.contains("the `skill` kind's own clauses at severity `required`"),
            "the host kind's row must be named: {message}"
        );
        assert!(
            message.contains("requirement `approved-model`'s own clauses at severity `advisory`"),
            "the requirement's nested row must be named: {message}"
        );
    }

    #[test]
    fn a_joined_layer_row_is_named_as_the_layer_it_arrived_on() {
        let declarations = drift::Declarations {
            clauses: vec![clause_row(Some("rule"), "rule.required", "required")],
            ..drift::Declarations::default()
        };
        let joined = vec![clause_row(Some("rule"), "rule.required", "required")];
        let message =
            only_message(&clause_collision_diagnostics(&declarations, &joined)).to_string();
        assert!(
            message.contains("a joined layer's clauses"),
            "the joined row must be named as the layer's: {message}"
        );
    }

    #[test]
    fn a_joined_layers_own_guard_body_twins_are_refused_like_the_hosts() {
        // A layer's guarded body is address space it shares with itself, so two rows under
        // one label leave both unaddressable however the join qualified the guard above
        // them.
        let body = || clause_row(None, "rule.when.status=draft.required.owner", "required");
        let joined = vec![drift::ClauseRow {
            body: Some(vec![body(), body()]),
            ..clause_row(Some("rule"), "rule.when.status=draft", "required")
        }];
        let message = only_message(&clause_collision_diagnostics(
            &drift::Declarations::default(),
            &joined,
        ))
        .to_string();
        assert!(
            message.contains("rule.when.status=draft.required.owner"),
            "the colliding body address must be named: {message}"
        );
        assert!(
            message.contains("guard `rule.when.status=draft`'s body clauses"),
            "sited under the joined guard the rows hang off: {message}"
        );
    }

    #[test]
    fn an_orphaned_nested_member_names_the_declaration_that_would_admit_it() {
        let declarations = drift::Declarations {
            nested_members: vec![drift::NestedMemberRow {
                host: "spec:intent".to_string(),
                kind: "invariant".to_string(),
                key: "loud-or-nothing".to_string(),
                leaves: BTreeMap::new(),
                collections: Vec::new(),
                placed_edges: None,
                rendered_lines: None,
                rendered_chars: None,
            }],
            ..drift::Declarations::default()
        };
        let message = only_message(&nested_member_admissibility(&declarations)).to_string();
        assert!(
            message.contains("declare `invariant` in the `templates` of the kind that governs"),
            "the admitting declaration must be named: {message}"
        );
    }

    #[test]
    fn an_ambiguous_satisfies_label_names_the_qualified_spellings_that_resolve_it() {
        let declarations = drift::Declarations {
            satisfies: vec![drift::SatisfiesRow {
                member: "review".to_string(),
                requirement: "gated".to_string(),
            }],
            ..drift::Declarations::default()
        };
        let skills = vec![test_support::features("review")];
        let rules = vec![test_support::features("review")];
        let by_kind: BTreeMap<&str, &[Features]> =
            BTreeMap::from([("skill", skills.as_slice()), ("rule", rules.as_slice())]);
        let message =
            only_message(&satisfies_label_admissibility(&declarations, &by_kind)).to_string();
        assert!(
            message.contains("`rule:review`") && message.contains("`skill:review`"),
            "both qualified spellings must be offered: {message}"
        );
    }

    #[test]
    fn a_kind_collision_names_the_fact_that_diverges_from_the_builtin() {
        let row = drift::KindFactRow {
            unit_shape: Some("file".to_string()),
            ..test_support::kind_fact_row("skill")
        };
        let findings = kind_collision_diagnostics(&[&row], &builtin_kind::definitions()).unwrap();
        let message = only_message(&findings).to_string();
        assert!(
            message.contains("`unit_shape` (`file`)"),
            "the diverging fact must be named: {message}"
        );
        assert!(
            !message.contains("`format`"),
            "a fact matching the built-in's is no part of the edit: {message}"
        );
    }

    #[test]
    fn a_reserved_lock_key_kind_name_names_the_key_its_holder_and_the_rename() {
        let engine = host_composed("engine");
        let declaration = host_composed("declaration");
        let message = only_message(&reserved_kind_name_diagnostics(&kind_set(vec![
            engine.clone(),
        ])))
        .to_string();
        assert!(
            message.contains("`engine`") && message.contains("engine version"),
            "the key and what the lock keeps there must be named: {message}"
        );
        assert!(
            message.contains("rename the kind"),
            "the one exit must be named: {message}"
        );
        assert_eq!(
            reserved_kind_name_diagnostics(&kind_set(vec![engine, declaration])).len(),
            2,
            "one error per kind wearing a reserved name"
        );

        // A kind named anything else is no collision with the lock's root namespace.
        assert!(
            reserved_kind_name_diagnostics(&kind_set(vec![host_composed("engineer")])).is_empty()
        );
    }

    #[test]
    fn a_local_locus_fault_names_the_two_columns_that_resolve_it() {
        let scratch = CustomKind {
            commitment: Some(crate::kind::Commitment::Local),
            ..host_composed("scratch")
        };
        let findings = local_locus_admissibility(&kind_set(vec![scratch]));
        let message = only_message(&findings).to_string();
        assert!(
            message.contains("declare a `locus` for `scratch`")
                && message.contains("drop its `local` commitment"),
            "both exits must be named: {message}"
        );
    }

    #[test]
    fn a_registration_locus_fault_names_the_two_columns_that_resolve_it() {
        let nested_note = CustomKind {
            registration: vec![crate::kind::Registration::Always],
            ..host_composed("nested-note")
        };
        let findings = registration_locus_admissibility(&kind_set(vec![nested_note]));
        let message = only_message(&findings).to_string();
        assert!(
            message.contains("drop the `registration` from `nested-note`")
                && message.contains("give the kind a `locus` of its own"),
            "both exits must be named: {message}"
        );
    }

    #[test]
    fn a_workspace_rooted_at_locus_names_the_re_rooting() {
        let findings = at_locus_under_workspace_admissibility(&kind_set(vec![at_locus(
            "note",
            ".temper/notes",
            "*.md",
        )]));
        let message = only_message(&findings).to_string();
        assert!(
            message.contains("re-root `note`'s `locus` outside `.temper/`"),
            "the re-rooting must be named: {message}"
        );
    }

    #[test]
    fn a_relocation_rooting_a_builtin_under_the_workspace_is_refused_like_a_custom_kinds() {
        // The row relocates rather than collides: it diverges from the built-in on nothing
        // but its locus, so `overlay_builtin_kind` moves `skill`'s `governs` onto it and the
        // effective kind the judge sees is a built-in rooted under the workspace.
        let relocation = drift::KindFactRow {
            locus_root: Some(".temper/skills".to_string()),
            locus_glob: vec!["*/SKILL.md".to_string()],
            ..test_support::kind_fact_row("skill")
        };
        let declarations = drift::Declarations {
            kinds: vec![relocation],
            ..drift::Declarations::default()
        };
        let skill = builtin_kind::definition("skill").expect("the skill kind ships embedded");
        let overlaid = compose::overlay_builtin_kind(&skill, &declarations).expect("overlay");
        assert_eq!(
            overlaid
                .governs
                .as_ref()
                .map(|governs| governs.root.as_str()),
            Some(".temper/skills"),
            "the fixture must actually relocate the built-in, or the judge ranges over nothing"
        );

        let findings = at_locus_under_workspace_admissibility(&kind_set(vec![overlaid]));
        let message = only_message(&findings).to_string();
        assert!(
            message.contains("re-root `skill`'s `locus` outside `.temper/`"),
            "a relocated built-in buries its members the same way: {message}"
        );
    }

    #[test]
    fn a_local_locus_rooted_at_the_workspace_is_admissible_as_the_shipped_dial_is() {
        // The empty verdict, spelled rather than inherited: discovery's `.temper/` fence is
        // a presumption it waives for a local-locus kind's own walk, so the locus buries
        // nothing and the judge must stay silent over it. The shipped `dial` is the case.
        let dial = builtin_kind::definition(crate::dial::KIND).expect("the dial kind ships");
        let kinds = kind_set(vec![dial]);
        assert!(
            kinds.values().any(|kind| kind
                .governs
                .as_ref()
                .is_some_and(|governs| governs.root == crate::WORKSPACE_DIR)),
            "the fixture must root a kind at the workspace, or the silence is vacuous"
        );
        assert!(
            at_locus_under_workspace_admissibility(&kinds).is_empty(),
            "a local locus under the workspace is the declared exception"
        );
    }

    #[test]
    fn duplicate_prose_regions_name_only_the_regions_that_can_never_carry_a_byte() {
        let prose = |import: Option<&str>| crate::layout::LayoutRegion::Prose {
            import: import.map(str::to_string),
        };
        let spec = CustomKind {
            content: crate::kind::Content::Layout(crate::layout::Layout {
                regions: vec![prose(None), prose(Some("head.md")), prose(None)],
            }),
            ..at_locus("spec", "specs", "*.md")
        };
        let findings = layout_duplicate_prose_region_admissibility(&kind_set(vec![spec]));
        let message = only_message(&findings).to_string();
        // Region 1 imports, so it carries bytes; region 0 is the one that reads. Only
        // region 2 is the no-op, and only it is what the author edits.
        assert!(
            message.contains("only region 0 can carry text") && message.contains("(region 2)"),
            "only the dead region must be named: {message}"
        );
    }
}
