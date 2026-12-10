//! The generic contract engine — evaluate a [`Contract`]'s clauses over
//! extracted [`Features`].
//!
//! An author-declared contract (a closed set of decidable clauses) is validated
//! by this one generic engine. The engine knows no artifact kind and no rule name — it reads
//! only the declared clauses and the deterministically-extracted features, so
//! there is nowhere to hardcode an opinion.
//!
//! For each artifact's [`Features`], [`validate`] evaluates every clause as a
//! decidable predicate and, on a false predicate, emits a [`check::Diagnostic`]:
//!
//! - **severity** is the clause's *declared* weight — `required` ⇒ [`Error`],
//!   `advisory` ⇒ [`Warn`] — never a tool-baked split.
//! - **rule** is the clause key (the predicate's TOML discriminator, e.g.
//!   `max-len`), so a finding names the clause that produced it.
//! - **artifact** is the features' `id`.
//!
//! ## The two grains
//!
//! A clause binds to a [`Selection`] and evaluates at one of two grains. [`judge`]
//! judges the selection grain — the set predicates, over whatever selector picked the
//! set (`crate::graph::degree` reads the same selections, since a degree bound needs
//! the reference graph the members alone do not carry). The member grain — one member's
//! own [`Features`] — has two entry points over one body ([`member_findings`]):
//! [`validate`] for a kind's contract, and [`judge_members`] for the opt-in selections
//! no contract covers.
//!
//! ## The honest bound (`verifier` philosophy)
//!
//! A predicate no judge decides never degrades to a working no-op: [`admissibility`]
//! **fences it**, so a hand-authored clause fails loudly instead of quietly deciding
//! nothing. One predicate is fenced outright — `dependency-exists`, which names no
//! decidable reference syntax or extractor, so no projection carries the fact it would
//! range over. One placement is fenced the same way: a set predicate inside a `when`
//! guard's body, which binds at an element and has no selection to range over.
//!
//! [`Error`]: check::Severity::Error
//! [`Warn`]: check::Severity::Warn

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value as JsonValue;

use crate::check::{self, Diagnostic};
use crate::contract::{
    self, CharPosition, Clause, Contract, EdgeBound, ExtentUnit, LoadMoment, Predicate,
};
use crate::extract::{FeatureValue, Features, ValueType, json_to_feature};

/// Validate every artifact's [`Features`] against the contract's clauses,
/// collecting a [`Diagnostic`] per violation at the clause's declared severity.
///
/// The artifact slice is passed whole because cross-artifact clauses (e.g.
/// `unique-name`) decide over the set, not one unit — the whole-kind slice
/// [`crate::extract::Features`] is carried in.
///
/// This is the **member grain** only. A clause whose predicate ranges over the
/// selection is skipped here and judged by [`judge`] over the assembled corpus: this
/// loop sees one member of the kind's selection at a time, and two of the set
/// predicates reach past the kind's own members entirely (`membership` derives its
/// allowed set from another selection, `degree` counts arcs in the reference graph).
#[must_use]
pub fn validate(contract: &Contract, artifacts: &[Features]) -> Vec<Diagnostic> {
    validate_as_read(
        contract,
        artifacts,
        &FieldDefaults::new(),
        &LoadMoments::new(),
        &BTreeSet::new(),
    )
}

/// The documented defaults a kind's top-level fields read as where a member leaves them
/// unauthored, field name to value — [`crate::kind::CustomKind::field_defaults`], handed
/// in as data so the engine still knows no kind.
pub type FieldDefaults = BTreeMap<String, String>;

/// Each member's [`LoadMoment`], by member id — derived by the caller from where the
/// member sits and which channels its kind registers, handed in as data like
/// [`FieldDefaults`]. A member absent from the map has no load moment a `loads` guard
/// can read, and the guard is silent over it.
pub type LoadMoments = BTreeMap<String, LoadMoment>;

/// No field defaults — the authored bytes, read as written.
static AUTHORED: FieldDefaults = BTreeMap::new();

/// How the runtime reads the one member in hand: its kind's field defaults, and its load
/// moment where it has one.
#[derive(Clone, Copy)]
struct AsRead<'a> {
    defaults: &'a FieldDefaults,
    moment: Option<LoadMoment>,
}

impl AsRead<'_> {
    /// The member read as authored, with no load moment.
    fn authored() -> AsRead<'static> {
        AsRead {
            defaults: &AUTHORED,
            moment: None,
        }
    }
}

/// [`validate`], reading the members as the runtime does: a `when` guard over a field the
/// kind's format defaults locates the default where a member is silent, so a guarded body
/// binds a member the runtime reads under that guard. Only the guard's read moves — every
/// other predicate, and the guarded body's own element, still read the authored bytes, so
/// a defaulted field is never one a `required`, `closed-keys` or `enum` clause sees.
///
/// `moments` carries each member's load moment, the fact a `loads` guard reads.
///
/// A member whose id is in `forgiven` loaded with its frontmatter forgiven as unparseable,
/// so its fields read as unset: the clauses that judge frontmatter
/// ([`Predicate::reads_frontmatter`]) skip it, leaving the advisory that names the unset
/// fields as its one finding.
#[must_use]
pub fn validate_as_read(
    contract: &Contract,
    artifacts: &[Features],
    defaults: &FieldDefaults,
    moments: &LoadMoments,
    forgiven: &BTreeSet<String>,
) -> Vec<Diagnostic> {
    let peers: Vec<&Features> = artifacts.iter().collect();
    let as_loaded = Contract {
        clauses: contract
            .clauses
            .iter()
            .filter(|clause| !clause.predicate.reads_frontmatter())
            .cloned()
            .collect(),
        ..contract.clone()
    };
    artifacts
        .iter()
        .flat_map(|features| {
            let contract = if forgiven.contains(&features.id) {
                &as_loaded
            } else {
                contract
            };
            let read = AsRead {
                defaults,
                moment: moments.get(&features.id).copied(),
            };
            member_findings(contract, features, &peers, read)
        })
        .collect()
}

/// Every member-grain finding one contract's clauses produce over one member — the
/// shared body of the two member-grain passes, [`validate`] over a kind's contract and
/// [`judge_members`] over an opt-in selection's clauses, so one routing rule and one
/// finding shape serve both bindings.
///
/// `peers` is the member's own selection, whole: the cross-member predicates
/// (`unique-name`) decide over the set the clause was bound to, never over a wider one.
/// A clause that ranges over the selection is skipped here and judged by [`judge`].
fn member_findings(
    contract: &Contract,
    features: &Features,
    peers: &[&Features],
    read: AsRead<'_>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for clause in &contract.clauses {
        if clause.predicate.ranges_over_selection() {
            continue;
        }
        for violation in evaluate(contract, &clause.predicate, features, peers, read) {
            // The asserting clause rides its own violation out. A `when` body clause is
            // the clause that actually failed, so its address, its declared weight and
            // its colocated teaching all win over the enclosing guard's: the reader
            // dials the check that fired, at the severity its author declared, taught by
            // the sentence that author wrote. A top-level clause names none of the three
            // and the clause in hand supplies them.
            //
            // This is the one judge that must NOT fold into
            // [`Diagnostic::from_clause`] — deliberate, not an oversight: that
            // constructor reads all three channels off the clause in hand, and here two
            // of the three may come from the violation instead.
            diagnostics.push(
                Diagnostic::new(
                    severity_of(violation.severity.unwrap_or(clause.severity)),
                    violation.label.as_deref().unwrap_or(&clause.label),
                    &features.id,
                    violation.message,
                )
                .with_guidance(violation.guidance.or_else(|| clause.guidance.clone())),
            );
        }
    }
    diagnostics
}

/// Validate a contract against **the definition** — the closed algebra itself —
/// returning an error-severity [`Diagnostic`] per inadmissible clause. This is
/// *admissibility*: the
/// contract earns trust the way a harness does, by passing a check, before it
/// is used to check anything.
///
/// Admissibility composes *on top* of loading, never re-doing it. Closed-
/// vocabulary rejection (an unknown predicate) and charset-range validity are
/// already enforced as load errors in [`crate::contract`]; a [`Contract`] that
/// reached this engine has cleared both. What remains is a clause that could never
/// decide anything at its binding — the rules [`inadmissibilities`] gathers.
///
/// Every finding is [`check::Severity::Error`]: an inadmissible contract must
/// fail the run, exactly as a `required` conformance violation does — there is no
/// "advisory" admissibility, because a contract that cannot be trusted cannot be
/// used. The diagnostic's `artifact` is the contract's display label so a finding
/// names the contract it indicts.
///
/// `locus` is where the bound kind's members live. Most rules never read it; the
/// body-shaped fence does, because a predicate's decidability is a fact about the
/// selection's locus, not about the predicate alone ([`bodyless`]).
#[must_use]
pub fn admissibility(contract: &Contract, locus: &Locus) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for clause in &contract.clauses {
        for message in inadmissibilities(&clause.predicate, locus, &contract.clauses) {
            diagnostics.push(Diagnostic::error(&clause.label, &contract.name, message));
        }
    }
    diagnostics
}

/// The refusal of every top-level `when` guard over the member's load moment in
/// `contract`, bound to `kind`, when `contentless` — none of the kind's registration
/// channels carries a member's content into context, an empty registration included.
/// A moment is read only from those channels, so such a guard could never bind its body:
/// it would judge silently, and refuses rather than degrade to a no-op. Guards do not
/// nest, so only top-level clauses can carry one.
#[must_use]
pub fn contentless_loads_guards(
    contract: &Contract,
    kind: &str,
    contentless: bool,
) -> Vec<Diagnostic> {
    if !contentless {
        return Vec::new();
    }
    contract
        .clauses
        .iter()
        .filter(|clause| {
            matches!(&clause.predicate, Predicate::When { guard, .. }
                if matches!(guard.as_ref(), Predicate::Loads { .. }))
        })
        .map(|clause| {
            Diagnostic::error(
                &clause.label,
                &contract.name,
                format!(
                    "`when` guard `loads` reads the member's load moment off its kind's \
                     registration channels, and none of kind `{kind}`'s channels carries a \
                     member's content into context, so the guard would decide nothing; a \
                     `loads` guard binds only over a kind whose members load"
                ),
            )
        })
        .collect()
}

/// Where a clause's selected members live — the one thing beyond the predicate a
/// vacuity rule reads.
///
/// The distinction is decidability, not taxonomy: a member at the document locus is
/// extracted from a file of its own, so every body-derived feature carries real bytes;
/// an embedded member is read off its host's declared surface and owns no document, so
/// the same features arrive empty and any predicate ranging over them returns one fixed
/// answer for every member. The root's selection is decidable at a third grain again —
/// the whole forest, no one kind's schema behind it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Locus {
    /// The selection's members each own a document — the at-locus binding, where the
    /// full predicate vocabulary is decidable.
    Document,
    /// The members of the named embedded kind, folded from their hosts' bodies.
    Embedded(String),
    /// The **root member's** selection — every discovered member of every kind, the
    /// whole governed forest. Not a member grain at all: the root owns no document and
    /// no field schema, so a member-grain predicate bound here reaches no judge, and
    /// admissibility refuses it rather than let it decide nothing.
    Root,
}

/// The admissibility violations of a single clause's predicate at `locus` — empty when
/// the clause is well-formed over the definition. Three decidable checks live here
/// today: (1) the predicate has a judge at all, since one that does not could only ever
/// return [`Outcome::Indeterminate`] — a silent no-op; (2) a value/key/kind list is
/// non-empty — a list-bearing predicate with an empty list is vacuous (an `enum` over no
/// values admits nothing; `forbidden-keys` over no keys forbids nothing; a `type` over no
/// kinds admits no value the lattice can carry), which the author cannot have meant; and
/// (3) the predicate reads a feature the bound locus carries ([`bodyless`]).
///
/// `siblings` is the clause set this predicate's own clause sits in — the wider context
/// `closed-keys` needs, whose allow-list is those siblings' declared keys and which is
/// therefore vacuous or not depending on them rather than on itself.
///
/// `pub(crate)` so [`crate::roster::admissibility`] reuses the same per-predicate rules
/// for a requirement's own `clauses` — one definition of "vacuous", never a second copy
/// drifting beside it.
pub(crate) fn inadmissibilities(
    predicate: &Predicate,
    locus: &Locus,
    siblings: &[Clause],
) -> Vec<String> {
    let mut messages: Vec<String> = judgeless(predicate).into_iter().collect();
    messages.extend(bodyless(predicate, Binding::Member(locus)));
    messages.extend(rootless(predicate, locus));
    messages.extend(unaddressable(predicate));
    messages.extend(vacuities(predicate, siblings));
    messages.extend(when_restrictions(predicate, locus));
    messages
}

/// The fence message when `predicate` is **member-grain** and the locus is the root's,
/// else `None`.
///
/// The root's selection is the whole governed forest, and a member-grain clause over it
/// would have to name a field in a schema no one kind supplies. The engine does not try:
/// [`judge_members`] runs the member grain over the opt-in selections alone, so such a
/// clause reaches no judge at all. A clause that decides nothing must be refused rather
/// than degrade to a working no-op — the rule [`judgeless`] already states over the
/// predicate alone, here over the predicate at its locus.
///
/// The admissible root vocabulary is therefore the selection grain
/// ([`Predicate::ranges_over_selection`]) and the one member-grain form the root does
/// judge: an each-grain `extent`, bare or under a `loads` guard, over the files an import
/// reaches that no kind claims ([`judge_unclaimed_files`]). Such a file carries a size and
/// a load moment and no field.
fn rootless(predicate: &Predicate, locus: &Locus) -> Option<String> {
    let sizes_unclaimed_files = match predicate {
        Predicate::Extent { whole: false, .. } => true,
        Predicate::When { guard, .. } => matches!(guard.as_ref(), Predicate::Loads { .. }),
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
        | Predicate::Extent { whole: true, .. }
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
        | Predicate::Reachable
        | Predicate::Fresh
        | Predicate::LocusDeclared
        | Predicate::EngineMatches
        | Predicate::Resolves
        | Predicate::ImportBacked
        | Predicate::FormatPlacesEdges
        | Predicate::Loads { .. } => false,
    };
    if !matches!(locus, Locus::Root) || predicate.ranges_over_selection() || sizes_unclaimed_files {
        return None;
    }
    Some(format!(
        "`{}` is a member-grain predicate, and the root member's selection is the whole \
         governed forest rather than one kind's population: there is no single field \
         schema for it to decide over, and no member-grain judge runs over the root, so \
         the clause would decide nothing. Bind it to a kind's `expect` instead",
        predicate.key()
    ))
}

/// The admissibility violations specific to `when` predicates — guard restriction and
/// no-nesting checks, plus recursion into guard and body clauses.
fn when_restrictions(predicate: &Predicate, locus: &Locus) -> Vec<String> {
    let Predicate::When { guard, body } = predicate else {
        return Vec::new();
    };
    let mut messages = Vec::new();

    // Guard must be enum, type or loads; a field guard recurses to check its own
    // admissibilities. A `loads` guard reads a fact only a member at its own document
    // carries: an embedded member loads with its host, so it has no moment to read.
    match guard.as_ref() {
        Predicate::Enum { .. } | Predicate::Type { .. } => {
            messages.extend(inadmissibilities(guard.as_ref(), locus, body));
        }
        Predicate::Loads { .. } => {
            if let Locus::Embedded(kind) = locus {
                messages.push(format!(
                    "`when` guard `loads` reads the member's load moment, and a member of \
                     embedded kind `{kind}` loads with its host rather than at a moment of \
                     its own, so the guard would decide nothing; guard the host's kind instead"
                ));
            }
        }
        _ => messages.push(
            "`when` guard must be `enum`, `type` or `loads`; other guard predicates are \
             inadmissible"
                .to_string(),
        ),
    }

    // A guard over a top-level field (no `[*]`) locates the member itself, so its body
    // binds where a top-level clause does — as does a `loads` guard, which reads the
    // member's own registration; an each-grain guard's body binds at the element, the
    // fields-only projection.
    let body_binding = match (guard.as_ref(), guard.target().and_then(addressing)) {
        (Predicate::Loads { .. }, _) => Binding::Member(locus),
        (_, Some(path)) if path.split_element().is_none() => Binding::Member(locus),
        _ => Binding::Element,
    };

    // Body clauses bind at the *element* the guard locates, which is three refusals.
    // They must not nest another `when`; they must not range over the selection, which
    // has no element to range over — evaluating one under the guard would narrow a
    // selection by a field value, and narrowing is an each-grain clause over a
    // selection, never a second selector; and they must not read a feature the element
    // projection carries none of ([`bodyless`] at [`Binding::Element`]). Each refusal
    // stands alone rather than recursing: one clause, one message naming what is wrong
    // with it.
    for clause in body {
        if matches!(clause.predicate, Predicate::When { .. }) {
            messages.push("`when` guard body cannot nest another `when` clause".to_string());
        } else if clause.predicate.ranges_over_selection() {
            messages.push(format!(
                "`{}` ranges over the selection, so it binds to a selection's top-level \
                 clauses, never a `when` guard's body: the body binds at the element the \
                 guard locates, and narrowing a selection by a field value is an \
                 each-grain clause over that selection, never a second selector",
                clause.predicate.key()
            ));
        } else if let Some(message) = bodyless(&clause.predicate, body_binding) {
            messages.push(message);
        } else {
            messages.extend(inadmissibilities(&clause.predicate, locus, body));
        }
    }

    messages
}

/// The refusal when the clause's `field` falls outside the declared addressing subset,
/// else `None`.
///
/// The subset — name segments and `[*]` — is what keeps the RFC 9535 engine underneath
/// hidden mechanics rather than an author-facing pattern language, and a bound that is
/// not enforced is not a bound: a filter or a slice fails the contract here rather than
/// quietly evaluating.
///
/// A **presence** clause carries the one extra rule: its path must end in a name segment,
/// because presence is asked of a *key*. `required("plugins[*]")` names elements, so
/// there is no key to be absent and the clause could never fire.
fn unaddressable(predicate: &Predicate) -> Option<String> {
    let field = addressed_field(predicate)?;
    let path = match crate::address::FieldPath::parse(field) {
        Ok(path) => path,
        Err(refusal) => return Some(refusal),
    };
    if matches!(predicate, Predicate::Required { .. }) && path.split_leaf().is_none() {
        return Some(format!(
            "`required` clause on field `{field}` addresses an array's elements rather \
             than a key, so no key of it can be absent; a presence clause's path ends in \
             a name segment (`plugins[*].source`)"
        ));
    }
    None
}

/// The `field` this predicate addresses by an [`crate::address::FieldPath`] — the
/// per-member value predicates, the ones whose `field` is a path rather than a bare key.
///
/// `forbidden-keys` and `must-define` name *keys*, not paths, and the set predicates'
/// `field` is read by their own judges over a selection, so none of them lands here.
///
/// The match names every arm rather than defaulting: a bound that is not enforced is not
/// a bound, and a wildcard would admit the next field-carrying predicate with an
/// unaddressable path instead of asking its author this question at compile time.
fn addressed_field(predicate: &Predicate) -> Option<&str> {
    match predicate {
        Predicate::Required { field }
        | Predicate::Optional { field }
        | Predicate::Type { field, .. }
        | Predicate::MinLen { field, .. }
        | Predicate::MaxLen { field, .. }
        | Predicate::Range { field, .. }
        | Predicate::Enum { field, .. }
        | Predicate::Deny { field, .. }
        | Predicate::AllowedChars { field, .. }
        | Predicate::Shape { field, .. }
        | Predicate::GlobValid { field } => Some(field),
        // A key or a body marker, not a path — there is nothing for the addressing
        // subset to range over.
        Predicate::ForbiddenKeys { .. }
        | Predicate::MustDefine { .. }
        | Predicate::ClosedKeys
        | Predicate::Extent { .. }
        | Predicate::RequireSections { .. }
        | Predicate::SectionContains { .. }
        | Predicate::NameMatchesDir
        | Predicate::UniqueName
        | Predicate::Unshadowed
        | Predicate::DependencyExists
        // The set predicates' `field` is read by their own judges over a resolved
        // selection, never parsed as a member-local path.
        | Predicate::Count { .. }
        | Predicate::Unique { .. }
        | Predicate::Listing { .. }
        | Predicate::Membership { .. }
        | Predicate::Degree { .. }
        | Predicate::ReachedFrom { .. }
        | Predicate::Kind { .. }
        | Predicate::MentionReachable { .. }
        | Predicate::TriggerAgrees { .. }
        | Predicate::Reachable
        | Predicate::Fresh
        | Predicate::LocusDeclared
        | Predicate::EngineMatches
        | Predicate::Resolves
        | Predicate::ImportBacked
        | Predicate::FormatPlacesEdges
        // Guard and body carry no field to address.
        | Predicate::Loads { .. }
        | Predicate::When { .. } => None,
    }
}

/// What a clause binds to — the projection whose features its judge reads, and the axis
/// [`bodyless`] fences on. Two of the three carry less than a document.
#[derive(Clone, Copy)]
enum Binding<'a> {
    /// A member of the selection at `locus`: its own document at [`Locus::Document`], a
    /// leaf of its host's declared surface at [`Locus::Embedded`].
    Member(&'a Locus),
    /// One element inside a member's declared surface, located by an each-grain `when`
    /// guard (one whose path carries a `[*]`) — the fields-only projection
    /// [`scoped_element_features`] builds. A guard over a top-level field locates the
    /// member itself, so its body binds as [`Binding::Member`].
    Element,
}

/// A feature a member-grain judge reads off the thing its clause binds to — the one axis
/// [`bodyless`] fences on, so a binding carrying none of it refuses the clause instead of
/// deciding over the zero.
enum Feature {
    /// The body's extracted headings (`require-sections`).
    Headings,
    /// The body's extracted sections (`section-contains`).
    Sections,
    /// The directory the member's document sits in (`name-matches-dir`).
    SourceDir,
    /// The extent `emit` rendered for this member (`extent` at the each grain).
    RenderedExtent,
    /// The edge placements `emit` observed in the rendered value (`format-places-edges`).
    EdgePlacements,
}

impl Feature {
    /// The feature as a refusal names it to the author.
    fn name(&self) -> &'static str {
        match self {
            Feature::Headings => "the body's headings",
            Feature::Sections => "the body's sections",
            Feature::SourceDir => "the member's source directory",
            Feature::RenderedExtent => "the member's rendered extent",
            Feature::EdgePlacements => "the edge placements `emit` observed",
        }
    }

    /// Whether the feature is derived from a member's **own document** — its body text or
    /// its place on disk — as against the render-side features `emit` captures and the
    /// lock carries back.
    ///
    /// The distinction is what separates the two short bindings: an embedded member has no
    /// document but does carry its rendered span and placed edges
    /// (`crate::compose::embedded_member_features`), while a `when` guard's element
    /// carries neither.
    fn document_derived(&self) -> bool {
        match self {
            Feature::Headings | Feature::Sections | Feature::SourceDir => true,
            Feature::RenderedExtent | Feature::EdgePlacements => false,
        }
    }
}

/// The [`Feature`] `predicate`'s judge reads off the member in hand, or `None` for the
/// predicates that read only its fields, its identity, or the selection around it.
///
/// The match names every arm rather than defaulting: the next predicate to read a
/// document- or render-derived feature answers the fencing question at compile time
/// instead of shipping a green over a zero.
///
/// The line is the feature read, not the predicate's family: `must-define` looks the part
/// but resolves as field presence, which any projection's fields answer, and `unique-name`
/// reads the member's identity against its peers — both stay decidable and unfenced.
fn feature_read(predicate: &Predicate) -> Option<Feature> {
    match predicate {
        Predicate::RequireSections { .. } => Some(Feature::Headings),
        Predicate::SectionContains { .. } => Some(Feature::Sections),
        Predicate::NameMatchesDir => Some(Feature::SourceDir),
        Predicate::FormatPlacesEdges => Some(Feature::EdgePlacements),
        // Only the each grain reads this member's own span; the whole-grain form sums the
        // selection and is judged by [`judge`], which no binding here stands in for.
        Predicate::Extent { whole: false, .. } => Some(Feature::RenderedExtent),
        Predicate::Extent { whole: true, .. }
        | Predicate::Required { .. }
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
        | Predicate::MustDefine { .. }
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
        | Predicate::Reachable
        | Predicate::Fresh
        | Predicate::LocusDeclared
        | Predicate::EngineMatches
        | Predicate::Resolves
        | Predicate::ImportBacked
        | Predicate::Loads { .. }
        | Predicate::When { .. } => None,
    }
}

/// The fence message when `predicate` reads a feature `binding` carries none of, else
/// `None`.
///
/// A predicate ranging over a feature its binding zeroes returns the same answer over
/// every thing it is bound to: `section-contains` finds no section to indict,
/// `require-sections` misses every named heading, `name-matches-dir` has no directory to
/// compare, `format-places-edges` no format, `extent` no span. Deciding nothing — as a
/// standing green, a blanket cascade, or [`Outcome::Indeterminate`] — they are
/// inadmissible where they are bound, rather than degrading to a check that never ran.
///
/// Two bindings carry less than a document, and the split is [`Feature::document_derived`]:
/// an embedded member is lifted off its host's declared surface and keeps its rendered
/// span and placed edges, so only the document-derived three are fenced there; a `when`
/// guard's element is that element's fields and nothing more, so all five are.
fn bodyless(predicate: &Predicate, binding: Binding<'_>) -> Option<String> {
    let feature = feature_read(predicate)?;
    let projection = match binding {
        Binding::Member(Locus::Embedded(kind)) if feature.document_derived() => format!(
            "which no member of embedded kind `{kind}` has: an embedded member is read \
             off its host's declared surface, never a document of its own, so the clause \
             decides the same thing over every member"
        ),
        Binding::Element => "which a `when` guard's element does not carry: the body \
             binds at the one element the guard locates, a projection of that element's \
             own fields and nothing else, so the clause decides over the zero rather than \
             over the member. Bind it to the kind's `expect`, where the member's document \
             is in scope"
            .to_string(),
        // A member no format rendered is one member's undecidable, not a kind-wide
        // fence: an embedded member's `extent` and `format-places-edges` read the span
        // and placements its `nested_member` row carries.
        Binding::Member(Locus::Document | Locus::Embedded(_) | Locus::Root) => return None,
    };
    Some(format!(
        "`{}` ranges over {}, {projection}",
        predicate.key(),
        feature.name()
    ))
}

/// The fence message when no judge decides `predicate`, else `None`.
///
/// A predicate with no judge cannot decide its clause, and a clause that decides
/// nothing must fail admissibility rather than degrade to a working no-op.
fn judgeless(predicate: &Predicate) -> Option<String> {
    match predicate {
        Predicate::DependencyExists => Some(
            "`dependency-exists` is held back: it names no decidable reference \
             syntax or extractor, so it is inadmissible as a clause"
                .to_string(),
        ),
        Predicate::Loads { .. } => Some(
            "`loads` reads the member's load moment and is a `when` guard form only: \
             as a clause of its own it would decide nothing, so guard a body with it \
             (`when(loads(\"on-demand\"), [...])`)"
                .to_string(),
        ),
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
        | Predicate::Reachable
        | Predicate::Fresh
        | Predicate::LocusDeclared
        | Predicate::EngineMatches
        | Predicate::Resolves
        | Predicate::ImportBacked
        | Predicate::FormatPlacesEdges
        | Predicate::When { .. } => None,
    }
}

/// The clause's vacuity violations — a predicate that can never decide anything over
/// *any* selection, at any locus: an empty `enum` admits nothing and an inverted bound
/// excludes everything, whatever the clause binds to. The locus-dependent half of
/// vacuity is [`bodyless`]'s.
///
/// `siblings` is the clause's own clause set, which one predicate's vacuity is a fact
/// about: `closed-keys` reads its allow-list there, so a contract declaring no key at all
/// spells "every key is undeclared" rather than a closed schema.
fn vacuities(predicate: &Predicate, siblings: &[Clause]) -> Vec<String> {
    match predicate {
        // `closed-keys` declares the kind's own key set exhaustive; over no declared key
        // that is not a closed schema but a clause indicting every member's every key —
        // the empty-`forbidden-keys` refusal's mirror image, and as surely unmeant.
        Predicate::ClosedKeys if contract::declared_keys(siblings).is_empty() => {
            vec![
                "`closed-keys` clause declares the key set exhaustive on a contract that \
                 declares no `required` or `optional` key, so every key of every member \
                 would be undeclared"
                    .to_string(),
            ]
        }
        Predicate::ClosedKeys => Vec::new(),
        Predicate::Enum { field, values } if values.is_empty() => {
            vec![format!("`enum` clause on field `{field}` lists no values")]
        }
        Predicate::Enum { .. } => Vec::new(),
        Predicate::Deny { field, values } if values.is_empty() => {
            vec![format!("`deny` clause on field `{field}` lists no values")]
        }
        Predicate::Deny { .. } => Vec::new(),
        Predicate::ForbiddenKeys { keys } if keys.is_empty() => {
            vec!["`forbidden-keys` clause lists no keys".to_string()]
        }
        Predicate::ForbiddenKeys { .. } => Vec::new(),
        // A `type` clause over no kinds admits no value at all — every field the
        // lattice can carry fails it — so it is vacuous in the same way an inverted
        // `range` bound is, and the author cannot have meant it.
        Predicate::Type { field, kinds } if kinds.is_empty() => {
            vec![format!("`type` clause on field `{field}` lists no kinds")]
        }
        Predicate::Type { .. } => Vec::new(),
        Predicate::RequireSections { sections } if sections.is_empty() => {
            vec!["`require-sections` clause lists no sections".to_string()]
        }
        Predicate::RequireSections { .. } => Vec::new(),
        // An empty `section-contains` marker is a substring of every body, so the
        // clause can never fire — vacuous, and inadmissible like an empty-list
        // clause. An empty *heading* prefix is not vacuous (it governs every
        // section, a meaningful "every section carries the marker"), so it stands.
        Predicate::SectionContains { heading, marker } if marker.is_empty() => {
            vec![format!(
                "`section-contains` clause on heading `{heading}` names an empty marker"
            )]
        }
        Predicate::SectionContains { .. } => Vec::new(),
        // An inverted bound (`min > max`) admits no value at all — a vacuous
        // clause the author cannot have meant, so the contract carrying it fails
        // admissibility.
        Predicate::Range { field, min, max } if min > max => {
            vec![format!(
                "`range` clause on field `{field}` has min {min} greater than max {max}"
            )]
        }
        Predicate::Range { .. } => Vec::new(),
        // The node-set `count` bound is the same "reject min>max" rule as `range`,
        // over the satisfier-set's cardinality rather than a field's value.
        Predicate::Count { min, max } if min > max => {
            vec![format!(
                "`count` clause has min {min} greater than max {max}"
            )]
        }
        Predicate::Count { .. } => Vec::new(),
        // An empty `target` names no requirement to draw the allowed set from — a
        // membership clause that can never resolve its source set.
        Predicate::Membership { field, target } if target.is_empty() => {
            vec![format!(
                "`membership` clause on field `{field}` names an empty target requirement"
            )]
        }
        Predicate::Membership { .. } => Vec::new(),
        // A listing over no field lists no text, and a zero entry cap counts none of it:
        // either way every selection sums to zero and the budget can never be broken.
        Predicate::Listing { fields, entry, .. } => {
            let mut messages = Vec::new();
            if fields.is_empty() {
                messages.push("`listing` clause names no listed field".to_string());
            }
            if *entry == 0 {
                messages.push("`listing` clause caps each entry at 0 characters".to_string());
            }
            messages
        }
        // `degree` with neither direction bounded constrains nothing — vacuous, like
        // an empty-list predicate. A bounded direction whose own `min > max` is
        // likewise vacuous in that direction, the same inverted-bound rule as
        // `range`/`count`. A declared filter naming no field is the third vacuity: it
        // selects the union of nothing, so every member's degree is zero whatever the
        // graph says — the same shape as a directionless bound, one clause-level
        // argument that decides nothing.
        Predicate::Degree {
            incoming,
            outgoing,
            fields,
        } => {
            let mut messages = Vec::new();
            if incoming.is_none() && outgoing.is_none() {
                messages.push("`degree` clause carries no incoming or outgoing bound".to_string());
            }
            if fields.as_ref().is_some_and(Vec::is_empty) {
                messages.push("`degree` clause's field filter names no field".to_string());
            }
            for (label, bound) in [("incoming", incoming), ("outgoing", outgoing)] {
                if let Some(EdgeBound {
                    min: Some(min),
                    max: Some(max),
                }) = bound
                    && min > max
                {
                    messages.push(format!(
                        "`degree` clause's {label} bound has min {min} greater than max {max}"
                    ));
                }
            }
            messages
        }
        // `reached-from`'s two clause-level arguments, each by a standing precedent. An
        // empty `roots` names no requirement to root the closure from — `membership`'s
        // empty-target rule verbatim, since the two name their source set the same way.
        // A declared via set naming no field follows no arc, so the closure is the root
        // set alone and every non-root member fires: the false-positive shape a
        // directionless `degree` is already refused for.
        Predicate::ReachedFrom { roots, via } => {
            let mut messages = Vec::new();
            if roots.is_empty() {
                messages.push("`reached-from` clause names an empty roots requirement".to_string());
            }
            if via.as_ref().is_some_and(Vec::is_empty) {
                messages.push("`reached-from` clause's via set names no field".to_string());
            }
            messages
        }
        // An empty `kind` names no kind to narrow to — vacuous, like an empty-list
        // predicate: it can never decide anything over a real satisfier.
        Predicate::Kind { kind } if kind.is_empty() => {
            vec!["`kind` clause names an empty kind".to_string()]
        }
        Predicate::Kind { .. } => Vec::new(),
        // Both arguments are *field names*, not glob sets — an empty glob set on either
        // end is member data the judge reads (and is precisely what "unscoped source" /
        // "ungated target" mean), never a property of the clause. An empty field name
        // is the clause-level vacuity: an empty gate field reads no field, so every
        // target is ungated and the clause can never fire, and an empty scope field
        // makes every source unscoped, so it fires on target gating alone and decides
        // nothing about the pair. Neither can be what the author meant.
        Predicate::MentionReachable {
            scope_field,
            gate_field,
        }
        | Predicate::TriggerAgrees {
            scope_field,
            gate_field,
        } => {
            let key = predicate.key();
            let mut messages = Vec::new();
            if scope_field.is_empty() {
                messages.push(format!("`{key}` clause names an empty scope field"));
            }
            if gate_field.is_empty() {
                messages.push(format!("`{key}` clause names an empty gate field"));
            }
            messages
        }
        Predicate::Required { .. }
        | Predicate::Optional { .. }
        | Predicate::MinLen { .. }
        | Predicate::MaxLen { .. }
        | Predicate::AllowedChars { .. }
        | Predicate::Shape { .. }
        | Predicate::Extent { .. }
        | Predicate::MustDefine { .. }
        | Predicate::NameMatchesDir
        | Predicate::UniqueName
        | Predicate::Unshadowed
        | Predicate::DependencyExists
        | Predicate::Unique { .. }
        | Predicate::GlobValid { .. }
        // An argument-free root predicate has no clause-level argument to be empty or
        // inverted: `reachable` admits whatever the graph says, `fresh` whatever the
        // lock-versus-disk read says, `locus-declared` whatever the discovery walk turns
        // up and `engine-matches` whatever stamp the lock carries, so there is nothing
        // here the author could have spelled vacuously.
        | Predicate::Reachable
        | Predicate::Fresh
        | Predicate::LocusDeclared
        | Predicate::EngineMatches
        | Predicate::Resolves
        | Predicate::ImportBacked
        | Predicate::FormatPlacesEdges
        | Predicate::Loads { .. }
        | Predicate::When { .. } => Vec::new(),
    }
}

/// A declared, decidable expression picking the set a contract binds to. Selectors are
/// atomic and do not compose: narrowing a selection is an each-grain clause over it
/// (`kind`), never a second selector, so a member outside the narrowing is a finding
/// rather than a silent exclusion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector {
    /// Every member of a kind — the universal binding.
    Kind(String),
    /// The members whose satisfies edge targets a requirement — the existential
    /// binding.
    OptIn(String),
    /// Every discovered member of every kind — the **root member's** selection, the
    /// whole governed forest. Carries no name: there is one root per harness.
    Root,
}

impl Selector {
    /// The kind or requirement name this selector picks by — the `artifact` a finding
    /// over the selection names.
    #[must_use]
    fn label(&self) -> &str {
        match self {
            Selector::Kind(kind) => kind,
            Selector::OptIn(requirement) => requirement,
            Selector::Root => crate::contract::ROOT_OWNER,
        }
    }

    /// The selection as a finding's subject, e.g. ``kind `skill` `` — `pub` so
    /// [`crate::graph::degree`]'s findings name their selection in the identical words
    /// the other set predicates' do.
    #[must_use]
    pub fn noun(&self) -> String {
        match self {
            Selector::Kind(kind) => format!("kind `{kind}`"),
            Selector::OptIn(requirement) => format!("requirement `{requirement}`"),
            Selector::Root => "the root member".to_string(),
        }
    }
}

/// The set a contract binds to: the [`Selector`] that picked it, the members it
/// resolved to (each tagged with its own kind), and the clauses bound to it.
///
/// One algebra judges every selection — the quantifier is the clause's *grain*, never
/// the selector's, so there is no universal/existential machinery to keep in step.
pub struct Selection<'a> {
    /// The declared expression that picked the members.
    pub selector: Selector,
    /// The clauses bound to this selection, in declaration order.
    pub clauses: Vec<Clause>,
    /// The selected members, each tagged with its own kind label.
    pub members: Vec<(&'a str, &'a Features)>,
}

impl Selection<'_> {
    /// Every selected member's `field` value that is a scalar — the whole-value
    /// projection [`duplicates`] decides over. A member missing the field carries no
    /// value, so it contributes none, and neither does a container: a list has no whole
    /// value to collide on, and `unique` is no per-element reading — that grain is
    /// [`Selection::elements`], `membership`'s alone. A container's non-contribution is
    /// not a pass: [`duplicates`] refuses the member on its own pass over the selection.
    fn values<'f>(&'f self, field: &str) -> impl Iterator<Item = (&'f str, String)> {
        self.members.iter().filter_map(move |(_, features)| {
            let value = features.field(field)?;
            Some((features.id.as_str(), value.as_scalar()?.to_string()))
        })
    }

    /// Every selected member's `field` read **per element** — a scalar contributes its
    /// own text, a list one entry per element — the projection [`out_of_set`] decides
    /// over on both sides, the allowed set it derives and the values it checks alike.
    /// A member missing the field contributes none, and so does a map: no predicate
    /// reads a map's contents ([`FeatureValue::Map`] carries none).
    ///
    /// The grain is the clause's, not the feature's, which is why this sits beside
    /// [`Selection::values`] rather than replacing it: `membership` reads a plural
    /// feature element-wise and `unique` does not.
    fn elements<'f>(&'f self, field: &str) -> impl Iterator<Item = (&'f str, String)> {
        self.members.iter().flat_map(move |(_, features)| {
            let id = features.id.as_str();
            let elements = match features.field(field) {
                Some(FeatureValue::Scalar { text, .. }) => vec![text],
                Some(FeatureValue::List(items)) => items,
                Some(FeatureValue::Map) | None => Vec::new(),
            };
            elements.into_iter().map(move |element| (id, element))
        })
    }
}

/// The **root member's** own clause carrying `predicate`, or `None` where no root
/// selection declares one — the opt-in test every judge bound to the root's selection
/// consults before it does any work, so a corpus binding no such clause pays for
/// nothing.
///
/// Yields the clause rather than a bool because a finding reads three channels off it —
/// the author's declared `severity`, the `label` it reports under, and the `guidance`
/// the gate teaches through at the moment of failure.
///
/// Read **after** the dial's pass over this same `selections` list ([`crate::gate`]), so
/// a dialed severity is the one the finding carries. Matched on the predicate by value:
/// the root vocabulary is argument-free (`reachable`, `fresh`, `locus-declared`,
/// `engine-matches`), so a
/// predicate value is its own address here and no caller re-spells which selection a
/// root clause rides.
#[must_use]
pub fn root_clause<'a>(
    selections: &'a [Selection<'_>],
    predicate: &Predicate,
) -> Option<&'a Clause> {
    selections
        .iter()
        .find(|selection| selection.selector == Selector::Root)
        .and_then(|selection| {
            selection
                .clauses
                .iter()
                .find(|clause| clause.predicate == *predicate)
        })
}

/// Judge every clause bound to each selection, at the **selection grain** — the one
/// algebra behind `count`/`unique`/`membership` (whole) and `kind` (each), whichever
/// selector picked the set. Each finding carries its clause's own declared severity and
/// names the selection it indicts.
///
/// `selections` is the whole declared set rather than one, because `membership` draws
/// its allowed values from a *second* selection — shaping that set is the target's own
/// job, never re-derived here.
///
/// Two grains are judged elsewhere off the same clause set: `degree` by
/// [`crate::graph::degree`], which needs the reference graph the members do not carry,
/// and the member-grain predicates by [`validate`], which reads one member's
/// [`Features`].
///
/// `is_kind(kind, narrowed)` answers whether a member of `kind` is a member of
/// `narrowed` — the kind itself or one of its subkinds — the one fact about kinds the
/// `kind` narrowing needs and the selections do not carry.
#[must_use]
pub fn judge(selections: &[Selection], is_kind: &dyn Fn(&str, &str) -> bool) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for selection in selections {
        for clause in &selection.clauses {
            match &clause.predicate {
                Predicate::Count { min, max } => {
                    diagnostics.extend(out_of_band(selection, clause, *min, *max));
                }
                Predicate::Unique { field } => {
                    diagnostics.extend(duplicates(selection, clause, field));
                }
                Predicate::Membership { field, target } => {
                    diagnostics.extend(out_of_set(selections, selection, clause, field, target));
                }
                Predicate::Kind { kind } => {
                    diagnostics.extend(wrong_kind(selection, clause, kind, is_kind));
                }
                Predicate::Extent {
                    unit,
                    max,
                    whole: true,
                } => {
                    diagnostics.extend(over_budget(selection, clause, *unit, *max));
                }
                Predicate::Listing {
                    fields,
                    entry,
                    max,
                    withheld_by,
                    kinds,
                } => {
                    let counted = |kind: &str| {
                        kinds.is_empty() || kinds.iter().any(|listed| is_kind(kind, listed))
                    };
                    diagnostics.extend(over_listing(
                        selection,
                        clause,
                        Listed {
                            fields,
                            entry: *entry,
                            max: *max,
                            withheld_by: withheld_by.as_deref(),
                            counted: &counted,
                        },
                    ));
                }
                // `degree` and `reached-from` bind to a selection too, but their
                // judges need the graph.
                // Every other predicate binds to a member, not a set — [`judge_members`]
                // is their pass over the same selections.
                Predicate::Required { .. }
                | Predicate::Optional { .. }
                | Predicate::Type { .. }
                | Predicate::MinLen { .. }
                | Predicate::MaxLen { .. }
                | Predicate::Range { .. }
                | Predicate::Enum { .. }
                | Predicate::Deny { .. }
                | Predicate::ForbiddenKeys { .. }
                | Predicate::AllowedChars { .. }
                | Predicate::Shape { .. }
                | Predicate::GlobValid { .. }
                | Predicate::ClosedKeys
                | Predicate::Extent { whole: false, .. }
                | Predicate::RequireSections { .. }
                | Predicate::MustDefine { .. }
                | Predicate::SectionContains { .. }
                | Predicate::NameMatchesDir
                | Predicate::UniqueName
                | Predicate::Unshadowed
                | Predicate::DependencyExists
                | Predicate::Degree { .. }
                | Predicate::ReachedFrom { .. }
                | Predicate::MentionReachable { .. }
                | Predicate::TriggerAgrees { .. }
                | Predicate::Reachable
                | Predicate::Fresh
                | Predicate::LocusDeclared
                | Predicate::EngineMatches
                | Predicate::Resolves
                | Predicate::ImportBacked
                | Predicate::FormatPlacesEdges
                | Predicate::Loads { .. }
                | Predicate::When { .. } => {}
            }
        }
    }
    diagnostics
}

/// Judge every clause bound to an **opt-in** selection at the **member grain** — the
/// other half of [`judge`]'s split, over the same selections.
///
/// The quantifier is the clause's grain, never the selector's (`contract.md`,
/// "selection"), so a `required` means the same bound by kind or by opt-in. A kind's
/// member-grain clauses already reach [`validate`] off the identical contract; a
/// requirement's own clauses reach no other judge, so this pass is scoped to
/// [`Selector::OptIn`] — judging a by-kind selection here would double-report every
/// kind clause. The exception is a kind's peer clauses
/// ([`Predicate::decides_over_peers`]), which its dispatcher withholds from [`validate`]:
/// they decide over the kind's whole selection, its subkinds' members included.
///
/// The selection's own clauses are the contract in scope: `closed-keys` reads its
/// allow-list off the sibling `required`/`optional` clauses the same requirement
/// declares, so a requirement closing its satisfiers closes them to exactly what it
/// declares. Findings name the member, at the clause's own address — the
/// `requirement.<name>.…` label [`crate::roster::selections`] stamps.
///
/// `defaults` is each member kind's [`FieldDefaults`], keyed by the kind label a selection
/// tags its members with, so a guard reads a satisfier as [`validate_as_read`] reads it
/// under its own kind's contract. A kind absent from the map defaults nothing.
///
/// `diverging` carries, per selector, the clauses a selection's members whose own
/// enforcement mode reads the dial the other way from the selection's are judged by
/// instead; their peers are still the whole selection.
#[must_use]
pub fn judge_members(
    selections: &[Selection],
    diverging: &[DivergingMembers],
    defaults: &BTreeMap<String, FieldDefaults>,
    moments: &BTreeMap<String, LoadMoments>,
) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for selection in selections {
        let member_grain = |clauses: &[Clause]| {
            let clauses = match selection.selector {
                Selector::OptIn(_) => clauses.to_vec(),
                Selector::Kind(_) => split_peer_clauses(clauses.to_vec()).1,
                Selector::Root => return None,
            };
            Some(Contract {
                name: selection.selector.label().to_string(),
                clauses,
                guidance: None,
            })
        };
        let Some(contract) = member_grain(&selection.clauses) else {
            continue;
        };
        let split = diverging
            .iter()
            .find(|split| split.selector == selection.selector)
            .and_then(|split| Some((member_grain(&split.clauses)?, &split.members)));
        let peers: Vec<&Features> = selection
            .members
            .iter()
            .map(|(_, features)| *features)
            .collect();
        for (kind, features) in &selection.members {
            let read = AsRead {
                defaults: defaults.get(*kind).unwrap_or(&AUTHORED),
                moment: moments
                    .get(*kind)
                    .and_then(|moments| moments.get(&features.id))
                    .copied(),
            };
            let judged_by = match &split {
                Some((own, members))
                    if members.contains(&crate::member_address::address_of(kind, &features.id)) =>
                {
                    own
                }
                _ => &contract,
            };
            diagnostics.extend(member_findings(judged_by, features, &peers, read));
        }
    }
    diagnostics
}

/// A repository file an import reaches that no kind claims, as the root's each-grain
/// clauses judge it: its path, its size, and the moment its importers load it.
#[derive(Debug, Clone)]
pub struct UnclaimedFile {
    /// The file's path relative to the harness root, the finding's subject.
    pub path: String,
    /// The file's contents, measured as a projection is.
    pub body: String,
    /// When the file loads, off its importers; `None` where none carries a moment.
    pub moment: Option<LoadMoment>,
}

/// Judge the root contract's member-grain clauses — each-grain `extent`, bare or under a
/// `loads` guard — over every import target no kind claims. The root's selection grain is
/// [`judge`]'s; these files are no kind's members, so the root is the one binding that
/// reaches them.
#[must_use]
pub fn judge_unclaimed_files(selections: &[Selection], files: &[UnclaimedFile]) -> Vec<Diagnostic> {
    let Some(root) = selections
        .iter()
        .find(|selection| selection.selector == Selector::Root)
    else {
        return Vec::new();
    };
    let contract = Contract {
        name: root.selector.label().to_string(),
        clauses: root
            .clauses
            .iter()
            .filter(|clause| !clause.predicate.ranges_over_selection())
            .cloned()
            .collect(),
        guidance: None,
    };
    if contract.clauses.is_empty() {
        return Vec::new();
    }
    files
        .iter()
        .flat_map(|file| {
            let features = Features {
                id: file.path.clone(),
                fields: BTreeMap::new(),
                body_lines: 0,
                rendered_lines: Some(crate::extract::body_line_count(&file.body)),
                rendered_chars: Some(file.body.chars().count()),
                headings: Vec::new(),
                sections: Vec::new(),
                source_dir: None,
                directives: Vec::new(),
                fenced_blocks: Vec::new(),
                nested_members: Vec::new(),
                satisfies: Vec::new(),
                edge_placements: None,
            };
            let read = AsRead {
                defaults: &AUTHORED,
                moment: file.moment,
            };
            member_findings(&contract, &features, &[], read)
        })
        .collect()
}

/// The members of one selection whose own enforcement mode falls on the other side of
/// `block` from the selection's, with the selection's clauses dialed at theirs — what
/// [`judge_members`] judges those members by.
#[derive(Debug, Clone)]
pub struct DivergingMembers {
    /// The selection the members belong to.
    pub selector: Selector,
    /// The selection's clauses, dialed at the members' own mode.
    pub clauses: Vec<Clause>,
    /// The diverging members' whole addresses.
    pub members: BTreeSet<String>,
}

/// Partition a kind's clauses into the ones its dispatcher judges over its own slice
/// and the **peer clauses** ([`Predicate::decides_over_peers`]) [`judge_members`] judges
/// over the kind's whole by-kind selection — `(slice, peers)`.
///
/// A peer clause nested in a `when` body decides over the same population as a
/// top-level one, so the `when` splits with it: each side keeps the guard over its own
/// share of the body, and a side whose share is empty carries no `when` at all. A body
/// clause is never itself a `when`, so one level is the whole split.
#[must_use]
pub fn split_peer_clauses(clauses: Vec<Clause>) -> (Vec<Clause>, Vec<Clause>) {
    let mut slice = Vec::new();
    let mut peers = Vec::new();
    for clause in clauses {
        match &clause.predicate {
            predicate if predicate.decides_over_peers() => peers.push(clause),
            Predicate::When { guard, body } => {
                let (peer_body, slice_body): (Vec<Clause>, Vec<Clause>) = body
                    .iter()
                    .cloned()
                    .partition(|inner| inner.predicate.decides_over_peers());
                let guarded = |body: Vec<Clause>| Clause {
                    predicate: Predicate::When {
                        guard: guard.clone(),
                        body,
                    },
                    ..clause.clone()
                };
                if !peer_body.is_empty() {
                    peers.push(guarded(peer_body));
                }
                if !slice_body.is_empty() {
                    slice.push(guarded(slice_body));
                }
            }
            _ => slice.push(clause),
        }
    }
    (slice, peers)
}

/// The whole-grain `count` finding when the selection's cardinality falls outside the
/// declared bound — naming the selection, the members, and the `[min, max]` it missed.
fn out_of_band(
    selection: &Selection,
    clause: &Clause,
    min: usize,
    max: usize,
) -> Option<Diagnostic> {
    if (min..=max).contains(&selection.members.len()) {
        return None;
    }
    let listed = if selection.members.is_empty() {
        String::new()
    } else {
        format!(
            " ({})",
            selection
                .members
                .iter()
                .map(|(_, features)| features.id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
    };
    Some(finding(
        selection,
        clause,
        format!(
            "{} selects {} member(s){listed}, outside its declared count bound [{min}, {max}]",
            selection.selector.noun(),
            selection.members.len(),
        ),
    ))
}

/// The whole-grain `extent` finding when the selection's **summed** rendered extent
/// exceeds the budget — the ambient-context ceiling ("everything always-on under N
/// lines") that falls out of the grain axis. Each member contributes its own rendered
/// extent in the declared unit; the finding names the selection, the total, and the bound.
fn over_budget(
    selection: &Selection,
    clause: &Clause,
    unit: ExtentUnit,
    max: usize,
) -> Option<Diagnostic> {
    // A member no format rendered (`None`) carries no rendered projection, so it is not
    // part of the population a rendered budget sums — dropped here the way `unique`/
    // `membership` skip a member missing the field, never read as a zero that pads the sum.
    let total: usize = selection
        .members
        .iter()
        .filter_map(|(_, features)| match unit {
            ExtentUnit::Lines => features.rendered_lines,
            ExtentUnit::Characters => features.rendered_chars,
        })
        .sum();
    if total <= max {
        return None;
    }
    Some(finding(
        selection,
        clause,
        format!(
            "{} has a summed rendered extent of {total} {} (max {max})",
            selection.selector.noun(),
            unit.name(),
        ),
    ))
}

/// One `listing` clause's arguments, its `kinds` resolved to the membership test
/// [`over_listing`] filters the selection by.
struct Listed<'a> {
    fields: &'a [String],
    entry: usize,
    max: usize,
    withheld_by: Option<&'a str>,
    counted: &'a dyn Fn(&str) -> bool,
}

/// The whole-grain `listing` finding when the text the selection lists sums past `max`
/// characters. A member's entry is its `fields` values in order, each scalar counted in
/// characters and the entry cut at `entry`; a member whose `withheld_by` field is
/// boolean `true`, or whose kind is not `counted`, is not listed. A non-scalar value
/// lists no text, as an absent one.
fn over_listing(selection: &Selection, clause: &Clause, listed: Listed) -> Option<Diagnostic> {
    let Listed {
        fields,
        entry,
        max,
        withheld_by,
        counted,
    } = listed;
    let entries: Vec<usize> = selection
        .members
        .iter()
        .filter(|(kind, _)| counted(kind))
        .filter_map(|(_, features)| listing_entry(features, fields, entry, withheld_by))
        .collect();
    let total: usize = entries.iter().sum();
    if total <= max {
        return None;
    }
    Some(finding(
        selection,
        clause,
        format!(
            "{} lists {total} characters of {} across {} listed member(s) (max {max}, each entry cut at {entry})",
            selection.selector.noun(),
            fields
                .iter()
                .map(|field| format!("`{field}`"))
                .collect::<Vec<_>>()
                .join(" + "),
            entries.len(),
        ),
    ))
}

/// The characters one member's listing entry costs: its `fields` values in order, each
/// scalar counted in characters, the sum cut at `entry`. [`None`] when the member's
/// `withheld_by` field is boolean `true`, so it is not listed at all.
pub(crate) fn listing_entry(
    features: &Features,
    fields: &[String],
    entry: usize,
    withheld_by: Option<&str>,
) -> Option<usize> {
    let withheld = withheld_by.is_some_and(|marker| {
        matches!(
            features.field(marker),
            Some(FeatureValue::Scalar { kind: ValueType::Boolean, text }) if text == "true"
        )
    });
    if withheld {
        return None;
    }
    let length: usize = fields
        .iter()
        .filter_map(|field| features.field(field))
        .filter_map(|value| value.as_scalar().map(|text| text.chars().count()))
        .sum();
    Some(length.min(entry))
}

/// The whole-grain `unique` findings for one declared `field` — one per value two or
/// more members share. A member missing the field carries no value to collide on, so it
/// is silently skipped: a missing field is no collision. Values are grouped in a
/// [`std::collections::BTreeMap`] so the finding set is stable across runs.
///
/// A member carrying a **non-scalar** value is refused rather than skipped: a container
/// has no whole value to collide on, and `unique` over one is not defined, so each
/// carrying member draws its own finding naming the member, the field and the value's
/// kind. The judge never passes over a shape it cannot decide (invariant 6) and never
/// picks a reading for the author — an author who means a
/// scalar narrows with a `type` clause. [`FeatureValue::Map`] is refused alongside
/// [`FeatureValue::List`]: it projects no contents any predicate reads, so it carries no
/// candidate reading either, and a list-only arm would leave the sibling shape passing
/// silently.
fn duplicates(selection: &Selection, clause: &Clause, field: &str) -> Vec<Diagnostic> {
    let mut diagnostics: Vec<Diagnostic> = selection
        .members
        .iter()
        .filter_map(|(_, features)| {
            let value = features.field(field)?;
            if value.as_scalar().is_some() {
                return None;
            }
            Some(finding(
                selection,
                clause,
                format!(
                    "{} requires `{field}` unique across its selection, but `{}` declares `{field}` as a {} — `unique` over a non-scalar value is not defined; narrow the field with a `type` clause where a scalar is meant",
                    selection.selector.noun(),
                    features.id,
                    value.kind().name(),
                ),
            ))
        })
        .collect();

    let mut by_value: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (id, value) in selection.values(field) {
        by_value.entry(value).or_default().push(id);
    }
    diagnostics.extend(
        by_value
            .into_iter()
            .filter(|(_, sharers)| sharers.len() > 1)
            .map(|(value, sharers)| {
                finding(
                    selection,
                    clause,
                    format!(
                        "{} requires `{field}` unique across its selection, but {} members share `{field}` = `{value}` ({})",
                        selection.selector.noun(),
                        sharers.len(),
                        sharers.join(", ")
                    ),
                )
            }),
    );
    diagnostics
}

/// The whole-grain `membership` findings: build the allowed set from `field` over the
/// selection `target` names, then emit one finding per member value absent from it. A
/// member missing `field` carries no value to check, so it is silently skipped — a
/// missing field is no violation, the way a missing `unique` field is no collision.
///
/// Both sides read [`Selection::elements`], so a list-valued field is judged element by
/// element rather than deciding nothing: a satisfier's list flattens into the allowed
/// set, and each of a member's own elements is checked against it, one finding per
/// out-of-set element naming the member and the element it carries.
///
/// The allowed set is corpus-*derived*, so a `target` with no members — or a `target` no
/// selector declares — yields the empty set, under which every valued member is
/// genuinely a non-member.
fn out_of_set(
    selections: &[Selection],
    selection: &Selection,
    clause: &Clause,
    field: &str,
    target: &str,
) -> Vec<Diagnostic> {
    let source = Selector::OptIn(target.to_string());
    let allowed: BTreeSet<String> = selections
        .iter()
        .filter(|other| other.selector == source)
        .flat_map(|other| other.elements(field))
        .map(|(_, value)| value)
        .collect();

    selection
        .elements(field)
        .filter(|(_, value)| !allowed.contains(value))
        .map(|(id, value)| {
            finding(
                selection,
                clause,
                format!(
                    "{} requires `{field}` of each member drawn from the `{field}` feature of the members satisfying `{target}`, but `{id}` declares `{field}` value `{value}`, which is not in that set",
                    selection.selector.noun(),
                ),
            )
        })
        .collect()
}

/// The each-grain `kind` findings — one per selected member whose actual kind is neither
/// the declared one nor one of its subkinds. A member outside the narrowing is a finding, never a silent exclusion
/// from the set `count`/`unique`/`membership` range over.
///
/// A member's *actual* kind is the selection's own context, never a fact [`Features`]
/// itself carries, so this predicate is judged here rather than in [`decide`]'s
/// per-`Features` table.
fn wrong_kind(
    selection: &Selection,
    clause: &Clause,
    kind: &str,
    is_kind: &dyn Fn(&str, &str) -> bool,
) -> Vec<Diagnostic> {
    selection
        .members
        .iter()
        .filter(|(actual, _)| !is_kind(actual, kind))
        .map(|(actual, features)| {
            finding(
                selection,
                clause,
                format!(
                    "{} narrows its members to kind `{kind}`, but `{}` is kind `{actual}`",
                    selection.selector.noun(),
                    features.id,
                ),
            )
        })
        .collect()
}

/// One selection-grain finding: the clause's own declared severity, its address as the
/// rule id, the selection as the indicted artifact, and the clause's colocated guidance.
fn finding(selection: &Selection, clause: &Clause, message: String) -> Diagnostic {
    Diagnostic::from_clause(clause, selection.selector.label(), message)
}

/// Evaluate one predicate over one artifact's features, returning a message per
/// violation (empty ⇒ the clause holds — see [`Outcome`]).
fn evaluate(
    contract: &Contract,
    predicate: &Predicate,
    features: &Features,
    all: &[&Features],
    read: AsRead<'_>,
) -> Vec<Violation> {
    match decide(contract, predicate, features, all, read) {
        Outcome::Holds => Vec::new(),
        Outcome::Violated(violations) => violations,
        // Silence, for the two cases this arm has left. No clause whose *binding* zeroes
        // the feature it reads arrives here: admissibility fences that class per binding
        // ([`judgeless`], [`rootless`], [`bodyless`], [`when_restrictions`]), pinned by
        // `when_body_refuses_every_predicate_the_indeterminate_arm_answers` and
        // `when_body_refuses_the_features_an_element_lacks`. What remains is the one
        // per-member undecidable a projection owns — an embedded member no format
        // rendered, whose `extent` is honestly unknown rather than a zero read as a pass
        // — and the inadmissible run, where a blocking error already names the clause and
        // a second finding here would only double-report it.
        Outcome::Indeterminate => Vec::new(),
    }
}

/// The result of testing a predicate against features. `Indeterminate` is the
/// honest third state for a clause whose backing feature the current projection
/// does not carry — distinct from `Holds`, so the engine never *claims* to have
/// checked what it could not.
enum Outcome {
    /// The predicate is true of the features.
    Holds,
    /// The predicate is false; each entry is one violation to report.
    Violated(Vec<Violation>),
    /// The feature this predicate names is absent from the projection, so the
    /// clause cannot be decided here (no pass, no finding).
    Indeterminate,
}

/// One violation a predicate produced: the message, plus the address, severity and
/// guidance of the clause that *asserted* the predicate when that is not the clause
/// the finding is filed under.
///
/// Only a `when` body sets the three. A top-level clause's violations carry `None` and
/// pick all of it up at [`member_findings`], which is the clause in hand there; a body
/// clause's do not — the enclosing `when` is what [`member_findings`] sees, so a body
/// clause's own address, its own declared weight and its own colocated teaching have to
/// ride the violation out or be lost. Lost, they would make the body's severity inert
/// (every body violation reported at its host guard's) and its address unreachable
/// (every body violation filed under the host's label, so only the host could be
/// dialed).
struct Violation {
    /// The sentence the finding reports.
    message: String,
    /// The address to file under instead of the filing clause's, if the producer owns
    /// one of its own.
    label: Option<String>,
    /// The severity to report at instead of the filing clause's, if the producer
    /// declared one.
    severity: Option<contract::Severity>,
    /// The guidance to prefer over the filing clause's, if the producer declared one.
    guidance: Option<String>,
}

impl Violation {
    /// Lift plain messages into violations that name no clause of their own — the
    /// clause the finding is filed under supplies address, severity and guidance alike.
    fn unguided(messages: Vec<String>) -> Vec<Self> {
        messages
            .into_iter()
            .map(|message| Violation {
                message,
                label: None,
                severity: None,
                guidance: None,
            })
            .collect()
    }

    /// Attribute this violation to the body clause that asserted it, where it does not
    /// already name one: the address it reports under, the severity it reports at, and
    /// the teaching it carries, all three the body clause's.
    ///
    /// Only the outermost `when` attributes — guards do not nest, so the "already named"
    /// guard is the defensive half of a shape the vocabulary forbids.
    fn attribute_to(&mut self, body_clause: &Clause) {
        self.label.get_or_insert_with(|| body_clause.label.clone());
        self.severity.get_or_insert(body_clause.severity);
        if self.guidance.is_none() {
            self.guidance = body_clause.guidance.clone();
        }
    }
}

impl Outcome {
    /// A single-message violation.
    fn violated(message: String) -> Self {
        Outcome::Violated(Violation::unguided(vec![message]))
    }

    /// `Holds` when `ok`, else a single-message violation.
    fn check(ok: bool, message: impl FnOnce() -> String) -> Self {
        if ok {
            Outcome::Holds
        } else {
            Outcome::violated(message())
        }
    }
}

/// Whether `value` falls outside an `enum`'s declared `values` — the one membership test
/// behind both the `enum` clause's verdict and an `enum` guard's.
///
/// A non-scalar value is a member of no value set, so it fails: a `list` equals none of
/// the declared strings.
fn enum_membership_fails(values: &[String], value: &FeatureValue) -> bool {
    match value.as_scalar() {
        Some(text) => !values.iter().any(|v| v == text),
        None => true,
    }
}

/// Whether `value`'s preserved source kind falls outside a `type`'s declared `kinds` —
/// the one membership test behind both the `type` clause's verdict and a `type` guard's.
fn type_membership_fails(kinds: &BTreeSet<ValueType>, value: &FeatureValue) -> bool {
    !kinds.contains(&value.kind())
}

/// Whether a `when` guard admits the element value in hand — the gate on evaluating the
/// body there.
///
/// A guard is an `enum` or a `type` and nothing else, since [`when_restrictions`] refuses
/// every other predicate as a guard at admissibility. The refused variants are therefore
/// **spelled** rather than wildcarded: a predicate the vocabulary later admits as a guard
/// has to answer this test by hand instead of inheriting "admits nothing", which would
/// silence every body clause under it without a finding anywhere.
fn guard_admits(guard: &Predicate, value: &FeatureValue) -> bool {
    match guard {
        Predicate::Enum { values, .. } => !enum_membership_fails(values, value),
        Predicate::Type { kinds, .. } => !type_membership_fails(kinds, value),
        // A load-moment guard reads no element value; [`decide`] judges it off the
        // member's registration before any element is located.
        Predicate::Loads { .. } => false,

        // No legal guard: admit no element, so a `when` whose guard admissibility has
        // already refused evaluates nothing rather than deciding over a test it lacks.
        Predicate::Required { .. }
        | Predicate::Optional { .. }
        | Predicate::MinLen { .. }
        | Predicate::MaxLen { .. }
        | Predicate::Range { .. }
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
        | Predicate::Reachable
        | Predicate::Fresh
        | Predicate::LocusDeclared
        | Predicate::EngineMatches
        | Predicate::Resolves
        | Predicate::ImportBacked
        | Predicate::FormatPlacesEdges
        | Predicate::When { .. } => false,
    }
}

/// The decision table — one arm per primitive. Every arm is decidable *given the
/// feature it names*; the predicates ranging over a whole selection rather than one
/// member ([`Predicate::ranges_over_selection`]) return [`Outcome::Indeterminate`] here
/// rather than a fabricated pass, since their judges live elsewhere.
///
/// `contract` is the clause set the predicate was drawn from — the wider read `closed-keys`
/// needs, whose allow-list is its own siblings' declared keys. Reading past the one field
/// is evaluation cost, never a second category: the verdict is still one member's own, the
/// grain `validate` judges at.
fn decide(
    contract: &Contract,
    predicate: &Predicate,
    features: &Features,
    all: &[&Features],
    read: AsRead<'_>,
) -> Outcome {
    match predicate {
        // A value/presence predicate is the *only* owner of its field's
        // presence; the other field predicates stay silent when the field is
        // absent so one missing field yields one finding, not a cascade.
        //
        // Presence is asked of the path's *parent*, since an absent key locates no node
        // of its own: `plugins[*].source` fires once per entry that omits it.
        Predicate::Required { field } => match addressing(field) {
            None => Outcome::Indeterminate,
            Some(path) => {
                let absent: Vec<String> = features
                    .locate_presence(&path)
                    .into_iter()
                    .filter(|(_, present)| !present)
                    .map(|(address, _)| format!("required field `{address}` is absent"))
                    .collect();
                if absent.is_empty() {
                    Outcome::Holds
                } else {
                    Outcome::Violated(Violation::unguided(absent))
                }
            }
        },

        // `optional` records that a key is part of the declared schema; it is
        // always satisfied — its presence or absence is never a violation.
        Predicate::Optional { .. } => Outcome::Holds,

        // `type` compares the field's *preserved source kind* to the declared set,
        // holding when it is any member — a field an external format documents as
        // `string|array` is gated by the set, never by picking one of the two. An
        // absent field is the `required` clause's concern, so `type` stays silent on
        // absence (like the other field predicates).
        Predicate::Type { field, kinds } => addressed(features, field, |address, value| {
            type_membership_fails(kinds, value).then(|| {
                let actual = value.kind();
                format!(
                    "field `{address}` is `{}` but the contract declares `{}`",
                    actual.name(),
                    declared_kinds(kinds)
                )
            })
        }),

        Predicate::MinLen { field, min } => addressed(features, field, |address, value| {
            let len = value.as_scalar()?.chars().count();
            (len < *min).then(|| format!("field `{address}` is {len} characters (min {min})"))
        }),

        Predicate::MaxLen { field, max } => addressed(features, field, |address, value| {
            let len = value.as_scalar()?.chars().count();
            (len > *max).then(|| format!("field `{address}` is {len} characters (max {max})"))
        }),

        // `range` bounds a *numeric* field to `[min, max]`. It fires only when the
        // field is present, parsed as `integer`/`number`, and falls outside the
        // bound; it stays silent on absence (the `required` clause's concern) and
        // on a non-numeric kind (a `type` clause owns that mismatch) so one wrong
        // field yields one finding, not a cascade.
        Predicate::Range { field, min, max } => addressed(features, field, |address, value| {
            if !matches!(value.kind(), ValueType::Integer | ValueType::Number) {
                return None;
            }
            // The value type says numeric but the text would not parse — don't
            // fabricate a finding over a value we cannot read.
            let n = value.as_scalar()?.parse::<f64>().ok()?;
            (!(*min..=*max).contains(&n))
                .then(|| format!("field `{address}` value {n} is outside the range [{min}, {max}]"))
        }),

        Predicate::Enum { field, values } => addressed(features, field, |address, value| {
            let text = value.as_scalar()?;
            enum_membership_fails(values, value).then(|| {
                format!(
                    "field `{address}` value `{text}` is not one of [{}]",
                    values.join(", ")
                )
            })
        }),

        Predicate::Deny { field, values } => addressed(features, field, |address, value| {
            let text = value.as_scalar()?;
            values
                .iter()
                .any(|v| v == text)
                .then(|| format!("field `{address}` value `{text}` is denied"))
        }),

        // One finding per offending key, so each forbidden key points at itself.
        Predicate::ForbiddenKeys { keys } => {
            let present: Vec<String> = keys
                .iter()
                .filter(|key| features.has_field(key))
                .map(|key| format!("forbidden key `{key}` is present"))
                .collect();
            if present.is_empty() {
                Outcome::Holds
            } else {
                Outcome::Violated(Violation::unguided(present))
            }
        }

        // The deny-list's complement: every key the contract's own `required`/`optional`
        // siblings declare is the allow-list, and anything else on the member is a
        // finding — one per undeclared key, so each points at itself.
        Predicate::ClosedKeys => {
            let declared = contract::declared_keys(&contract.clauses);
            let undeclared: Vec<String> = features
                .fields
                .keys()
                .filter(|key| !declared.contains(key.as_str()))
                .map(|key| {
                    format!(
                        "key `{key}` is not one of the keys this contract declares, and the \
                         declared set is exhaustive"
                    )
                })
                .collect();
            if undeclared.is_empty() {
                Outcome::Holds
            } else {
                Outcome::Violated(Violation::unguided(undeclared))
            }
        }

        Predicate::AllowedChars { field, charset } => {
            addressed(features, field, |address, value| {
                let bad = charset.refused(value.as_scalar()?);
                (!bad.is_empty()).then(|| {
                    let rendered: String = bad.iter().collect();
                    match charset.position {
                        CharPosition::Every => format!(
                            "field `{address}` has characters outside the allowed set: {rendered}"
                        ),
                        CharPosition::Leading => format!(
                            "field `{address}` leads with a character outside the allowed set: {rendered}"
                        ),
                    }
                })
            })
        }

        // The shape owns both its mechanics and its prose: the finding names the shape
        // and quotes what it demands, and the clause's guidance teaches past that.
        Predicate::Shape { field, shape } => addressed(features, field, |address, value| {
            let value = value.as_scalar()?;
            (!shape.admits(value)).then(|| {
                format!(
                    "field `{address}` does not hold the `{}` shape: {}",
                    shape.name(),
                    shape.demand()
                )
            })
        }),

        // `glob-valid` checks every glob the field carries parses under the one
        // shared `globset` surface (`crate::glob::compile_glob`, brace-aware). An
        // unparseable pattern matches nothing silently, so a dead scope becomes a
        // finding — one per offending glob, each naming itself. Silent on absence
        // (the `required` clause's concern).
        Predicate::GlobValid { field } => match addressing(field) {
            None => Outcome::Indeterminate,
            Some(path) => {
                let bad: Vec<String> = features
                    .locate(&path)
                    .into_iter()
                    .flat_map(|(address, value)| {
                        crate::graph::extract_globs(&value)
                            .into_iter()
                            .filter(|glob| crate::glob::compile_glob(glob).is_none())
                            .map(|glob| {
                                format!(
                                    "field `{address}` glob `{glob}` does not parse under globset, so it silently matches nothing"
                                )
                            })
                            .collect::<Vec<String>>()
                    })
                    .collect();
                if bad.is_empty() {
                    Outcome::Holds
                } else {
                    Outcome::Violated(Violation::unguided(bad))
                }
            }
        },

        // `extent` at the **each** grain: one member's own rendered extent against the
        // bound, in the declared unit. Render-side off the projected body, never the
        // `line_count` primitive's source-side `body_lines`. The whole-grain form ranges
        // over the selection and is judged by [`judge`], so it never reaches this table.
        Predicate::Extent {
            unit,
            max,
            whole: false,
        } => {
            let measured = match unit {
                ExtentUnit::Lines => features.rendered_lines,
                ExtentUnit::Characters => features.rendered_chars,
            };
            // `None` is a member no format rendered — an embedded member read off a
            // layout host's source. It has no projection to budget, so its extent is
            // undecidable rather than a zero read as a pass.
            match measured {
                Some(measured) => Outcome::check(measured <= *max, || {
                    format!("rendered extent is {measured} {} (max {max})", unit.name())
                }),
                None => Outcome::Indeterminate,
            }
        }

        // `require-sections` decides over the extracted body headings: one
        // finding per named section with no matching heading.
        Predicate::RequireSections { sections } => {
            let missing: Vec<String> = sections
                .iter()
                .filter(|section| !features.headings.iter().any(|h| h == *section))
                .map(|section| format!("required section `{section}` is absent from the body"))
                .collect();
            if missing.is_empty() {
                Outcome::Holds
            } else {
                Outcome::Violated(Violation::unguided(missing))
            }
        }

        // `must-define` over a frontmatter marker (e.g. `disable-model-invocation`)
        // is decidable as field presence.
        Predicate::MustDefine { marker } => Outcome::check(features.has_field(marker), || {
            format!("marker `{marker}` is not defined")
        }),

        // `section-contains` decides over the extracted body sections: every
        // section whose heading *starts with* the declared prefix must carry the
        // declared marker (a substring of its body). One finding per bare section,
        // so each offending section points at itself.
        Predicate::SectionContains { heading, marker } => {
            let bare: Vec<String> = features
                .sections
                .iter()
                .filter(|section| section.heading.starts_with(heading.as_str()))
                .filter(|section| !section.body.contains(marker.as_str()))
                .map(|section| {
                    format!(
                        "section `{}` does not carry the required marker `{marker}`",
                        section.heading
                    )
                })
                .collect();
            if bare.is_empty() {
                Outcome::Holds
            } else {
                Outcome::Violated(Violation::unguided(bare))
            }
        }

        Predicate::NameMatchesDir => {
            let name = features.field("name");
            match (
                name.as_ref().and_then(FeatureValue::as_scalar),
                features.source_dir.as_deref(),
            ) {
                (Some(name), Some(dir)) => Outcome::check(name == dir, || {
                    format!("name `{name}` does not match its directory `{dir}`")
                }),
                // No name field, or no known source directory: nothing to compare.
                _ => Outcome::Holds,
            }
        }

        Predicate::UniqueName => {
            let shared = all.iter().filter(|other| other.id == features.id).count();
            Outcome::check(shared <= 1, || {
                format!(
                    "name `{}` is not unique ({shared} artifacts share it)",
                    features.id
                )
            })
        }

        Predicate::Unshadowed => {
            // A `:`-joined identity is placement segments then the leaf; a peer at a
            // proper prefix of those segments under the same leaf is the one a bare name
            // resolves to outside this member's directory and loses to inside it.
            let Some((placement, leaf)) = features.id.rsplit_once(':') else {
                return Outcome::Holds;
            };
            let segments: Vec<&str> = placement.split(':').collect();
            let shadowed: Vec<String> = (0..segments.len())
                .map(|depth| match depth {
                    0 => leaf.to_string(),
                    _ => format!("{}:{leaf}", segments[..depth].join(":")),
                })
                .filter(|shallower| all.iter().any(|other| other.id == *shallower))
                .collect();
            let directory = segments.join("/");
            Outcome::check(shadowed.is_empty(), || {
                shadowed
                    .iter()
                    .map(|peer| {
                        let at = peer.rsplit_once(':').map_or_else(
                            || "the root".to_string(),
                            |(dirs, _)| format!("`{}`", dirs.replace(':', "/")),
                        );
                        format!(
                            "`{leaf}` shadows the `{leaf}` at {at} in sessions started at or below `{directory}`, where the nearest definition of a name wins"
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            })
        }

        // `format-places-edges` decides over the placement `emit` observed and lowered
        // into the member's own declaration row: one finding per omitted edge, so each
        // points at the field it left unrepresented. A member with no format of its own
        // is not a format to indict, and a format whose value carries no edge placed
        // everything there was to place — both hold, neither is a fabricated pass.
        Predicate::FormatPlacesEdges => {
            let Some(placements) = &features.edge_placements else {
                return Outcome::Holds;
            };
            let omitted: Vec<String> = placements
                .iter()
                .filter(|(_, placed)| !**placed)
                .map(|(field, _)| {
                    format!(
                        "the format renders no `{field}` edge, so it projects a contract the prose does not represent"
                    )
                })
                .collect();
            if omitted.is_empty() {
                Outcome::Holds
            } else {
                Outcome::Violated(Violation::unguided(omitted))
            }
        }

        // The defensive floor, never a fabricated pass, and never reached on a valid
        // run: [`admissibility`] fences `dependency-exists` before conformance, and
        // [`validate`] routes a set predicate to its own judge instead of this
        // per-member table. `dependency-exists` lights up here with no other engine
        // change once an extractor carries a declared-dependency model.
        Predicate::DependencyExists
        | Predicate::Count { .. }
        | Predicate::Unique { .. }
        | Predicate::Membership { .. }
        | Predicate::Degree { .. }
        // `reached-from` is each-grain over the selection, but its verdict reads the
        // whole reference graph and the roots requirement's *other* selection — neither
        // is on the member in hand — so `crate::graph::reached_from` judges it.
        | Predicate::ReachedFrom { .. }
        | Predicate::Kind { .. }
        // `mention-reachable` is each-grain over the selection, but its verdict reads
        // the mention graph and the *target* member's gate field — neither is on the
        // member in hand — so `crate::graph::mention_reachable` judges it, exactly as
        // `degree`'s judge lives there.
        | Predicate::MentionReachable { .. }
        | Predicate::TriggerAgrees { .. }
        // `reachable` is each-grain over the root selection, but its verdict reads the
        // registration corpus, the repo file-set, and the import closure — none on the
        // member in hand — so `crate::graph::reachable` judges it.
        | Predicate::Reachable
        // `fresh` is each-grain over the same root selection, and its verdict reads the
        // committed lock against the bytes on disk — neither is on the member in hand —
        // so `crate::drift`'s three staleness judges decide it.
        | Predicate::Fresh
        // `locus-declared` rides the same root selection, and its subject is a document
        // that is no member at all — so `crate::drift`'s two undeclared-member judges
        // decide it, over the discovery walk this table never sees.
        | Predicate::LocusDeclared
        // `engine-matches` rides it too, and its verdict reads the committed lock's own
        // stamp through `crate::engine_agrees` — not on the member in hand — so
        // `crate::gate` decides it off the parsed lock document.
        | Predicate::EngineMatches
        | Predicate::Resolves
        | Predicate::ImportBacked
        // Whole-grain `extent` sums the selection; [`judge`] decides it, not this
        // per-member table.
        | Predicate::Extent { whole: true, .. }
        | Predicate::Listing { .. }
        // A `when` guard form only, which [`judgeless`] refuses anywhere else.
        | Predicate::Loads { .. } => Outcome::Indeterminate,

        // A load-moment guard locates the member itself: its body binds at the member
        // where the member loads at the guarded moment, and is silent where it loads at
        // the other or has no load moment at all.
        Predicate::When { guard, body } if matches!(guard.as_ref(), Predicate::Loads { .. }) => {
            let Predicate::Loads { moment } = guard.as_ref() else {
                return Outcome::Indeterminate;
            };
            if read.moment != Some(*moment) {
                return Outcome::Holds;
            }
            let body_contract = Contract {
                name: contract.name.clone(),
                clauses: body.clone(),
                guidance: None,
            };
            let violations: Vec<Violation> = body
                .iter()
                .flat_map(|body_clause| {
                    evaluate(
                        &body_contract,
                        &body_clause.predicate,
                        features,
                        all,
                        AsRead::authored(),
                    )
                    .into_iter()
                    .map(|mut violation| {
                        violation.attribute_to(body_clause);
                        violation
                    })
                })
                .collect();
            if violations.is_empty() {
                Outcome::Holds
            } else {
                Outcome::Violated(violations)
            }
        }

        // `when` evaluates the guard at every element the guard's field locates.
        // Where the guard holds, evaluate every body clause at that element. Silent
        // (no finding) where the guard doesn't hold or the field is absent — absent
        // meaning absent as the runtime reads it: a top-level field the kind's format
        // defaults locates its default, while the body's element stays the authored one.
        Predicate::When { guard, body } => {
            let target_field = guard.target();
            if target_field.is_none() {
                return Outcome::Indeterminate;
            }
            let target_field = target_field.unwrap();
            match addressing(target_field) {
                None => Outcome::Indeterminate,
                Some(path) => {
                    // The body binds at the element the guard locates, so the clause set
                    // in scope is the body's own — a body `closed-keys` closes the element
                    // to what the body declares, never to the host member's schema, whose
                    // keys name a different grain entirely.
                    let body_contract = Contract {
                        name: contract.name.clone(),
                        clauses: body.clone(),
                        guidance: None,
                    };
                    let mut violations = Vec::new();
                    let root = features.root();
                    let read_root = as_read(&root, read.defaults);
                    for (address, json_value) in path.locate(&read_root) {
                        let feature_value = json_to_feature(json_value);
                        if !guard_admits(guard.as_ref(), &feature_value) {
                            continue;
                        }
                        // Use FieldPath's split_element to get the element scope and tail suffix.
                        if let Some((element_scope, tail)) = path.split_element() {
                            // Compute the element address by removing the tail suffix from the
                            // matched address.
                            let element_address = if let Some(tail_str) = &tail {
                                address
                                    .strip_suffix(&format!(".{tail_str}"))
                                    .unwrap_or(address.as_str())
                            } else {
                                address.as_str()
                            };
                            // Find the element JSON by locating it through element_scope.
                            let element_json = element_scope
                                .locate(&root)
                                .into_iter()
                                .find(|(addr, _)| addr == element_address)
                                .map(|(_, json)| json.clone())
                                .unwrap_or(JsonValue::Null);
                            let scoped_features = scoped_element_features(features, &element_json);
                            for body_clause in body {
                                for mut violation in evaluate(&body_contract, &body_clause.predicate, &scoped_features, all, AsRead::authored()) {
                                    violation.message = format!("{element_address}: {}", violation.message);
                                    violation.attribute_to(body_clause);
                                    violations.push(violation);
                                }
                            }
                        } else {
                            // Path has no [*]: the element the guard locates is the member
                            // itself, so the body binds at the member — its document in
                            // scope, the way a top-level clause's is.
                            for body_clause in body {
                                for mut violation in evaluate(&body_contract, &body_clause.predicate, features, all, AsRead::authored()) {
                                    violation.attribute_to(body_clause);
                                    violations.push(violation);
                                }
                            }
                        }
                    }
                    if violations.is_empty() {
                        Outcome::Holds
                    } else {
                        Outcome::Violated(violations)
                    }
                }
            }
        },
    }
}

/// The member's root as its runtime reads it: every [`FieldDefaults`] entry the member
/// leaves unauthored filled in at the top level, an authored value always winning. A body
/// clause never nests a `when`, so the guard's own read is the only one that needs this.
fn as_read(root: &JsonValue, defaults: &FieldDefaults) -> JsonValue {
    let mut read = root.clone();
    if let JsonValue::Object(fields) = &mut read {
        for (field, value) in defaults {
            fields
                .entry(field.clone())
                .or_insert_with(|| JsonValue::String(value.clone()));
        }
    }
    read
}

/// Create a Features object scoped to a single matched element, so that body clauses
/// evaluate against the element's fields rather than the root member's.
///
/// When a `when` guard matches `plugins[*].source`, the matched element is that
/// specific source object. A body clause's field `source.repo` should resolve
/// relative to that source object, not the root member. This function creates a
/// Features view rooted at the element.
fn scoped_element_features(original: &Features, element: &JsonValue) -> Features {
    let fields: BTreeMap<String, JsonValue> = match element {
        JsonValue::Object(obj) => obj.iter().map(|(k, v)| (k.clone(), v.clone())).collect(),
        _ => BTreeMap::new(),
    };

    Features {
        id: original.id.clone(),
        fields,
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

/// A `type` clause's declared set, rendered for a diagnostic: the lattice names in
/// lattice order, `|`-joined — the spelling the external formats themselves use for a
/// documented union (`string|array`).
///
/// A one-element set renders as the bare kind name, so a single-kind clause's finding
/// reads exactly as it did before the set widening.
fn declared_kinds(kinds: &BTreeSet<ValueType>) -> String {
    kinds
        .iter()
        .map(|kind| kind.name())
        .collect::<Vec<&str>>()
        .join("|")
}

/// The parsed addressing path a clause's `field` spells, or `None` when it falls outside
/// the declared subset.
///
/// `None` is unreachable on an admissible run — [`admissibility`] refuses an out-of-subset
/// path before any member is judged — so its callers land on
/// [`Outcome::Indeterminate`]: no pass, no finding, exactly as the other fenced
/// predicates do.
fn addressing(field: &str) -> Option<crate::address::FieldPath> {
    crate::address::FieldPath::parse(field).ok()
}

/// Judge `verdict` over every value the clause's `field` path addresses on this member —
/// one node for a path of name segments, one per element under a `[*]`, so an each-grain
/// clause indicts each offending element by its own address.
///
/// `verdict` returns the violation message, or `None` where the value is not this
/// predicate's to indict (a container under a scalar predicate, a non-numeric under
/// `range`). A path that addresses nothing yields no node, so the clause holds silently —
/// absence is the `required` clause's concern.
fn addressed(
    features: &Features,
    field: &str,
    verdict: impl Fn(&str, &FeatureValue) -> Option<String>,
) -> Outcome {
    let Some(path) = addressing(field) else {
        return Outcome::Indeterminate;
    };
    let messages: Vec<String> = features
        .locate(&path)
        .into_iter()
        .filter_map(|(address, value)| verdict(&address, &value))
        .collect();
    if messages.is_empty() {
        Outcome::Holds
    } else {
        Outcome::Violated(Violation::unguided(messages))
    }
}

/// Map a clause's *declared* severity onto the engine's diagnostic severity:
/// `required` blocks (`Error`), `advisory` reports (`Warn`). The engine never
/// chooses — it only translates what the author declared.
///
/// `pub` so a test asserting a judge reported at its clause's declared weight
/// (`tests/it/layout_prose_import.rs`) maps through the one translation, never a second
/// copy that could drift. Every in-tree judge reaches it through
/// [`check::Diagnostic::from_clause`]; only [`member_findings`], whose weight may come
/// off the violation rather than the clause, still calls it directly.
#[must_use]
pub fn severity_of(severity: contract::Severity) -> check::Severity {
    match severity {
        contract::Severity::Required => check::Severity::Error,
        contract::Severity::Advisory => check::Severity::Warn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [`super::judge`] over a corpus declaring no subkind: a kind is only itself.
    fn judge(selections: &[Selection]) -> Vec<Diagnostic> {
        super::judge(selections, &|kind, narrowed| kind == narrowed)
    }
    use std::collections::BTreeMap;

    use serde_json::{Value as JsonValue, json};

    use crate::check::{Severity, any_error};
    use crate::contract::{CharPosition, Charset, Clause, Severity as ClauseSeverity, Shape};
    use crate::extract::ValueType;

    /// Build a `Features` with the given name-keyed scalar fields, body line
    /// count, and source directory.
    fn features(
        id: &str,
        fields: &[(&str, JsonValue)],
        body_lines: usize,
        source_dir: Option<&str>,
    ) -> Features {
        let fields = fields
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>();
        Features {
            fields,
            body_lines,
            rendered_lines: Some(body_lines),
            source_dir: source_dir.map(str::to_string),
            ..crate::test_support::features(id)
        }
    }

    /// `features` with the given body headings — for the `require-sections`
    /// tests, which decide over headings rather than fields.
    fn features_with_headings(id: &str, headings: &[&str]) -> Features {
        let mut f = features(id, &[], 1, None);
        f.headings = headings.iter().map(|h| (*h).to_string()).collect();
        f
    }

    /// A `string` field value (the existing scalar predicates read only the text, so
    /// the source kind is incidental to these tests).
    fn scalar(text: &str) -> JsonValue {
        JsonValue::String(text.to_string())
    }

    /// A [`Clause`] over `predicate` at `severity`, addressed under `owner` exactly as
    /// the shipped stamper addresses a lifted row — [`crate::test_support::labelled_clause`]
    /// is the one home, kept behind this module-local name for the 36 call sites below.
    fn clause(owner: &str, severity: ClauseSeverity, predicate: Predicate) -> Clause {
        crate::test_support::labelled_clause(owner, severity, predicate)
    }

    /// A one-clause contract carrying `predicate` at `severity`.
    fn contract(severity: ClauseSeverity, predicate: Predicate) -> Contract {
        Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses: vec![clause("skill", severity, predicate)],
        }
    }

    /// The `[a-z0-9-]` charset, the `allowed-chars` workhorse.
    fn slug_charset() -> Charset {
        Charset {
            ranges: vec![('a', 'z'), ('0', '9')],
            chars: BTreeSet::from(['-']),
            negated: false,
            position: CharPosition::Every,
        }
    }

    /// Validate a single artifact against a single required clause and return the
    /// diagnostics — the common shape of the per-primitive tests below.
    fn run(predicate: Predicate, artifact: Features) -> Vec<Diagnostic> {
        validate(
            &contract(ClauseSeverity::Required, predicate),
            std::slice::from_ref(&artifact),
        )
    }

    #[test]
    fn a_defaulted_field_moves_the_guards_read_and_nothing_else() {
        let guarded = Contract {
            name: "mcp-server".to_string(),
            guidance: None,
            clauses: vec![clause(
                "mcp-server",
                ClauseSeverity::Required,
                Predicate::When {
                    guard: Box::new(Predicate::Enum {
                        field: "type".to_string(),
                        values: vec!["stdio".to_string()],
                    }),
                    body: vec![
                        clause(
                            "mcp-server",
                            ClauseSeverity::Required,
                            Predicate::Required {
                                field: "command".to_string(),
                            },
                        ),
                        clause(
                            "mcp-server",
                            ClauseSeverity::Required,
                            Predicate::Required {
                                field: "type".to_string(),
                            },
                        ),
                    ],
                },
            )],
        };
        let url_only = features("docs", &[("url", scalar("https://x"))], 1, None);
        let stdio = FieldDefaults::from([("type".to_string(), "stdio".to_string())]);

        // Read at the authored bytes, the absent guarded field is silent.
        assert!(validate(&guarded, std::slice::from_ref(&url_only)).is_empty());

        // Read as the runtime reads it, the guard binds — and the body's element is still
        // the authored one, so its own `required("type")` sees no defaulted value.
        let read = validate_as_read(
            &guarded,
            std::slice::from_ref(&url_only),
            &stdio,
            &LoadMoments::new(),
            &BTreeSet::new(),
        );
        assert_eq!(read.len(), 2, "{read:#?}");

        // An authored value wins over the default.
        let http = features(
            "docs",
            &[("type", scalar("http")), ("url", scalar("https://x"))],
            1,
            None,
        );
        assert!(
            validate_as_read(
                &guarded,
                std::slice::from_ref(&http),
                &stdio,
                &LoadMoments::new(),
                &BTreeSet::new()
            )
            .is_empty()
        );
    }

    #[test]
    fn required_fires_on_an_absent_field_and_is_silent_when_present() {
        let absent = features("demo", &[], 1, None);
        let diags = run(
            Predicate::Required {
                field: "name".to_string(),
            },
            absent,
        );
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.required.name");
        assert_eq!(diags[0].artifact, "demo");

        let present = features("demo", &[("name", scalar("demo"))], 1, None);
        assert!(
            run(
                Predicate::Required {
                    field: "name".to_string()
                },
                present
            )
            .is_empty()
        );
    }

    #[test]
    fn optional_never_fires() {
        let any = features("demo", &[], 1, None);
        assert!(
            run(
                Predicate::Optional {
                    field: "license".to_string()
                },
                any
            )
            .is_empty()
        );
    }

    #[test]
    fn type_fires_on_a_kind_mismatch_and_is_silent_on_match_and_absence() {
        let predicate = || Predicate::Type {
            field: "count".to_string(),
            kinds: BTreeSet::from([ValueType::Integer]),
        };

        // The field's preserved source kind differs from the declared one: fires.
        let mismatch = features("demo", &[("count", json!("7"))], 1, None);
        let diags = run(predicate(), mismatch);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.type.count");
        // The message names both the actual and the declared lattice kind.
        assert!(diags[0].message.contains("string"));
        assert!(diags[0].message.contains("integer"));

        // The kind matches the declaration: silent.
        let matched = features("demo", &[("count", json!(7))], 1, None);
        assert!(run(predicate(), matched).is_empty());

        // An absent field is the `required` clause's concern, not `type`'s.
        let absent = features("demo", &[], 1, None);
        assert!(run(predicate(), absent).is_empty());

        // A container kind is decided the same way — a list where a map is
        // declared fires.
        let container = Predicate::Type {
            field: "tags".to_string(),
            kinds: BTreeSet::from([ValueType::Map]),
        };
        let as_list = features("demo", &[("tags", json!(["a"]))], 1, None);
        assert_eq!(run(container, as_list).len(), 1);
    }

    #[test]
    fn type_over_a_set_holds_for_any_member_and_names_the_whole_set_when_it_fires() {
        // The `string|array` shape an external format documents: both forms hold.
        let union = || Predicate::Type {
            field: "skills".to_string(),
            kinds: BTreeSet::from([ValueType::String, ValueType::List]),
        };
        let as_string = features("demo", &[("skills", json!("./s/"))], 1, None);
        assert!(run(union(), as_string).is_empty());
        let as_list = features("demo", &[("skills", json!(["./s/"]))], 1, None);
        assert!(run(union(), as_list).is_empty());

        // A kind outside the set fires once, and the message names the whole declared
        // set — an author told only "not `string`" cannot see the other form is open.
        let as_bool = features("demo", &[("skills", json!(true))], 1, None);
        let diags = run(union(), as_bool);
        assert_eq!(diags.len(), 1);
        assert_eq!(
            diags[0].message,
            "field `skills` is `boolean` but the contract declares `string|list`"
        );

        // The set is a set: the author's write order is not a distinction it carries.
        assert_eq!(
            union(),
            Predicate::Type {
                field: "skills".to_string(),
                kinds: BTreeSet::from([ValueType::List, ValueType::String]),
            }
        );
    }

    #[test]
    fn a_one_element_set_reads_exactly_as_the_single_kind_clause_it_replaces() {
        // The widening's compatibility bar, in the one place an author sees it: the
        // finding's wording is the pre-set wording, not `declares `integer|``.
        let single = Predicate::Type {
            field: "count".to_string(),
            kinds: BTreeSet::from([ValueType::Integer]),
        };
        let wrong = features("demo", &[("count", json!("7"))], 1, None);
        let diags = run(single, wrong);
        assert_eq!(diags.len(), 1);
        assert_eq!(
            diags[0].message,
            "field `count` is `string` but the contract declares `integer`"
        );
    }

    #[test]
    fn max_len_fires_only_past_the_bound() {
        let predicate = || Predicate::MaxLen {
            field: "name".to_string(),
            max: 3,
        };
        let over = features("demo", &[("name", scalar("toolong"))], 1, None);
        let diags = run(predicate(), over);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.max-len.name");

        let within = features("demo", &[("name", scalar("ok"))], 1, None);
        assert!(run(predicate(), within).is_empty());
        // An absent field is the `required` clause's concern, not this one's.
        let absent = features("demo", &[], 1, None);
        assert!(run(predicate(), absent).is_empty());
    }

    #[test]
    fn range_fires_only_when_a_numeric_field_falls_outside_the_bound() {
        let predicate = || Predicate::Range {
            field: "score".to_string(),
            min: 0.0,
            max: 100.0,
        };

        // A numeric field past the upper bound fires once, naming the clause.
        let over = features("demo", &[("score", json!(150))], 1, None);
        let diags = run(predicate(), over);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.range.score");

        // Below the lower bound fires too — a fractional `number` is in scope.
        let under = features("demo", &[("score", json!(-0.5))], 1, None);
        assert_eq!(run(predicate(), under).len(), 1);

        // Within the inclusive bound (and exactly on each edge): silent.
        let within = features("demo", &[("score", json!(42))], 1, None);
        assert!(run(predicate(), within).is_empty());
        for edge in [0, 100] {
            let at_edge = features("demo", &[("score", json!(edge))], 1, None);
            assert!(run(predicate(), at_edge).is_empty(), "edge {edge} holds");
        }

        // An absent field is the `required` clause's concern, not this one's.
        let absent = features("demo", &[], 1, None);
        assert!(run(predicate(), absent).is_empty());

        // A non-numeric kind is a `type` clause's concern: `range` stays silent
        // rather than fire on a value it does not own — no cascade.
        let non_numeric = features("demo", &[("score", json!("150"))], 1, None);
        assert!(run(predicate(), non_numeric).is_empty());
    }

    #[test]
    fn an_inverted_range_is_inadmissible() {
        // A `min > max` bound admits no value — vacuous, so the contract carrying
        // it fails admissibility (an error, exit non-zero).
        let inverted = contract(
            ClauseSeverity::Required,
            Predicate::Range {
                field: "score".to_string(),
                min: 100.0,
                max: 0.0,
            },
        );
        let diags = admissibility(&inverted, &Locus::Document);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.range.score");
        assert_eq!(diags[0].severity, Severity::Error);
        assert_eq!(diags[0].artifact, "skill");
        assert!(any_error(&diags));

        // A well-formed `min <= max` bound (equal endpoints included) is admissible.
        for (min, max) in [(0.0, 100.0), (5.0, 5.0)] {
            let ok = contract(
                ClauseSeverity::Required,
                Predicate::Range {
                    field: "score".to_string(),
                    min,
                    max,
                },
            );
            assert!(
                admissibility(&ok, &Locus::Document).is_empty(),
                "[{min}, {max}] is admissible"
            );
        }
    }

    // The node-set family's vacuity rules are exercised where a judge reaches them — a
    // requirement's own clauses, via `crate::roster::admissibility`.

    #[test]
    fn an_inverted_count_bound_is_inadmissible() {
        // `count`'s `min > max` is the same vacuous-bound rule as `range`, over the
        // satisfier-set's cardinality.
        let messages =
            inadmissibilities(&Predicate::Count { min: 3, max: 1 }, &Locus::Document, &[]);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("min 3 greater than max 1"));

        // Equal endpoints included: a well-ordered bound is admissible.
        for (min, max) in [(0, 5), (2, 2)] {
            assert!(
                inadmissibilities(&Predicate::Count { min, max }, &Locus::Document, &[]).is_empty(),
                "[{min}, {max}] is admissible"
            );
        }
    }

    #[test]
    fn a_membership_clause_with_an_empty_target_is_inadmissible() {
        let empty_target = Predicate::Membership {
            field: "model".to_string(),
            target: String::new(),
        };
        let messages = inadmissibilities(&empty_target, &Locus::Document, &[]);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("empty target"));

        let named = Predicate::Membership {
            field: "model".to_string(),
            target: "approved-models".to_string(),
        };
        assert!(inadmissibilities(&named, &Locus::Document, &[]).is_empty());
    }

    #[test]
    fn a_degree_clause_with_no_direction_is_inadmissible() {
        // A `degree` clause bounding neither direction constrains nothing —
        // vacuous, like an empty-list clause.
        let no_direction = Predicate::Degree {
            incoming: None,
            outgoing: None,
            fields: None,
        };
        let messages = inadmissibilities(&no_direction, &Locus::Document, &[]);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("no incoming or outgoing bound"));

        // At least one bounded direction is admissible — the routed (incoming) and
        // self-registering (outgoing-only) idioms both stand.
        let routed = Predicate::Degree {
            incoming: Some(EdgeBound {
                min: Some(1),
                max: None,
            }),
            outgoing: None,
            fields: None,
        };
        assert!(inadmissibilities(&routed, &Locus::Document, &[]).is_empty());
    }

    #[test]
    fn a_degree_clause_whose_field_filter_names_no_field_is_inadmissible() {
        // A declared filter selecting the union of nothing leaves every member at
        // degree zero whatever the graph holds — the filter's own form of the
        // directionless bound's vacuity, and not the same state as no filter at all.
        let empty_filter = Predicate::Degree {
            incoming: Some(EdgeBound {
                min: Some(1),
                max: None,
            }),
            outgoing: None,
            fields: Some(Vec::new()),
        };
        let messages = inadmissibilities(&empty_filter, &Locus::Document, &[]);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("field filter names no field"));

        // A filter naming a field is an ordinary bound: the absent filter and the
        // named one are both admissible, only the declared-empty one is not.
        let named = Predicate::Degree {
            incoming: Some(EdgeBound {
                min: Some(1),
                max: None,
            }),
            outgoing: None,
            fields: Some(vec!["routes_to".to_string()]),
        };
        assert!(inadmissibilities(&named, &Locus::Document, &[]).is_empty());
    }

    #[test]
    fn a_degree_clause_with_an_inverted_direction_bound_is_inadmissible() {
        let inverted = Predicate::Degree {
            incoming: Some(EdgeBound {
                min: Some(5),
                max: Some(1),
            }),
            outgoing: None,
            fields: None,
        };
        let messages = inadmissibilities(&inverted, &Locus::Document, &[]);
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("incoming"));
    }

    /// The set predicates, each in an otherwise well-formed shape so nothing but a
    /// fence could indict them.
    fn set_predicates() -> Vec<Predicate> {
        vec![
            Predicate::Count { min: 1, max: 3 },
            Predicate::Unique {
                field: "name".to_string(),
            },
            Predicate::Membership {
                field: "model".to_string(),
                target: "approved-models".to_string(),
            },
            Predicate::Degree {
                incoming: Some(EdgeBound {
                    min: Some(1),
                    max: None,
                }),
                outgoing: None,
                fields: None,
            },
            Predicate::ReachedFrom {
                roots: "entry-points".to_string(),
                via: Some(vec!["skills".to_string()]),
            },
            Predicate::Kind {
                kind: "skill".to_string(),
            },
            Predicate::MentionReachable {
                scope_field: "paths".to_string(),
                gate_field: "paths".to_string(),
            },
            Predicate::TriggerAgrees {
                scope_field: "paths".to_string(),
                gate_field: "paths".to_string(),
            },
            Predicate::Reachable,
            Predicate::Fresh,
            Predicate::LocusDeclared,
            Predicate::EngineMatches,
            Predicate::Resolves,
            Predicate::ImportBacked,
            Predicate::Extent {
                unit: ExtentUnit::Lines,
                max: 40,
                whole: true,
            },
            Predicate::Listing {
                fields: vec!["model".to_string()],
                entry: 9,
                max: 40,
                withheld_by: None,
                kinds: Vec::new(),
            },
        ]
    }

    /// The member-grain vocabulary — one live sample of every predicate [`decide`]
    /// answers over one member's own features, each addressing the `model` key the
    /// fixtures carry. The complement of [`set_predicates`]; together with the fenced
    /// `dependency-exists` they are the closed vocabulary, one sample apiece — held so
    /// by [`vocabulary_slot`].
    fn member_predicates() -> Vec<Predicate> {
        vec![
            Predicate::Required {
                field: "model".to_string(),
            },
            Predicate::Optional {
                field: "model".to_string(),
            },
            Predicate::Type {
                field: "model".to_string(),
                kinds: BTreeSet::from([ValueType::String]),
            },
            Predicate::MinLen {
                field: "model".to_string(),
                min: 1,
            },
            Predicate::MaxLen {
                field: "model".to_string(),
                max: 9,
            },
            Predicate::Range {
                field: "model".to_string(),
                min: 0.0,
                max: 9.0,
            },
            Predicate::Enum {
                field: "model".to_string(),
                values: vec!["opus".to_string()],
            },
            Predicate::Deny {
                field: "model".to_string(),
                values: vec!["claude".to_string()],
            },
            Predicate::ForbiddenKeys {
                keys: vec!["globs".to_string()],
            },
            Predicate::AllowedChars {
                field: "model".to_string(),
                charset: slug_charset(),
            },
            Predicate::Extent {
                unit: ExtentUnit::Lines,
                max: 9,
                whole: false,
            },
            Predicate::RequireSections {
                sections: vec!["Usage".to_string()],
            },
            Predicate::MustDefine {
                marker: "model".to_string(),
            },
            Predicate::SectionContains {
                heading: "Decision".to_string(),
                marker: "Rejected".to_string(),
            },
            Predicate::NameMatchesDir,
            Predicate::UniqueName,
            Predicate::Unshadowed,
            Predicate::GlobValid {
                field: "model".to_string(),
            },
            Predicate::FormatPlacesEdges,
            Predicate::ClosedKeys,
            Predicate::Shape {
                field: "model".to_string(),
                shape: Shape::NoXmlTags,
            },
            // A guard over the same key, so the body evaluates at the one element the
            // path locates rather than standing in for an absent field.
            when_over(Predicate::Required {
                field: "model".to_string(),
            }),
        ]
    }

    /// The number of [`Predicate`] variants — the slots [`vocabulary_slot`] hands out.
    const VOCABULARY: usize = 39;

    /// One slot per [`Predicate`] variant. Exhaustive on purpose: a new variant does not
    /// compile until it takes a slot, and `the_sample_banks_are_the_whole_vocabulary`
    /// then refuses until a bank samples it. `extent` is one variant with a sample per
    /// grain, so both land in one slot.
    fn vocabulary_slot(predicate: &Predicate) -> usize {
        match predicate {
            Predicate::Required { .. } => 0,
            Predicate::Optional { .. } => 1,
            Predicate::Type { .. } => 2,
            Predicate::MinLen { .. } => 3,
            Predicate::MaxLen { .. } => 4,
            Predicate::Range { .. } => 5,
            Predicate::Enum { .. } => 6,
            Predicate::Deny { .. } => 7,
            Predicate::ForbiddenKeys { .. } => 8,
            Predicate::ClosedKeys => 9,
            Predicate::AllowedChars { .. } => 10,
            Predicate::Shape { .. } => 11,
            Predicate::Extent { .. } => 12,
            Predicate::RequireSections { .. } => 13,
            Predicate::MustDefine { .. } => 14,
            Predicate::SectionContains { .. } => 15,
            Predicate::NameMatchesDir => 16,
            Predicate::UniqueName => 17,
            Predicate::DependencyExists => 18,
            Predicate::Count { .. } => 19,
            Predicate::Unique { .. } => 20,
            Predicate::Membership { .. } => 21,
            Predicate::Degree { .. } => 22,
            Predicate::ReachedFrom { .. } => 23,
            Predicate::Kind { .. } => 24,
            Predicate::GlobValid { .. } => 25,
            Predicate::MentionReachable { .. } => 26,
            Predicate::TriggerAgrees { .. } => 36,
            Predicate::Reachable => 27,
            Predicate::Fresh => 28,
            Predicate::LocusDeclared => 29,
            Predicate::EngineMatches => 30,
            Predicate::Resolves => 34,
            Predicate::ImportBacked => 35,
            Predicate::FormatPlacesEdges => 31,
            Predicate::When { .. } => 32,
            Predicate::Unshadowed => 33,
            Predicate::Listing { .. } => 37,
            Predicate::Loads { .. } => 38,
        }
    }

    #[test]
    fn the_sample_banks_are_the_whole_vocabulary() {
        // Every pin looping a bank proves its claim only of what the bank samples; a
        // variant missing from both banks is a variant every such pin silently skips.
        let mut sampled = BTreeSet::new();
        for predicate in set_predicates()
            .into_iter()
            .chain(member_predicates())
            .chain([
                Predicate::DependencyExists,
                Predicate::Loads {
                    moment: LoadMoment::OnDemand,
                },
            ])
        {
            sampled.insert(vocabulary_slot(&predicate));
        }
        let missing: Vec<usize> = (0..VOCABULARY)
            .filter(|slot| !sampled.contains(slot))
            .collect();
        assert!(missing.is_empty(), "no bank samples slot(s) {missing:?}");
        assert!(
            sampled.iter().all(|slot| *slot < VOCABULARY),
            "`VOCABULARY` is behind `vocabulary_slot`: {sampled:?}"
        );
    }

    #[test]
    fn the_one_predicate_no_judge_decides_is_inadmissible_as_a_clause() {
        // `dependency-exists` names no decidable reference syntax or extractor, so no
        // projection carries the fact it would range over and it could only ever answer
        // `Indeterminate`. The fence makes the contract fail loud rather than let the
        // clause read as a green pass it never ran.
        let diags = admissibility(
            &contract(ClauseSeverity::Required, Predicate::DependencyExists),
            &Locus::Document,
        );
        assert_eq!(diags.len(), 1, "got: {diags:?}");
        assert_eq!(
            diags[0].rule, "skill.dependency-exists",
            "the finding must name the predicate"
        );
        assert_eq!(
            diags[0].severity,
            Severity::Error,
            "an inadmissible contract fails the run"
        );
    }

    #[test]
    fn a_set_predicate_is_admissible_as_a_clause_on_any_contract() {
        // The set predicates bind to a selection, and a kind's own contract declares
        // one — its whole member population. `judge` (and `crate::graph::degree`) judge
        // them over it, so there is nothing here for a fence to stand in for: a well-
        // formed set clause is admissible wherever it is declared, and only vacuity can
        // indict it.
        for predicate in set_predicates() {
            let diags = admissibility(
                &contract(ClauseSeverity::Required, predicate.clone()),
                &Locus::Document,
            );
            assert!(
                diags.is_empty(),
                "`{}` is judged over whatever selection its contract binds to, got: {diags:?}",
                predicate.key()
            );
        }
    }

    #[test]
    fn a_body_shaped_predicate_bound_to_an_embedded_kind_is_inadmissible() {
        // The lift leaves an embedded member's headings/sections/source-directory empty, so
        // each of these returns one fixed answer over every member of the kind:
        // `section-contains` finds no section to indict, `require-sections` misses every
        // named heading, `name-matches-dir` has no directory to compare. Bound where
        // nothing can decide them, they fail admissibility rather than read as checks that
        // ran. `extent` is not among them — a composed member's span is captured at emit —
        // and is tested separately.
        let embedded = Locus::Embedded("citation".to_string());
        for predicate in [
            Predicate::RequireSections {
                sections: vec!["Usage".to_string()],
            },
            Predicate::SectionContains {
                heading: "Usage".to_string(),
                marker: "example".to_string(),
            },
            Predicate::NameMatchesDir,
        ] {
            let key = predicate.key();
            // Two of these three are among the four predicates whose emitted `field`
            // column the SDK synthesizes from the row's arguments instead of reading
            // the predicate's own target (`clauseField` in `sdk/src/declarations.ts`):
            // `section-contains` stamps `<heading>.<marker>`, `require-sections` the
            // `+`-joined section list. `target()` reproduces neither, so the label
            // stays fieldless here rather than spell a third address — the shipped
            // ones are pinned against a live SDK emit in
            // `tests/it/lock_declaration_rows.rs`.
            let mut host = contract(ClauseSeverity::Required, predicate.clone());
            host.clauses[0].label = crate::contract::clause_label(Some("skill"), key, None);
            let diags = admissibility(&host, &embedded);
            assert_eq!(diags.len(), 1, "`{key}` must be fenced, got: {diags:?}");
            assert_eq!(
                diags[0].rule,
                format!("skill.{key}"),
                "the finding names the predicate"
            );
            assert!(
                diags[0].message.contains("citation"),
                "the finding names the kind it is bound to, got: {}",
                diags[0].message
            );
            assert_eq!(
                diags[0].severity,
                Severity::Error,
                "an inadmissible contract fails the run"
            );

            let at_locus = admissibility(
                &contract(ClauseSeverity::Required, predicate),
                &Locus::Document,
            );
            assert!(
                at_locus.is_empty(),
                "`{key}` decides over a member that owns a document, got: {at_locus:?}"
            );
        }
    }

    #[test]
    fn a_leaf_reading_predicate_bound_to_an_embedded_kind_still_judges() {
        // The fence's line is the feature read, not the predicate's family.
        // `must-define` looks body-shaped but resolves as field presence, which an
        // embedded member's leaves answer — so it stays admissible, as do the field and
        // placement predicates the embedded dispatcher exists to run.
        let embedded = Locus::Embedded("citation".to_string());
        for predicate in [
            Predicate::MustDefine {
                marker: "source".to_string(),
            },
            Predicate::Required {
                field: "source".to_string(),
            },
            Predicate::FormatPlacesEdges,
        ] {
            let key = predicate.key();
            let diags = admissibility(&contract(ClauseSeverity::Required, predicate), &embedded);
            assert!(
                diags.is_empty(),
                "`{key}` decides over an embedded member's leaves, got: {diags:?}"
            );
        }
    }

    #[test]
    fn an_extent_clause_bound_to_an_embedded_kind_reads_the_captured_span() {
        // Admissible over an embedded kind now: a composed member's rendered span is
        // captured at emit and rides its row, so the bodyless fence no longer stands in.
        let embedded = Locus::Embedded("citation".to_string());
        let extent = Predicate::Extent {
            unit: ExtentUnit::Lines,
            max: 2,
            whole: false,
        };
        assert!(
            admissibility(
                &contract(ClauseSeverity::Required, extent.clone()),
                &embedded
            )
            .is_empty(),
            "a captured span makes `extent` decidable over an embedded member",
        );

        let carrier = contract(ClauseSeverity::Required, extent.clone());

        // A member carrying a captured span decides against the bound — over is a finding,
        // within holds — the same algebra a file member's extent runs.
        let mut over = features("over", &[], 0, None);
        over.rendered_lines = Some(3);
        assert!(matches!(
            decide(&carrier, &extent, &over, &[&over], AsRead::authored()),
            Outcome::Violated(_)
        ));
        let mut within = features("within", &[], 0, None);
        within.rendered_lines = Some(2);
        assert!(matches!(
            decide(&carrier, &extent, &within, &[&within], AsRead::authored()),
            Outcome::Holds
        ));

        // A member no format rendered — a layout host read off source — carries no span, so
        // its extent is undecidable rather than a zero read as a pass, the exact defect the
        // capture names. `Indeterminate`, distinct from the `Holds` a real zero would earn.
        let mut unrendered = features("unrendered", &[], 0, None);
        unrendered.rendered_lines = None;
        unrendered.rendered_chars = None;
        assert!(matches!(
            decide(
                &carrier,
                &extent,
                &unrendered,
                &[&unrendered],
                AsRead::authored()
            ),
            Outcome::Indeterminate
        ));
    }

    // ---- the selection grain ----------------------------------------------
    //
    // The same algebra the opt-in selection reaches (`crate::roster`'s cases), over the
    // *universal* binding: a kind's whole member population. The quantifier is the
    // clause's grain, so nothing about the judging is per-selector.

    /// A by-kind selection over `members` (each of kind `kind`), carrying one
    /// required-severity clause — the whole surface a kind's contract declares to bind a
    /// set predicate to its own population.
    fn kind_selection<'a>(
        kind: &'a str,
        members: &'a [Features],
        predicate: Predicate,
    ) -> Selection<'a> {
        Selection {
            selector: Selector::Kind(kind.to_string()),
            clauses: vec![clause(kind, ClauseSeverity::Required, predicate)],
            members: members.iter().map(|features| (kind, features)).collect(),
        }
    }

    #[test]
    fn count_is_whole_grain_over_a_by_kind_selection() {
        // The kind's population *is* the selection, so `count` bounds how many members
        // the kind has — one verdict over the set, never one per member.
        let members = [
            features("plan", &[], 1, None),
            features("ship", &[], 1, None),
        ];
        assert!(
            judge(&[kind_selection(
                "skill",
                &members,
                Predicate::Count { min: 1, max: 2 }
            )])
            .is_empty(),
            "two members inside a [1, 2] band is clean"
        );

        let diags = judge(&[kind_selection(
            "skill",
            &members,
            Predicate::Count { min: 1, max: 1 },
        )]);
        assert_eq!(diags.len(), 1, "one finding for the set, got: {diags:?}");
        assert_eq!(diags[0].severity, Severity::Error);
        assert_eq!(diags[0].rule, "skill.count");
        assert_eq!(diags[0].artifact, "skill");
        assert!(diags[0].message.contains("kind `skill`"));
        assert!(diags[0].message.contains("[1, 1]"));
        assert!(diags[0].message.contains("plan") && diags[0].message.contains("ship"));
    }

    #[test]
    fn an_empty_by_kind_selection_fires_its_count_floor() {
        // The case the member-grain loop structurally cannot reach: with no members
        // there is no artifact to iterate, yet a `count` floor of one is exactly what a
        // kind declares to demand the population exist.
        let diags = judge(&[kind_selection(
            "skill",
            &[],
            Predicate::Count { min: 1, max: 9 },
        )]);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.count");
        assert!(diags[0].message.contains("selects 0 member(s)"));
    }

    #[test]
    fn unique_is_whole_grain_over_a_by_kind_selection() {
        let shared = [
            features("plan", &[("model", scalar("opus"))], 1, None),
            features("ship", &[("model", scalar("opus"))], 1, None),
        ];
        let diags = judge(&[kind_selection(
            "skill",
            &shared,
            Predicate::Unique {
                field: "model".to_string(),
            },
        )]);
        assert_eq!(diags.len(), 1, "one finding per shared value");
        assert_eq!(diags[0].rule, "skill.unique.model");
        assert!(diags[0].message.contains("opus"));
        assert!(diags[0].message.contains("plan") && diags[0].message.contains("ship"));

        let distinct = [
            features("plan", &[("model", scalar("opus"))], 1, None),
            features("ship", &[("model", scalar("sonnet"))], 1, None),
        ];
        assert!(
            judge(&[kind_selection(
                "skill",
                &distinct,
                Predicate::Unique {
                    field: "model".to_string(),
                },
            )])
            .is_empty()
        );
    }

    #[test]
    fn unique_refuses_a_non_scalar_field_rather_than_passing_over_it() {
        // A container has no whole value to collide on, so `values` contributed none and
        // the clause exited 0 — invariant 6's silent pass. The outcome is loud:
        // one finding per carrying member, naming the member, the field and the kind, and
        // no reading picked. The scalar declarer beside them is untouched: it collides
        // with nobody, so it draws nothing.
        let listed = [
            features("plan", &[("model", json!(["opus", "sonnet"]))], 1, None),
            features("ship", &[("model", json!(["haiku"]))], 1, None),
            features("draft", &[("model", scalar("opus"))], 1, None),
        ];
        let diags = judge(&[kind_selection(
            "skill",
            &listed,
            Predicate::Unique {
                field: "model".to_string(),
            },
        )]);
        assert_eq!(
            diags.len(),
            2,
            "one finding per list-carrying member, got: {diags:?}"
        );
        assert!(diags.iter().all(|d| d.rule == "skill.unique.model"));
        assert!(
            diags
                .iter()
                .all(|d| d.message.contains("list") && d.message.contains("not defined")),
            "each finding names the kind and refuses, got: {diags:?}"
        );
        assert!(
            diags.iter().any(|d| d.message.contains("plan"))
                && diags.iter().any(|d| d.message.contains("ship")),
            "each carrying member is named by its own finding, got: {diags:?}"
        );

        // A map reaches the same refusal — it projects no contents any predicate reads,
        // so it carries no candidate reading either.
        let mapped = [features(
            "plan",
            &[("model", json!({"id": "opus"}))],
            1,
            None,
        )];
        let diags = judge(&[kind_selection(
            "skill",
            &mapped,
            Predicate::Unique {
                field: "model".to_string(),
            },
        )]);
        assert_eq!(diags.len(), 1, "got: {diags:?}");
        assert!(diags[0].message.contains("map"), "got: {diags:?}");

        // The severity is the clause's own declaration, not the judge's taste — the
        // refusal rides `Diagnostic::from_clause` like every other set finding.
        let advisory = Selection {
            selector: Selector::Kind("skill".to_string()),
            clauses: vec![clause(
                "skill",
                ClauseSeverity::Advisory,
                Predicate::Unique {
                    field: "model".to_string(),
                },
            )],
            members: listed.iter().map(|f| ("skill", f)).collect(),
        };
        let diags = judge(&[advisory]);
        assert_eq!(diags.len(), 2, "got: {diags:?}");
        assert!(
            diags.iter().all(|d| d.severity == Severity::Warn),
            "an advisory `unique` warns rather than blocks, got: {diags:?}"
        );
    }

    #[test]
    fn membership_draws_a_by_kind_selections_allowed_set_from_an_opt_in_selection() {
        // The two selectors meet: the constrained selection is a kind's population, the
        // set its values are drawn from is a requirement's opt-in selection. `target`
        // resolves off the sibling selections, so neither binding needs to know the
        // other's machinery.
        let skills = [
            features("plan", &[("model", scalar("opus"))], 1, None),
            features("ship", &[("model", scalar("gpt"))], 1, None),
        ];
        let approved = [features(
            "approved-a",
            &[("model", scalar("opus"))],
            1,
            None,
        )];
        let selections = [
            kind_selection(
                "skill",
                &skills,
                Predicate::Membership {
                    field: "model".to_string(),
                    target: "approved-model".to_string(),
                },
            ),
            Selection {
                selector: Selector::OptIn("approved-model".to_string()),
                clauses: Vec::new(),
                members: approved.iter().map(|f| ("manifest", f)).collect(),
            },
        ];
        let diags = judge(&selections);
        assert_eq!(diags.len(), 1, "only `gpt` is outside the derived set");
        assert_eq!(diags[0].rule, "skill.membership.model");
        assert_eq!(diags[0].artifact, "skill");
        assert!(diags[0].message.contains("ship") && diags[0].message.contains("gpt"));
    }

    #[test]
    fn membership_reads_a_list_valued_field_per_element_on_both_sides() {
        // A plural feature decides element-wise: the satisfiers' lists flatten into the
        // allowed set alongside a scalar satisfier's value, each of a member's own
        // elements is checked against it, and every out-of-set element is its own
        // finding naming the element it indicts.
        let skills = [
            features(
                "plan",
                &[("models", json!(["opus", "gpt", "llama"]))],
                1,
                None,
            ),
            features("ship", &[("models", json!(["opus", "haiku"]))], 1, None),
        ];
        let approved = [
            features(
                "approved-list",
                &[("models", json!(["opus", "haiku"]))],
                1,
                None,
            ),
            features("approved-scalar", &[("models", scalar("sonnet"))], 1, None),
        ];
        let selections = [
            kind_selection(
                "skill",
                &skills,
                Predicate::Membership {
                    field: "models".to_string(),
                    target: "approved-model".to_string(),
                },
            ),
            Selection {
                selector: Selector::OptIn("approved-model".to_string()),
                clauses: Vec::new(),
                members: approved.iter().map(|f| ("manifest", f)).collect(),
            },
        ];
        let diags = judge(&selections);
        assert_eq!(
            diags.len(),
            2,
            "one finding per out-of-set element of `plan`, none for the wholly drawn `ship`"
        );
        assert!(
            diags
                .iter()
                .all(|d| d.rule == "skill.membership.models" && d.message.contains("plan")),
            "each finding names the member carrying the element"
        );
        assert!(diags[0].message.contains("gpt") && diags[1].message.contains("llama"));
    }

    #[test]
    fn kind_is_each_grain_over_a_by_kind_selection() {
        // The narrowing clause over a selection whose members are all of the kind it
        // names holds of every one; naming another kind indicts every member, one
        // finding each.
        let members = [
            features("plan", &[], 1, None),
            features("ship", &[], 1, None),
        ];
        assert!(
            judge(&[kind_selection(
                "skill",
                &members,
                Predicate::Kind {
                    kind: "skill".to_string()
                }
            )])
            .is_empty()
        );

        let diags = judge(&[kind_selection(
            "skill",
            &members,
            Predicate::Kind {
                kind: "rule".to_string(),
            },
        )]);
        assert_eq!(diags.len(), 2, "each grain: one finding per member");
        assert!(diags.iter().all(|d| d.rule == "skill.kind"));
        assert!(diags[0].message.contains("`plan` is kind `skill`"));
    }

    #[test]
    fn a_selection_clause_carries_its_own_severity_and_guidance() {
        // The engine never decides error-versus-warning here either: an advisory set
        // clause reports, and its colocated guidance rides the violation.
        let mut selection = kind_selection("skill", &[], Predicate::Count { min: 1, max: 9 });
        selection.clauses[0].severity = ClauseSeverity::Advisory;
        selection.clauses[0].guidance = Some("ship at least one skill".to_string());
        let diags = judge(&[selection]);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].severity, Severity::Warn);
        assert!(!any_error(&diags));
        assert_eq!(
            diags[0].guidance.as_deref(),
            Some("ship at least one skill")
        );
    }

    #[test]
    fn a_member_grain_clause_on_a_selection_is_left_to_validate() {
        // The two judges split one contract: `judge` reads the clauses that range over
        // the selection and leaves the rest to `validate`, so a kind's whole contract
        // can ride the selection without double-reporting the member-grain half.
        let members = [features("plan", &[], 1, None)];
        let mut selection = kind_selection(
            "skill",
            &members,
            Predicate::Required {
                field: "model".to_string(),
            },
        );
        assert!(judge(std::slice::from_ref(&selection)).is_empty());

        // …and the member-grain judge is the mirror image: it skips the set clause.
        selection.clauses[0].predicate = Predicate::Count { min: 9, max: 9 };
        assert!(
            validate(
                &contract(
                    ClauseSeverity::Required,
                    Predicate::Count { min: 9, max: 9 }
                ),
                &members,
            )
            .is_empty(),
            "`validate` sees one member of the selection at a time — the set clause is \
             not its verdict to reach"
        );
    }

    #[test]
    fn every_predicate_is_judged_at_exactly_one_grain() {
        // The honest bound, whole: a predicate either ranges over the selection — where
        // `judge`/`crate::graph::degree` decide it and this per-member table must stay
        // out of the way — or it reaches a verdict here. A predicate that did neither
        // would read as a green pass it never ran.
        let demo = features("demo", &[("model", scalar("opus"))], 1, Some("demo"));
        for predicate in set_predicates() {
            assert!(
                predicate.ranges_over_selection(),
                "`{}` is judged over a selection",
                predicate.key()
            );
            assert!(
                matches!(
                    decide(
                        &contract(ClauseSeverity::Required, predicate.clone()),
                        &predicate,
                        &demo,
                        &[&demo],
                        AsRead::authored(),
                    ),
                    Outcome::Indeterminate
                ),
                "`{}` must not answer at the member grain — its selection is not one member",
                predicate.key()
            );
        }
    }

    #[test]
    fn no_admissible_predicate_reaches_indeterminate_at_conformance() {
        // The member-grain vocabulary, whole. Every predicate an admissible contract can
        // carry must reach a verdict over this projection; the set predicates are judged
        // over their selection instead (above), and the fenced one never reaches
        // conformance at all.
        let demo = features("demo", &[("model", scalar("opus"))], 1, Some("demo"));

        // Each predicate is judged inside a contract that also declares `model` — the demo's
        // one key. It is inert for every predicate but `closed-keys`, whose allow-list is
        // its siblings: alone it would be the vacuous clause admissibility refuses, which is
        // a fact about the contract rather than the verdict this test is after.
        let declares_model = clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::Required {
                field: "model".to_string(),
            },
        );
        for predicate in member_predicates() {
            let mut carrier = contract(ClauseSeverity::Required, predicate.clone());
            carrier.clauses.push(declares_model.clone());
            assert!(
                inadmissibilities(&predicate, &Locus::Document, &carrier.clauses).is_empty(),
                "`{}` is admissible here — the fenced set is tested above",
                predicate.key()
            );
            assert!(
                !matches!(
                    decide(&carrier, &predicate, &demo, &[&demo], AsRead::authored()),
                    Outcome::Indeterminate
                ),
                "`{}` reached conformance undecided — it would read as a green pass",
                predicate.key()
            );
        }
    }

    #[test]
    fn min_len_fires_only_below_the_bound() {
        let predicate = || Predicate::MinLen {
            field: "description".to_string(),
            min: 5,
        };
        let under = features("demo", &[("description", scalar("hi"))], 1, None);
        assert_eq!(run(predicate(), under).len(), 1);

        let ok = features("demo", &[("description", scalar("plenty"))], 1, None);
        assert!(run(predicate(), ok).is_empty());
    }

    #[test]
    fn enum_fires_off_the_permitted_set() {
        let predicate = || Predicate::Enum {
            field: "status".to_string(),
            values: vec!["draft".to_string(), "active".to_string()],
        };
        let bad = features("demo", &[("status", scalar("retired"))], 1, None);
        assert_eq!(run(predicate(), bad).len(), 1);

        let good = features("demo", &[("status", scalar("active"))], 1, None);
        assert!(run(predicate(), good).is_empty());
    }

    #[test]
    fn deny_fires_on_a_forbidden_value() {
        let predicate = || Predicate::Deny {
            field: "name".to_string(),
            values: vec!["anthropic".to_string(), "claude".to_string()],
        };
        let reserved = features("claude", &[("name", scalar("claude"))], 1, None);
        assert_eq!(run(predicate(), reserved).len(), 1);

        let fine = features("demo", &[("name", scalar("demo"))], 1, None);
        assert!(run(predicate(), fine).is_empty());
    }

    #[test]
    fn forbidden_keys_fire_once_per_present_key() {
        let predicate = || Predicate::ForbiddenKeys {
            keys: vec!["globs".to_string(), "alwaysApply".to_string()],
        };
        let legacy = features(
            "legacy",
            &[
                ("globs", scalar("**/*.rs")),
                ("alwaysApply", scalar("true")),
            ],
            1,
            None,
        );
        let diags = run(predicate(), legacy);
        assert_eq!(diags.len(), 2);
        assert!(diags.iter().all(|d| d.rule == "skill.forbidden-keys"));

        let clean = features("clean", &[("name", scalar("clean"))], 1, None);
        assert!(run(predicate(), clean).is_empty());
    }

    #[test]
    fn allowed_chars_fires_on_a_character_outside_the_set() {
        let predicate = || Predicate::AllowedChars {
            field: "name".to_string(),
            charset: slug_charset(),
        };
        let shouty = features("Demo_1", &[("name", scalar("Demo_1"))], 1, None);
        let diags = run(predicate(), shouty);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.allowed-chars.name");
        // The offending characters, deduped and sorted, ride in the message.
        assert!(diags[0].message.contains('D'));
        assert!(diags[0].message.contains('_'));

        let slug = features("demo-1", &[("name", scalar("demo-1"))], 1, None);
        assert!(run(predicate(), slug).is_empty());
    }

    #[test]
    fn allowed_chars_negated_refuses_the_listed_characters_and_leading_governs_the_first() {
        let colon = || Predicate::AllowedChars {
            field: "name".to_string(),
            charset: Charset {
                ranges: Vec::new(),
                chars: BTreeSet::from([':']),
                negated: true,
                position: CharPosition::Every,
            },
        };
        let dash = || Predicate::AllowedChars {
            field: "name".to_string(),
            charset: Charset {
                ranges: Vec::new(),
                chars: BTreeSet::from(['-']),
                negated: true,
                position: CharPosition::Leading,
            },
        };
        let named = |name: &str| features(name, &[("name", scalar(name))], 1, None);

        let diags = run(colon(), named("my:reviewer"));
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains(':'));
        assert!(run(colon(), named("reviewer-v2")).is_empty());

        let diags = run(dash(), named("-reviewer"));
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("leads with"));
        assert!(run(dash(), named("reviewer-v2")).is_empty());
        assert!(run(dash(), named("")).is_empty());
    }

    #[test]
    fn glob_valid_fires_once_per_unparseable_glob_and_passes_valid_brace_globs() {
        let predicate = || Predicate::GlobValid {
            field: "paths".to_string(),
        };

        // A list whose entries are two unparseable globs (each an unclosed `[`) and
        // one valid one: one finding per broken entry, none for the valid one.
        let broken = features(
            "demo",
            &[("paths", json!(["src/**/*.rs", "[", "a[b"]))],
            1,
            None,
        );
        let diags = run(predicate(), broken);
        assert_eq!(diags.len(), 2, "one finding per unparseable glob");
        assert!(diags.iter().all(|d| d.rule == "skill.glob-valid.paths"));

        // Brace expansion is in scope — a valid `{a,b}` alternation passes.
        let valid = features(
            "demo",
            &[("paths", json!(["src/**/*.{rs,toml}", "docs/*.md"]))],
            1,
            None,
        );
        assert!(run(predicate(), valid).is_empty());

        // A lone scalar is read as a single glob — a broken one fires.
        let scalar_bad = features("demo", &[("paths", scalar("["))], 1, None);
        assert_eq!(run(predicate(), scalar_bad).len(), 1);

        // An absent field is the `required` clause's concern, not this one's.
        let absent = features("demo", &[], 1, None);
        assert!(run(predicate(), absent).is_empty());

        // A whitespace-padded glob is now judged trimmed: the shared extractor's
        // trim semantics apply, so a valid glob with padding is trimmed to its valid core.
        // Before consolidation, field_globs returned untrimmed strings, and a glob like
        // `"  src/**/*.rs  "` (padded valid pattern) might fail differently than after trimming.
        // This test pins the new behavior: padded globs are trimmed before validation.
        let padded_valid = features(
            "demo",
            &[("paths", json!(["  src/**/*.rs  ", "  docs/*.md  "]))],
            1,
            None,
        );
        assert!(
            run(predicate(), padded_valid).is_empty(),
            "padded valid globs pass after trimming"
        );

        // A padded unparseable glob still fails after trimming, but the failure is on the trimmed value.
        let padded_invalid = features("demo", &[("paths", json!(["  [  "]))], 1, None);
        assert_eq!(
            run(predicate(), padded_invalid).len(),
            1,
            "padded invalid glob fails on trimmed value"
        );
    }

    #[test]
    fn extent_each_grain_fires_only_past_the_budget() {
        let predicate = || Predicate::Extent {
            unit: ExtentUnit::Lines,
            max: 500,
            whole: false,
        };
        // The `features` helper mirrors its line count into the rendered extent.
        let long = features("demo", &[], 501, None);
        assert_eq!(run(predicate(), long).len(), 1);

        // Exactly at the bound is "at most max" — it holds.
        let at_bound = features("demo", &[], 500, None);
        assert!(run(predicate(), at_bound).is_empty());
    }

    #[test]
    fn must_define_fires_when_the_marker_is_absent() {
        let predicate = || Predicate::MustDefine {
            marker: "disable-model-invocation".to_string(),
        };
        let missing = features("demo", &[("name", scalar("demo"))], 1, None);
        assert_eq!(run(predicate(), missing).len(), 1);

        let defined = features(
            "demo",
            &[("disable-model-invocation", scalar("true"))],
            1,
            None,
        );
        assert!(run(predicate(), defined).is_empty());
    }

    #[test]
    fn name_matches_dir_fires_on_a_mismatch() {
        let mismatch = features("demo", &[("name", scalar("demo"))], 1, Some("other"));
        let diags = run(Predicate::NameMatchesDir, mismatch);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.name-matches-dir");

        let aligned = features("demo", &[("name", scalar("demo"))], 1, Some("demo"));
        assert!(run(Predicate::NameMatchesDir, aligned).is_empty());
    }

    #[test]
    fn unique_name_fires_for_each_colliding_artifact() {
        let a = features("dup", &[("name", scalar("dup"))], 1, None);
        let b = features("dup", &[("name", scalar("dup"))], 1, None);
        let c = features("solo", &[("name", scalar("solo"))], 1, None);
        let diags = validate(
            &contract(ClauseSeverity::Required, Predicate::UniqueName),
            &[a, b, c],
        );
        // Both `dup` artifacts report; `solo` does not.
        assert_eq!(diags.len(), 2);
        assert!(diags.iter().all(|d| d.artifact == "dup"));
    }

    #[test]
    fn require_sections_fires_per_missing_heading_and_is_silent_when_all_present() {
        let predicate = || Predicate::RequireSections {
            sections: vec!["Usage".to_string(), "Examples".to_string()],
        };

        // One finding per named section with no matching heading.
        let missing = features_with_headings("demo", &["Usage"]);
        let diags = run(predicate(), missing);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.require-sections");
        assert_eq!(diags[0].artifact, "demo");
        assert!(diags[0].message.contains("Examples"));

        // Every named heading present (order and extras are irrelevant): silent.
        let complete = features_with_headings("demo", &["Examples", "Intro", "Usage"]);
        assert!(run(predicate(), complete).is_empty());
    }

    #[test]
    fn dependency_exists_is_inadmissible() {
        // `dependency-exists` is held back — it names no decidable reference
        // syntax or extractor, so a hand-authored clause must fail admissibility
        // loudly rather than silently decide `Indeterminate`.
        let held = contract(ClauseSeverity::Required, Predicate::DependencyExists);
        let diags = admissibility(&held, &Locus::Document);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.dependency-exists");
        assert_eq!(diags[0].severity, Severity::Error);
        // The finding names the contract it indicts.
        assert_eq!(diags[0].artifact, "skill");
        assert!(any_error(&diags));

        // A clause's declared severity is irrelevant: it is inadmissible even
        // when marked advisory, because an inadmissible contract cannot be used.
        let advisory = contract(ClauseSeverity::Advisory, Predicate::DependencyExists);
        assert_eq!(admissibility(&advisory, &Locus::Document).len(), 1);
    }

    #[test]
    fn an_empty_enum_clause_is_inadmissible() {
        // A clause that lists no values can never decide anything — vacuous, so
        // the contract carrying it fails admissibility (an error, exit non-zero).
        let empty_enum = contract(
            ClauseSeverity::Required,
            Predicate::Enum {
                field: "status".to_string(),
                values: Vec::new(),
            },
        );
        let diags = admissibility(&empty_enum, &Locus::Document);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].rule, "skill.enum.status");
        assert_eq!(diags[0].severity, Severity::Error);
        // The finding names the contract it indicts.
        assert_eq!(diags[0].artifact, "skill");
        assert!(any_error(&diags));
    }

    #[test]
    fn an_empty_list_clause_of_every_list_kind_is_inadmissible() {
        // Each list-bearing predicate is inadmissible when its list is empty; the
        // finding's `rule` names the offending clause under the address a real lock
        // stamps it with — the field segment included, where the predicate names one.
        for (predicate, address) in [
            (
                Predicate::Deny {
                    field: "name".to_string(),
                    values: Vec::new(),
                },
                "deny.name",
            ),
            (
                Predicate::ForbiddenKeys { keys: Vec::new() },
                "forbidden-keys",
            ),
            (
                Predicate::RequireSections {
                    sections: Vec::new(),
                },
                "require-sections",
            ),
            // A `type` over no kinds is the same vacuity: no value the lattice can
            // carry satisfies it, so it admits nothing at any locus.
            (
                Predicate::Type {
                    field: "keywords".to_string(),
                    kinds: BTreeSet::new(),
                },
                "type.keywords",
            ),
        ] {
            let diags = admissibility(
                &contract(ClauseSeverity::Required, predicate),
                &Locus::Document,
            );
            assert_eq!(
                diags.len(),
                1,
                "{address} with an empty list should fire once"
            );
            assert_eq!(diags[0].rule, format!("skill.{address}"));
            assert_eq!(diags[0].severity, Severity::Error);
        }
    }

    #[test]
    fn a_well_formed_contract_is_admissible() {
        // Non-empty lists, and the non-list primitives, carry nothing for
        // admissibility to reject — the multi-clause representative is admissible.
        let clauses = vec![
            clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::Enum {
                    field: "status".to_string(),
                    values: vec!["draft".to_string(), "active".to_string()],
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::Deny {
                    field: "name".to_string(),
                    values: vec!["claude".to_string()],
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::ForbiddenKeys {
                    keys: vec!["globs".to_string()],
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Advisory,
                Predicate::RequireSections {
                    sections: vec!["Usage".to_string()],
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::Required {
                    field: "name".to_string(),
                },
            ),
            clause("skill", ClauseSeverity::Required, Predicate::NameMatchesDir),
        ];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };
        assert!(admissibility(&contract, &Locus::Document).is_empty());
    }

    #[test]
    fn declared_severity_maps_required_to_error_and_advisory_to_warn() {
        let violating = features("demo", &[], 1, None);
        let predicate = || Predicate::Required {
            field: "name".to_string(),
        };

        let required = validate(
            &contract(ClauseSeverity::Required, predicate()),
            std::slice::from_ref(&violating),
        );
        assert_eq!(required[0].severity, Severity::Error);

        let advisory = validate(
            &contract(ClauseSeverity::Advisory, predicate()),
            std::slice::from_ref(&violating),
        );
        assert_eq!(advisory[0].severity, Severity::Warn);
    }

    #[test]
    fn an_all_advisory_run_yields_no_error() {
        // Every clause advisory; the artifact violates all of them.
        let clauses = vec![
            clause(
                "skill",
                ClauseSeverity::Advisory,
                Predicate::Required {
                    field: "name".to_string(),
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Advisory,
                Predicate::Extent {
                    unit: ExtentUnit::Lines,
                    max: 10,
                    whole: false,
                },
            ),
        ];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };
        let violating = features("demo", &[], 99, None);

        let diags = validate(&contract, std::slice::from_ref(&violating));
        assert_eq!(diags.len(), 2);
        assert!(diags.iter().all(|d| d.severity == Severity::Warn));
        // The whole point of `advisory`: it reports without blocking the gate.
        assert!(!any_error(&diags));
    }

    #[test]
    fn a_conforming_artifact_against_a_multi_clause_contract_is_clean() {
        let clauses = vec![
            clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::Required {
                    field: "name".to_string(),
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::MaxLen {
                    field: "name".to_string(),
                    max: 64,
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::AllowedChars {
                    field: "name".to_string(),
                    charset: slug_charset(),
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::ForbiddenKeys {
                    keys: vec!["globs".to_string()],
                },
            ),
            clause(
                "skill",
                ClauseSeverity::Advisory,
                Predicate::Extent {
                    unit: ExtentUnit::Lines,
                    max: 500,
                    whole: false,
                },
            ),
            clause("skill", ClauseSeverity::Required, Predicate::NameMatchesDir),
        ];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };
        let conforming = features("demo", &[("name", scalar("demo"))], 12, Some("demo"));

        assert!(validate(&contract, std::slice::from_ref(&conforming)).is_empty());
    }

    #[test]
    fn when_guard_enum_matches_and_body_evaluates() {
        let clauses = vec![clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::When {
                guard: Box::new(Predicate::Enum {
                    field: "status".to_string(),
                    values: vec!["active".to_string(), "pending".to_string()],
                }),
                body: vec![clause(
                    "skill",
                    ClauseSeverity::Required,
                    Predicate::Required {
                        field: "description".to_string(),
                    },
                )],
            },
        )];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };

        // Guard matches ("active"), body evaluates, description missing fires.
        let artifact = features("demo", &[("status", scalar("active"))], 1, None);
        let diags = validate(&contract, std::slice::from_ref(&artifact));
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "required field `description` is absent");

        // Guard doesn't match ("inactive"), body skipped, no firing.
        let artifact = features("demo", &[("status", scalar("inactive"))], 1, None);
        assert!(validate(&contract, std::slice::from_ref(&artifact)).is_empty());

        // Guard matches and description present, body satisfied.
        let artifact = features(
            "demo",
            &[
                ("status", scalar("pending")),
                ("description", scalar("A description")),
            ],
            1,
            None,
        );
        assert!(validate(&contract, std::slice::from_ref(&artifact)).is_empty());
    }

    #[test]
    fn when_body_guidance_rides_the_violation_it_teaches() {
        // The finding is filed under the enclosing `when` clause's label, so without
        // the violation carrying it out, the body clause's colocated teaching — the
        // sentence that explains what actually failed — reaches nobody.
        let mut guarded = clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::Required {
                field: "description".to_string(),
            },
        );
        guarded.guidance = Some("an active skill documents itself".to_string());
        let unguarded = clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::Required {
                field: "summary".to_string(),
            },
        );
        let mut host = clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::When {
                guard: Box::new(Predicate::Enum {
                    field: "status".to_string(),
                    values: vec!["active".to_string()],
                }),
                body: vec![guarded, unguarded],
            },
        );
        host.guidance = Some("the host's counsel".to_string());
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses: vec![host],
        };

        let artifact = features("demo", &[("status", scalar("active"))], 1, None);
        let diags = validate(&contract, std::slice::from_ref(&artifact));
        assert_eq!(diags.len(), 2);

        let described = diags
            .iter()
            .find(|d| d.message.contains("description"))
            .expect("the body clause over `description` fires");
        assert_eq!(
            described.guidance.as_deref(),
            Some("an active skill documents itself"),
            "the body clause's own guidance rides its violation"
        );

        let summarized = diags
            .iter()
            .find(|d| d.message.contains("summary"))
            .expect("the body clause over `summary` fires");
        assert_eq!(
            summarized.guidance.as_deref(),
            Some("the host's counsel"),
            "a body clause declaring none falls back to the host clause's"
        );
    }

    #[test]
    fn when_guard_type_matches_and_body_evaluates() {
        let clauses = vec![clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::When {
                guard: Box::new(Predicate::Type {
                    field: "config".to_string(),
                    kinds: BTreeSet::from([ValueType::Map]),
                }),
                body: vec![clause(
                    "skill",
                    ClauseSeverity::Required,
                    Predicate::Required {
                        field: "key".to_string(),
                    },
                )],
            },
        )];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };

        // Guard matches (map), body evaluates, key missing fires.
        let artifact = features("demo", &[("config", json!({}))], 1, None);
        let diags = validate(&contract, std::slice::from_ref(&artifact));
        assert_eq!(diags.len(), 1);
        assert!(diags[0].message.contains("key"));

        // Guard doesn't match (string), body skipped, no firing.
        let artifact = features("demo", &[("config", scalar("not a map"))], 1, None);
        assert!(validate(&contract, std::slice::from_ref(&artifact)).is_empty());

        // Guard matches and key present, body satisfied.
        let artifact = features(
            "demo",
            &[
                ("config", json!({"key": "value"})),
                ("key", scalar("value")),
            ],
            1,
            None,
        );
        assert!(validate(&contract, std::slice::from_ref(&artifact)).is_empty());
    }

    #[test]
    fn when_guard_field_absent_is_silent() {
        let clauses = vec![clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::When {
                guard: Box::new(Predicate::Enum {
                    field: "status".to_string(),
                    values: vec!["active".to_string()],
                }),
                body: vec![clause(
                    "skill",
                    ClauseSeverity::Required,
                    Predicate::Required {
                        field: "description".to_string(),
                    },
                )],
            },
        )];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };

        // Guard field absent: guard doesn't locate any element, body is silent.
        let artifact = features("demo", &[], 1, None);
        assert!(validate(&contract, std::slice::from_ref(&artifact)).is_empty());
    }

    #[test]
    fn when_guard_non_enum_type_is_silent() {
        let clauses = vec![clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::When {
                guard: Box::new(Predicate::Required {
                    field: "status".to_string(),
                }),
                body: vec![clause(
                    "skill",
                    ClauseSeverity::Required,
                    Predicate::Required {
                        field: "description".to_string(),
                    },
                )],
            },
        )];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };

        // Guard is neither Enum nor Type: membership always fails, body is silent.
        let artifact = features("demo", &[("status", scalar("active"))], 1, None);
        assert!(validate(&contract, std::slice::from_ref(&artifact)).is_empty());
    }

    #[test]
    fn when_guard_with_empty_enum_is_inadmissible() {
        let clauses = vec![clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::When {
                guard: Box::new(Predicate::Enum {
                    field: "status".to_string(),
                    values: Vec::new(),
                }),
                body: vec![clause(
                    "skill",
                    ClauseSeverity::Required,
                    Predicate::Required {
                        field: "description".to_string(),
                    },
                )],
            },
        )];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };

        let diags = admissibility(&contract, &Locus::Document);
        assert_eq!(
            diags.len(),
            1,
            "when guard with empty enum should fire once, got: {diags:?}"
        );
        assert!(
            diags[0].message.contains("enum"),
            "message should mention enum"
        );
        assert!(
            diags[0].message.contains("no values"),
            "message should mention no values"
        );
    }

    #[test]
    fn the_root_admits_an_each_grain_extent_and_a_loads_guard_over_it_and_no_other_member_grain() {
        let extent = || Predicate::Extent {
            unit: ExtentUnit::Characters,
            max: 40_000,
            whole: false,
        };
        let root = |predicate: Predicate| {
            admissibility(
                &Contract {
                    name: "root".to_string(),
                    guidance: None,
                    clauses: vec![clause("root", ClauseSeverity::Advisory, predicate)],
                },
                &Locus::Root,
            )
        };
        assert!(root(extent()).is_empty());
        let guarded = Predicate::When {
            guard: Box::new(Predicate::Loads {
                moment: LoadMoment::OnDemand,
            }),
            body: vec![clause("root", ClauseSeverity::Advisory, extent())],
        };
        assert!(root(guarded).is_empty());

        let guarded_field = Predicate::When {
            guard: Box::new(Predicate::Loads {
                moment: LoadMoment::OnDemand,
            }),
            body: vec![clause(
                "root",
                ClauseSeverity::Advisory,
                Predicate::Required {
                    field: "description".to_string(),
                },
            )],
        };
        assert_eq!(
            root(guarded_field).len(),
            1,
            "a field clause names no schema"
        );
        let enum_guarded = Predicate::When {
            guard: Box::new(Predicate::Enum {
                field: "status".to_string(),
                values: vec!["active".to_string()],
            }),
            body: vec![clause("root", ClauseSeverity::Advisory, extent())],
        };
        assert!(
            !root(enum_guarded).is_empty(),
            "a field guard names no schema"
        );
    }

    #[test]
    fn when_body_with_empty_enum_is_inadmissible() {
        let clauses = vec![clause(
            "skill",
            ClauseSeverity::Required,
            Predicate::When {
                guard: Box::new(Predicate::Enum {
                    field: "status".to_string(),
                    values: vec!["active".to_string()],
                }),
                body: vec![clause(
                    "skill",
                    ClauseSeverity::Required,
                    Predicate::Enum {
                        field: "type".to_string(),
                        values: Vec::new(),
                    },
                )],
            },
        )];
        let contract = Contract {
            name: "skill".to_string(),
            guidance: None,
            clauses,
        };

        let diags = admissibility(&contract, &Locus::Document);
        assert_eq!(
            diags.len(),
            1,
            "when body with empty enum should fire once, got: {diags:?}"
        );
        assert!(
            diags[0].message.contains("enum"),
            "message should mention enum"
        );
        assert!(
            diags[0].message.contains("no values"),
            "message should mention no values"
        );
    }

    /// The `when` predicate whose guard is a live `enum` over each `agents[*].model` — an
    /// each-grain guard, so its body binds at the element — and whose body is the one
    /// clause under test beside an inert `optional` over `model` — the shape the body
    /// fence ranges over.
    ///
    /// The sibling is there for `closed-keys` alone, whose allow-list is its siblings'
    /// declared keys: alone in a body it would be the vacuous clause admissibility
    /// refuses, which is a fact about the contract rather than the fence under test.
    /// `optional` holds over every projection, so it is inert for every other predicate.
    fn when_over(body_predicate: Predicate) -> Predicate {
        Predicate::When {
            guard: Box::new(Predicate::Enum {
                field: "agents[*].model".to_string(),
                values: vec!["opus".to_string()],
            }),
            body: vec![
                clause("skill", ClauseSeverity::Required, body_predicate),
                clause(
                    "skill",
                    ClauseSeverity::Required,
                    Predicate::Optional {
                        field: "model".to_string(),
                    },
                ),
            ],
        }
    }

    #[test]
    fn when_body_refuses_a_set_predicate() {
        // A `when` body binds at the element the guard locates, and a selection
        // predicate has no element to range over: evaluating one there would narrow a
        // selection by a field value, which is an each-grain clause over that
        // selection, never a second selector. Unfenced it reached `decide`'s
        // indeterminate arm and the clause passed judged by nobody.
        for predicate in set_predicates() {
            let key = predicate.key();
            let diags = admissibility(
                &contract(ClauseSeverity::Required, when_over(predicate)),
                &Locus::Document,
            );
            assert_eq!(
                diags.len(),
                1,
                "`{key}` in a `when` body should fire once, got: {diags:?}"
            );
            assert_eq!(
                diags[0].severity,
                Severity::Error,
                "`{key}`: an inadmissible contract fails the run"
            );
            assert!(
                diags[0].message.contains(&format!("`{key}`")),
                "`{key}`: the message must name the predicate, got: {}",
                diags[0].message
            );
            assert!(
                diags[0].message.contains("`when` guard's body"),
                "`{key}`: the message must say where a set predicate does bind, got: {}",
                diags[0].message
            );
        }
    }

    #[test]
    fn a_when_body_refuses_reached_from_by_name() {
        let reached_from = set_predicates()
            .into_iter()
            .find(|predicate| matches!(predicate, Predicate::ReachedFrom { .. }))
            .expect("the set bank samples `reached-from`");
        let refusals = inadmissibilities(&when_over(reached_from), &Locus::Document, &[]);
        assert!(
            refusals
                .iter()
                .any(|message| message.contains("`reached-from`")
                    && message.contains("`when` guard's body")),
            "a `when` body must refuse `reached-from` by name, got: {refusals:?}"
        );
    }

    /// Whether [`decide`]'s indeterminate arm is the one that answers `predicate` — the
    /// arm that reaches no verdict over any member whatever its features carry, and
    /// whose silence [`evaluate`]'s floor swallows.
    ///
    /// Exhaustive on purpose, and half the pin behind that floor's "unreachable on an
    /// admissible run" claim: a new predicate does not compile until its author says
    /// which side of this line it falls on, and the test below holds every `true` to a
    /// refusal from [`inadmissibilities`] inside a `when` body.
    fn answered_by_the_indeterminate_arm(predicate: &Predicate) -> bool {
        match predicate {
            Predicate::DependencyExists
            | Predicate::Count { .. }
            | Predicate::Unique { .. }
            | Predicate::Listing { .. }
            | Predicate::Membership { .. }
            | Predicate::Degree { .. }
            | Predicate::ReachedFrom { .. }
            | Predicate::Kind { .. }
            | Predicate::MentionReachable { .. }
            | Predicate::TriggerAgrees { .. }
            | Predicate::Reachable
            | Predicate::Fresh
            | Predicate::LocusDeclared
            | Predicate::EngineMatches
            | Predicate::Resolves
            | Predicate::ImportBacked => true,
            // The one predicate carrying its own grain: the whole-grain budget sums the
            // selection, the each-grain one reads the member in hand.
            Predicate::Extent { whole, .. } => *whole,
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
            | Predicate::RequireSections { .. }
            | Predicate::MustDefine { .. }
            | Predicate::SectionContains { .. }
            | Predicate::NameMatchesDir
            | Predicate::UniqueName
            | Predicate::Unshadowed
            | Predicate::GlobValid { .. }
            | Predicate::FormatPlacesEdges
            | Predicate::Loads { .. }
            | Predicate::When { .. } => false,
        }
    }

    #[test]
    fn when_body_refuses_every_predicate_the_indeterminate_arm_answers() {
        // `evaluate`'s floor reports nothing for an undecided clause, on the claim that
        // no admissible contract can produce one. The claim holds only while every
        // producer of that arm is fenced *wherever it can be written* — the `when` body
        // is the placement that was not, and this is what keeps the next set predicate
        // from re-opening it: the classifier above does not compile until a new variant
        // is placed, and every placement on the `true` side must be refused by name.
        for predicate in set_predicates()
            .into_iter()
            .chain([Predicate::DependencyExists])
        {
            let key = predicate.key();
            assert!(
                answered_by_the_indeterminate_arm(&predicate),
                "`{key}`: the sample banks and the classifier disagree"
            );
            let refusals = inadmissibilities(&when_over(predicate), &Locus::Document, &[]);
            assert!(
                refusals
                    .iter()
                    .any(|message| message.contains(&format!("`{key}`"))),
                "`{key}` in a `when` body reaches `decide` with no judge and no refusal, \
                 got: {refusals:?}"
            );
        }

        // And the other side of the classifier is the member-grain bank, every one of
        // which `decide` answers — `no_admissible_predicate_reaches_indeterminate_at_conformance`
        // is the assertion, this is only the agreement.
        for predicate in member_predicates() {
            assert!(
                !answered_by_the_indeterminate_arm(&predicate),
                "`{}`: the sample banks and the classifier disagree",
                predicate.key()
            );
        }
    }

    /// Whether the element projection a `when` body binds at — the fields-only view
    /// [`scoped_element_features`] builds — zeroes the feature `predicate`'s judge reads.
    ///
    /// The honest bound's third grain, beside [`Predicate::ranges_over_selection`] and
    /// [`answered_by_the_indeterminate_arm`], and exhaustive for the same reason: a new
    /// predicate does not compile until its author says which side of this line it falls
    /// on, and the test below holds every `true` to a refusal naming it and every `false`
    /// to a verdict over that projection.
    fn reads_a_feature_the_element_lacks(predicate: &Predicate) -> bool {
        match predicate {
            Predicate::RequireSections { .. }
            | Predicate::SectionContains { .. }
            | Predicate::NameMatchesDir
            | Predicate::FormatPlacesEdges => true,
            // The each-grain budget reads the span the element has none of; the
            // whole-grain one sums the selection, and is refused in a body as a
            // selection predicate (`when_body_refuses_a_set_predicate`).
            Predicate::Extent { whole, .. } => !*whole,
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
            | Predicate::MustDefine { .. }
            // The element keeps its host's identity and the peer slice, so the host's
            // fact is decided correctly — reported once per element, which is a
            // multiplicity question rather than a feature the element lacks.
            | Predicate::UniqueName
            | Predicate::Unshadowed
            | Predicate::GlobValid { .. }
            | Predicate::DependencyExists
            | Predicate::Count { .. }
            | Predicate::Unique { .. }
            | Predicate::Listing { .. }
            | Predicate::Membership { .. }
            | Predicate::Degree { .. }
            | Predicate::ReachedFrom { .. }
            | Predicate::Kind { .. }
            | Predicate::MentionReachable { .. }
            | Predicate::TriggerAgrees { .. }
            | Predicate::Reachable
            | Predicate::Fresh
            | Predicate::LocusDeclared
            | Predicate::EngineMatches
            | Predicate::Resolves
            | Predicate::ImportBacked
            | Predicate::Loads { .. }
            | Predicate::When { .. } => false,
        }
    }

    #[test]
    fn when_body_refuses_the_features_an_element_lacks() {
        // The honest bound's third projection. A `when` body binds at the element its
        // guard locates, and `scoped_element_features` carries that element's fields and
        // nothing else: a body clause reading the body, the source directory, the
        // rendered extent or the edge placements decides over the zero — a standing green
        // (`section-contains`, `name-matches-dir`, `format-places-edges`), a cascade
        // indicting every declared section at every matched element (`require-sections`),
        // or the indeterminate arm `evaluate` swallows (`extent`). All five are the same
        // defect, so the fence is one classifier at admissibility: refused by name before
        // any member is judged, while every clause the element *can* decide stays
        // admissible and reaches a verdict there.
        let member = features("demo", &[("model", scalar("opus"))], 1, Some("demo"));
        let element = scoped_element_features(&member, &json!({ "model": "opus" }));
        let mut fenced: Vec<&str> = Vec::new();
        let mut decided: Vec<&str> = Vec::new();

        for predicate in member_predicates() {
            let key = predicate.key();
            // A nested guard is refused one rung above this fence, by its own rule.
            if matches!(predicate, Predicate::When { .. }) {
                continue;
            }
            let refusals = inadmissibilities(&when_over(predicate.clone()), &Locus::Document, &[]);

            if reads_a_feature_the_element_lacks(&predicate) {
                fenced.push(key);
                assert!(
                    refusals
                        .iter()
                        .any(|message| message.contains(&format!("`{key}`"))),
                    "`{key}` in a `when` body decides over a feature the element lacks \
                     with no refusal naming it, got: {refusals:?}"
                );
                continue;
            }

            assert!(
                refusals.is_empty(),
                "`{key}` is decidable at the element binding and must stay admissible \
                 there, got: {refusals:?}"
            );
            let mut carrier = contract(ClauseSeverity::Required, predicate.clone());
            carrier.clauses.push(clause(
                "skill",
                ClauseSeverity::Required,
                Predicate::Optional {
                    field: "model".to_string(),
                },
            ));
            assert!(
                !matches!(
                    decide(
                        &carrier,
                        &predicate,
                        &element,
                        &[&element],
                        AsRead::authored()
                    ),
                    Outcome::Indeterminate
                ),
                "`{key}` reached the element binding undecided — it would read as a green \
                 pass over a feature nothing supplied"
            );
            decided.push(key);
        }

        // Both sides are populated, and the fenced side is the whole class by name: the
        // vacuity bar this pin exists to hold is that neither loop ran over zero.
        assert_eq!(
            fenced,
            vec![
                "extent",
                "require-sections",
                "section-contains",
                "name-matches-dir",
                "format-places-edges",
            ],
            "the fenced class is exactly the features `scoped_element_features` zeroes"
        );
        assert!(
            decided.len() > fenced.len(),
            "the admissible body vocabulary must be the larger half, got: {decided:?}"
        );
    }

    #[test]
    fn a_top_level_guard_binds_its_body_at_the_member_so_a_document_read_decides_there() {
        // A guard over a top-level field locates the member itself, so its body is
        // judged where a top-level clause is: the fence that refuses `extent` under an
        // each-grain guard admits it here, and the verdict reads the member's rendered
        // extent rather than an element's zero.
        let guarded = Predicate::When {
            guard: Box::new(Predicate::Type {
                field: "paths".to_string(),
                kinds: BTreeSet::from([ValueType::List]),
            }),
            body: vec![clause(
                "rule",
                ClauseSeverity::Advisory,
                Predicate::Extent {
                    unit: ExtentUnit::Lines,
                    max: 2,
                    whole: false,
                },
            )],
        };
        assert!(
            inadmissibilities(&guarded, &Locus::Document, &[]).is_empty(),
            "a top-level guard's body binds at the member, where `extent` is decidable"
        );

        let carrier = contract(ClauseSeverity::Advisory, guarded.clone());
        let scoped = features("scoped", &[("paths", json!(["src/**"]))], 3, None);
        let unscoped = features("unscoped", &[], 3, None);
        let decide_at =
            |member: &Features| decide(&carrier, &guarded, member, &[member], AsRead::authored());
        assert!(
            matches!(decide_at(&scoped), Outcome::Violated(_)),
            "the guard holds, so the member's three lines break the two-line bound"
        );
        assert!(
            matches!(decide_at(&unscoped), Outcome::Holds),
            "the guarded field is absent, so the body is silent"
        );
    }
}
