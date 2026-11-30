//! The `Contract` artifact — the decidable artifact-clause algebra.
//!
//! A [`Contract`] is a named set of [`Clause`]s over a **closed** vocabulary of
//! decidable predicates, each carrying an author-declared [`Severity`]. Every live
//! `Contract` is built from the lock's `ClauseRow` family ([`crate::builtin`],
//! [`crate::compose::default_contract_from_rows`]) — there is no hand-authored clause
//! grammar; the SDK's types are the only authoring spelling.
//!
//! There is no arbitrary-code clause: adding a predicate is a deliberate language
//! change, never a per-contract escape hatch.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use crate::drift::{CharsetRow, ClauseRow};
use crate::extract::ValueType;

/// A named set of clauses over the decidable predicate algebra — the type a
/// harness (or one artifact in it) is checked against.
///
/// Not `Eq`: the `range` predicate carries `f64` bounds,
/// and `f64` is only `PartialEq`. Equality is still derived (the tests compare
/// whole contracts), just not the reflexive marker.
#[derive(Debug, Clone, PartialEq)]
pub struct Contract {
    /// Display label for diagnostics — an explicit top-level `name` if present,
    /// else the file stem. A contract's *identity* is its path/role, not this
    /// field, so `name` is never a required input.
    pub name: String,
    /// The clauses, in declaration order. An empty set is a valid (vacuous)
    /// contract — a named shape that asserts nothing.
    pub clauses: Vec<Clause>,
    /// Contract-level **guidance**: best-practice
    /// prose the clauses cannot encode. Like the per-clause
    /// [`guidance`](Clause::guidance) channel it *never gates* — the closed algebra
    /// has no path from prose to a predicate. `None` when the contract authors none.
    pub guidance: Option<String>,
}

/// One clause: a decidable [`Predicate`] plus the [`Severity`] its author
/// declared for it. Pairing the two here is the whole point — `temper` never
/// decides error-vs-warning; the contract does.
///
/// Not `Eq` — its [`Predicate`] may carry `f64` `range` bounds; see [`Contract`].
#[derive(Debug, Clone, PartialEq)]
pub struct Clause {
    /// The clause's **address** — the label emit wrote onto its lock row
    /// ([`clause_label`]), lifted back here verbatim and printed as the `rule` id of
    /// every finding this clause produces. Opaque to the engine: nothing here parses
    /// it, derives it, or disambiguates two clauses that wear the same one — a
    /// collision is a malformed lock, refused before the contract judges anything.
    pub label: String,
    /// Whether a violation of this clause blocks the gate or is merely reported.
    pub severity: Severity,
    /// The decidable predicate this clause asserts over the surface.
    pub predicate: Predicate,
    /// Optional per-clause **guidance** prose — advisory-only best-practice text
    /// kept *out of checks*: it plays no part
    /// in conformance or admissibility. It rides its JSON Schema property's
    /// `description` in the emitted schema, never a validation keyword — taste becomes documentation, never a
    /// squiggle. Absent ⇒ the clause documents nothing.
    pub guidance: Option<String>,
    /// Optional **source** citation — the clause's provenance of taste, a URL plus
    /// retrieval date.
    /// *Preserved metadata*, not a predicate: no gate reads its content, so admitting
    /// it neither adds nor relaxes any check. Absent ⇒ the clause is uncited (every
    /// clause on disk today).
    pub source: Option<String>,
}

/// A clause's compiled **address**, from the columns that identify its row: dot-joined
/// `<owner>.<predicate>[.<field>]`, where `owner` is the kind whose contract carries the
/// clause (a requirement's own clause passes [`requirement_owner`] instead) and `field`
/// is present exactly when the predicate names one.
///
/// Deterministic — a pure function of the row, so the same program emits the same
/// labels — and human-legible, because the author who reads a finding's `rule` id must
/// be able to spell it back into a dial entry. Uniqueness is *not* enforced here: two
/// rows reducing to one label are a malformed lock, refused by admissibility rather
/// than disambiguated with a counter that would renumber every sibling on an insert.
///
/// A row that names no kind and hangs off no requirement is the **root member's**, and
/// passes [`ROOT_OWNER`] — the same owner.predicate.field join a kind clause takes, over
/// the one member that is the whole governed forest. A `when` body's rows pass their
/// host's own label as the owner, so every row on every contract names one; `None` is
/// admitted — it simply omits the segment — but no caller spells it.
///
/// `field` is the row's own field column for every predicate but `when`, whose guard's
/// value set qualifies it — [`when_label_field`] composes that argument.
#[must_use]
pub fn clause_label(owner: Option<&str>, predicate: &str, field: Option<&str>) -> String {
    owner
        .into_iter()
        .chain(std::iter::once(predicate))
        .chain(field)
        .collect::<Vec<_>>()
        .join(".")
}

/// The [`clause_label`] owner segment for a clause the **root member** carries — the
/// harness itself, whose selection is the whole governed forest. The root is one member
/// among many in the label namespace, so a root clause addresses as `root.<predicate>`
/// and dials by that label exactly as a kind's clause does.
pub const ROOT_OWNER: &str = "root";

/// The [`clause_label`] owner segment for a clause attached to a requirement rather
/// than to a kind: `requirement.<name>`, keeping a requirement's demands in the same
/// namespace its other findings already report under.
#[must_use]
pub fn requirement_owner(name: &str) -> String {
    format!("requirement.{name}")
}

/// The [`clause_label`] `field` **argument** for a `when` row: the guard's field
/// qualified by the guard's own value set — `plugins[*].source.source=github`,
/// `type=http+sse+streamable-http+ws` — sorted and `+`-joined after an `=`.
///
/// A `when` row's `field` column is its *guard's* field, so two guards over one field
/// (the `github`/`url`/`npm`/`git-subdir` source forms, the stdio/remote transports)
/// compile one address unless the values that distinguish them are in it: a label is a
/// clause's address and carries every argument that distinguishes the clause
/// (decision 0049). The value set is the discriminator, so it is what the segment adds.
///
/// Composed into the `field` *argument*, never written to the `field` *column*:
/// [`predicate_from_row`] rebuilds the guard from that column, so the column stays the
/// bare field — the column-synthesis route `require-sections` and `section-contains`
/// take (`sdk/src/declarations.ts`, `clauseField`) is closed to `when`.
///
/// The guard's values come from whichever column its predicate spells them in —
/// `values` for an `enum` guard, `value_type` for a `type` guard — both already on the
/// row. A guard predicate carrying neither, or carrying an empty set (a vacuous clause,
/// admissibility's to refuse), qualifies nothing and the segment is the bare field.
///
/// A `loads` guard reads no field, so its predicate key stands where the field would:
/// `memory.when.loads=on-demand`. `None` only where the row names no field and its guard
/// is not one that reads none.
#[must_use]
pub fn when_label_field(row: &ClauseRow) -> Option<String> {
    let field = match (row.field.as_deref(), row.guard_predicate.as_deref()) {
        (Some(field), _) => field,
        (None, Some(guard @ "loads")) => guard,
        (None, _) => return None,
    };
    let values = match row.guard_predicate.as_deref() {
        Some("enum" | "loads") => row.values.as_ref(),
        Some("type") => row.value_type.as_ref(),
        _ => None,
    };
    let set: BTreeSet<&str> = values
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    if set.is_empty() {
        return Some(field.to_string());
    }
    Some(format!(
        "{field}={}",
        set.into_iter().collect::<Vec<_>>().join("+")
    ))
}

/// The [`clause_label`] `field` **argument** for an `allowed-chars` row: the field,
/// qualified after an `=` by the charset's non-default form — `negated`, `leading`, or
/// both `+`-joined — so `name`'s forbidden-colon and no-leading-dash clauses land two
/// addresses rather than one malformed pair. A plain every-character whitelist keeps
/// the bare field. Composed into the argument, never the column, as
/// [`when_label_field`] is.
#[must_use]
pub fn allowed_chars_label_field(row: &ClauseRow) -> Option<String> {
    let field = row.field.as_deref()?;
    let charset = row.charset.as_ref();
    let form: Vec<&str> = [
        charset.and_then(|c| c.position.as_deref()),
        charset
            .and_then(|c| c.negated)
            .filter(|&negated| negated)
            .map(|_| "negated"),
    ]
    .into_iter()
    .flatten()
    .collect();
    if form.is_empty() {
        return Some(field.to_string());
    }
    Some(format!("{field}={}", form.join("+")))
}

/// The author-declared weight of a clause. Replaces the tool-baked error/warn
/// split: the default gate blocks on `Required` clauses only, and a strict CI
/// policy can promote `Advisory` to blocking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Gate-blocking: a violation fails the run.
    Required,
    /// Reported but non-blocking by default.
    Advisory,
}

impl Severity {
    /// The severity's wire label — `required` or `advisory`, the spelling a clause row carries.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Advisory => "advisory",
        }
    }
}

/// A single decidable predicate from the closed vocabulary. Given the surface,
/// every variant is unambiguously true or false — so a violation is always a
/// true positive, which is what earns the hard gate.
///
/// ## The field a predicate names
///
/// A value predicate's `field` is an **addressing path** ([`crate::address`]): name
/// segments walk into an object (`owner.name`), and `[*]` grains over an array's
/// elements (`plugins[*].source`), so one clause decides once per element and indicts
/// each offender by its own address. That subset — names and `[*]`, nothing else — is
/// the whole surface, and [`crate::engine::admissibility`] refuses the rest rather than
/// evaluating it: an author names *where* a value lives, never a pattern that matches
/// it, and the RFC engine underneath stays mechanics.
///
/// [`Predicate::ForbiddenKeys`] and [`Predicate::MustDefine`] name a top-level **key**
/// instead; [`Predicate::ClosedKeys`] names the key *set*, reading it off its sibling
/// clauses; and the set predicates' `field` is read by their own judges over a selection.
///
/// Not `Eq`: [`Predicate::Range`] carries `f64` bounds (only `PartialEq`).
#[derive(Debug, Clone, PartialEq)]
pub enum Predicate {
    /// `required`: the named field must be present.
    ///
    /// Presence is asked of the path's trailing name segment, so a path ending in `[*]`
    /// names elements rather than a key and is inadmissible — there would be nothing to
    /// be absent.
    Required {
        /// The field that must be present.
        field: String,
    },
    /// `optional`: the named field may be present (always satisfied; it records
    /// that the key is part of the declared schema, e.g. for a closed surface).
    Optional {
        /// The field that is permitted.
        field: String,
    },
    /// `type`: the field's preserved source kind is one of the declared [`ValueType`]s
    /// over the closed scalar/container lattice (`string`/`integer`/`number`/
    /// `boolean`/`list`/`map`/`null`). Unlike `min-len`/`enum`/`pattern`, which
    /// refine *within* a scalar type, `type` only fixes the kind.
    ///
    /// The declaration is a **set**, not one kind: an external format that documents a
    /// field as `string|array` is gateable by the set `{string, list}`, where a
    /// single-kind clause could only reject one of the two documented forms — a false
    /// positive, which no clause may produce. A one-element set is the single-kind
    /// clause exactly, down to the diagnostic's wording; an empty set admits no value
    /// at all and is inadmissible ([`crate::engine`]), the rule an inverted `range`
    /// or `count` bound already sets.
    Type {
        /// The field constrained.
        field: String,
        /// The declared source kinds, any one of which the field may carry. Held as a
        /// set so the author's write order is not a distinction the lock, the
        /// diagnostic, or the emitted schema can carry.
        kinds: BTreeSet<ValueType>,
    },
    /// `min-len`: the field's value is at least `min` characters long.
    MinLen {
        /// The field measured.
        field: String,
        /// The inclusive lower bound, in characters.
        min: usize,
    },
    /// `max-len`: the field's value is at most `max` characters long.
    MaxLen {
        /// The field measured.
        field: String,
        /// The inclusive upper bound, in characters.
        max: usize,
    },
    /// `range`: the field's numeric value lies within the inclusive `[min, max]`
    /// bound over `integer`/`number` fields. Bounds are `f64` so a single predicate spans both integer and
    /// fractional fields; an inverted `min > max` bound is rejected as inadmissible
    /// (`crate::engine`).
    Range {
        /// The field measured.
        field: String,
        /// The inclusive lower bound.
        min: f64,
        /// The inclusive upper bound.
        max: f64,
    },
    /// `enum`: the field's value is one of `values`.
    Enum {
        /// The field constrained.
        field: String,
        /// The permitted values.
        values: Vec<String>,
    },
    /// `deny`: the field's value is none of `values` (forbidden values).
    Deny {
        /// The field constrained.
        field: String,
        /// The forbidden values.
        values: Vec<String>,
    },
    /// `forbidden-keys`: none of `keys` appear (e.g. the Cursor `globs` /
    /// `alwaysApply` keys Claude Code ignores).
    ForbiddenKeys {
        /// The keys that must be absent.
        keys: Vec<String>,
    },
    /// `closed-keys`: the kind's declared top-level key set is **exhaustive** — a member
    /// carrying a key no clause declares is a finding. The deny-list complement of
    /// [`Predicate::ForbiddenKeys`], which names a finite set over an open key space.
    ///
    /// It carries no argument of its own: the allow-list is [`declared_keys`] over the
    /// contract's *sibling* clauses — every `required`/`optional` row's top-level key —
    /// so a kind's key set is declared once and never authored a second time beside
    /// itself, where the two copies could disagree.
    ClosedKeys,
    /// `allowed-chars`: every character of the field's value is permitted by the
    /// declared [`Charset`] — the in-crate stand-in for the `[a-z0-9-]` case,
    /// short of the full `pattern` (regex) primitive.
    AllowedChars {
        /// The field constrained.
        field: String,
        /// The permitted character set.
        charset: Charset,
    },
    /// `shape`: the field's value holds the named [`Shape`] — one member of a closed set
    /// of engine-implemented forms, each backed by an external document that states it.
    ///
    /// The author names a shape and can spell nothing else. Its mechanics are a regex the
    /// engine owns ([`Shape::pattern`]), hidden exactly as [`Charset`] hides the
    /// character class it stands for: naming a shape is not authoring a pattern, and the
    /// closure is what keeps the two apart. Growing the set is a deliberate language
    /// change — a new member ships with its implementation and its cite, or it does not
    /// ship — so this door cannot widen into an open lint.
    Shape {
        /// The field constrained.
        field: String,
        /// The declared shape its value must hold.
        shape: Shape,
    },
    /// `extent`: the selected item's **rendered** extent is at most `max`, measured in
    /// the declared [`ExtentUnit`]. Node-scope (names no field, like `max_lines` did),
    /// and the one predicate that carries its own grain: each-grain (`whole` false)
    /// bounds every selected item's own rendered extent; whole-grain (`whole` true)
    /// bounds the selection's summed rendered extent, judged over the set by
    /// [`crate::engine::judge`].
    ///
    /// Measurement is render-side — the bytes the item contributes to its projection, off
    /// [`Features::rendered_lines`](crate::extract::Features::rendered_lines), never the
    /// `LineCount` primitive's source-side `body_lines`.
    Extent {
        /// The unit the bound is measured in — lines or characters.
        unit: ExtentUnit,
        /// The inclusive upper bound, in `unit`s.
        max: usize,
        /// Whether the bound ranges over the whole selection (summed extent) rather than
        /// each selected item on its own.
        whole: bool,
    },
    /// `require-sections`: each named heading is present in the body.
    RequireSections {
        /// The headings that must appear.
        sections: Vec<String>,
    },
    /// `must-define`: the named field/marker exists (e.g.
    /// `disable-model-invocation`).
    MustDefine {
        /// The marker that must be defined.
        marker: String,
    },
    /// `section-contains`: every body section whose heading *starts with* the
    /// declared `heading` carries the declared `marker` (a substring of the section
    /// body) — e.g. "every `## Decision` section carries a `Rejected` marker".
    /// Decidable over the extracted [`sections`](crate::extract::Features::sections).
    SectionContains {
        /// The heading-text prefix that selects the sections this clause governs.
        heading: String,
        /// The marker text every governed section's body must contain.
        marker: String,
    },
    /// `name-matches-dir`: the artifact's name equals its containing directory.
    NameMatchesDir,
    /// `unique-name`: names are unique within the artifact kind.
    UniqueName,
    /// `unshadowed`: no member of the kind sits at a shallower placement under the same
    /// leaf name — a nested `apps:web:terse` shadows a root `terse` (and an `apps:terse`)
    /// wherever the runtime resolves a bare name nearest-first.
    Unshadowed,
    /// `dependency-exists`: every declared dependency resolves. **Held back** — like
    /// the full `pattern` (regex) primitive: named by the vocabulary so it parses, but
    /// inadmissible until it declares a decidable reference syntax *and* an extractor.
    /// Without one the engine could only return *indeterminate* — a silent no-op
    /// — so a hand-authored clause fails admissibility
    /// ([`crate::engine::admissibility`]) rather than acting as a working clause.
    DependencyExists,
    /// `count`: the **whole** grain — the selection's size lies within the inclusive
    /// `[min, max]` bound. An inverted `min > max` bound admits nothing and is rejected
    /// at admissibility.
    Count {
        /// The inclusive lower bound on the selection's size.
        min: usize,
        /// The inclusive upper bound on the selection's size.
        max: usize,
    },
    /// `unique`: the **whole** grain — the named field's extracted value does not repeat
    /// across the selection.
    Unique {
        /// The field checked for uniqueness across the selection.
        field: String,
    },
    /// `listing`: the **whole** grain — the text the selection lists, each member's
    /// `fields` values joined and counted up to `entry` characters, sums to at most `max`
    /// characters. A member whose `withheld_by` field is boolean `true` lists nothing,
    /// so it adds nothing to the sum, and neither does one outside `kinds`.
    Listing {
        /// The fields whose values one member's entry joins, in listed order.
        fields: Vec<String>,
        /// The inclusive cap on one entry's counted characters; text past it is cut.
        entry: usize,
        /// The inclusive bound on the summed entries, in characters.
        max: usize,
        /// The boolean field that, set `true`, withholds a member from the listing.
        withheld_by: Option<String>,
        /// The kinds whose members the listing counts, subkinds included; empty counts
        /// every selected member. One runtime listing can span several kinds, which only
        /// the root's selection holds together.
        kinds: Vec<String>,
    },
    /// `membership`: the **whole** grain — every selected member's `field` value is
    /// drawn from a feature over the selection the named `target` requirement declares.
    /// Shaping that set is the target's own job, so this predicate names it, never
    /// re-derives it. Its arg key is `target`, not `source` — the clause's own
    /// [`Clause::source`] citation already owns that key.
    Membership {
        /// The field checked on every member of this clause's own selection.
        field: String,
        /// The name of the requirement whose selection supplies the allowed values.
        target: String,
    },
    /// `degree`: the **each** grain over the selection, whole-grain over each member's
    /// own by-incidence selection — the in/out edge-count bound every selected member
    /// must land in over the one relation graph. At least one direction must be bounded —
    /// an empty `degree` constrains nothing and is rejected at admissibility.
    Degree {
        /// The bound on a member's incoming edge count, when constrained.
        incoming: Option<EdgeBound>,
        /// The bound on a member's outgoing edge count, when constrained.
        outgoing: Option<EdgeBound>,
        /// The **field set** the by-incidence selection is filtered to — the clause's
        /// own filter, not either direction's: both bounds range over one selection
        /// (`specs/model/contract.md`, "selection"). `None` ⇒ unfiltered, every edge at
        /// the member. `Some` ⇒ the union of the named fields' edges, and an empty set
        /// names none of them — vacuous, rejected at admissibility.
        ///
        /// The same shape [`Predicate::ReachedFrom`]'s via set carries
        /// (`specs/decisions/0056-…`): one concept, one type, one lock column
        /// ([`crate::drift::ClauseRow::fields`]).
        fields: Option<Vec<String>>,
    },
    /// `reached-from`: the **each** grain over the selection — every selected member
    /// lies in the forward closure of the **roots** over the `via` field set. `degree`
    /// asks a local question (how many arcs sit at this member); this asks the global
    /// one, so the first orphan of a dead chain and every member behind it are equally
    /// findings, where a one-hop floor indicts the orphan alone.
    ///
    /// Distinct from [`Predicate::Reachable`], which is world-rooted over the whole
    /// forest and closes over registration channels and `@import` directives: this one
    /// is **author-rooted** at a requirement's satisfiers and closes over the declared
    /// field edges the author names
    /// (`specs/decisions/0056-reached-from-joins-the-vocabulary.md`).
    ///
    /// A root holds trivially, by construction. The closure is well-defined over
    /// cycles — the walk visits each node once — so a ring inside it terminates and
    /// moves no verdict.
    ///
    /// Judged by [`crate::graph::reached_from`], not the per-member table: the verdict
    /// needs the whole reference graph *and* a second selection's members, neither of
    /// which the member in hand carries. It ships in **no default contract**: a clause
    /// demanding every member be reached is the declaration-density demand
    /// `intent.md`'s invariant 1 forbids unless the author declares it.
    ReachedFrom {
        /// The name of the requirement whose satisfiers are the closure's roots. A
        /// **requirement name**, spelled exactly as [`Predicate::Membership`]'s
        /// `target` names its source set: rootness is a role, and a role is opt-in, so
        /// the roots are named once and never re-derived here. An empty name roots
        /// from nothing and is rejected at admissibility.
        roots: String,
        /// The **field set** the closure's arcs are filtered to — the same shape and
        /// the same lock column ([`crate::drift::ClauseRow::fields`])
        /// [`Predicate::Degree`]'s filter rides. `None` ⇒ unfiltered, every edge at a
        /// member but containment. `Some` ⇒ the union of the named fields' arcs, and
        /// an empty set names none of them: the closure would be the root set alone,
        /// so every non-root member fires — vacuous, rejected at admissibility.
        via: Option<Vec<String>>,
    },
    /// `kind`: the **each** grain — every member of the selection is of the declared
    /// artifact kind. This is how a selection narrows: a member of a different kind is a
    /// finding, never a silent exclusion from the set a `count`/`unique`/`membership`
    /// clause ranges over. An empty `kind` names nothing to match and is rejected at
    /// admissibility.
    Kind {
        /// The kind every member of the selection must be.
        kind: String,
    },
    /// `glob-valid`: every glob the named field carries parses under `globset`
    /// (brace-expansion aware — the one glob engine already inside `ignore`). An
    /// unparseable pattern (an unclosed `[`) is invalid and silently matches
    /// nothing, so the scope it declares is dead: the rule never loads there, the
    /// skill never registers, with no error surfaced. This turns that silent dead
    /// scope into a finding.
    GlobValid {
        /// The field whose every glob must parse.
        field: String,
    },
    /// `mention-reachable`: the **each** grain over the selection's members — every
    /// mention a selected member authors must be reachable where it fires. A target
    /// whose `gate_field` carries globs is *gated*: it is removed from every invocation
    /// channel until the agent reads a file the gate matches, so a mention of it fires
    /// only where the gate is open. Two diagnoses, one invariant: a **scoped** source
    /// whose `scope_field` globs are not contained in the target's gate can fire where
    /// the target cannot be invoked; an **unscoped** source mentioning a gated target is
    /// actionable only inside that gate.
    ///
    /// The predicate is generic over both ends and hard-codes no kind — the source's
    /// scope field and the target's gate field are arguments, the two-argument sibling
    /// of [`Predicate::GlobValid`]'s one field. The **trigger is the target's declared
    /// gate field carrying a non-empty value**, never its kind or its registration set:
    /// a gate is a field a kind documents, and a kind may gate without declaring a
    /// `paths-match` registration channel (a skill's `paths` is exactly that — it
    /// registers `paths-listing` instead, `sdk/src/builtins.ts`).
    ///
    /// **Declared leniency:** containment is judged over sample paths each scope glob
    /// matches, not decided, so a verdict can be wrong — which is why a clause naming it
    /// ships at advisory severity: a check that can be wrong must not block.
    ///
    /// Judged by [`crate::graph::mention_reachable`], not the per-member table: the
    /// verdict needs the mention graph and the *target* member's features, neither of
    /// which the source member carries.
    MentionReachable {
        /// The source member's field carrying the scope globs the mention fires under.
        scope_field: String,
        /// The **target** member's field carrying the gate globs that must contain the
        /// source's scope.
        gate_field: String,
    },
    /// `trigger-agrees`: the converse half of [`Predicate::MentionReachable`] — where a
    /// scoped member mentions a gated one, the target's `gate_field` globs must be
    /// contained in the source's `scope_field`, so two triggers of one area cannot drift
    /// apart: a gate reaching paths the source's scope does not leaves the target
    /// invocable where the member naming it never loads. Silent on an unscoped source
    /// (`mention-reachable`'s diagnosis) and an ungated target. Containment is the same
    /// representative-witness judgment, so a clause naming it ships advisory. Judged by
    /// [`crate::graph::mention_reachable`] beside its sibling.
    TriggerAgrees {
        /// The source member's field carrying the scope globs that must cover the gate.
        scope_field: String,
        /// The target member's field carrying the gate globs.
        gate_field: String,
    },
    /// `reachable`: every selected member's own inbound registration edge from the
    /// world node is live, or a reachable member imports it. A member every channel of
    /// whose kind's declared registration set is provably dead — and that no live
    /// importer reaches — is a dead registration the harness never loads.
    ///
    /// Carries **no field argument**: its argument is the graph, exactly as
    /// [`Predicate::ClosedKeys`]'s is its sibling clause set. The registration channels
    /// it reads are the *kind's* declared facts, never a column of the clause.
    ///
    /// Judged by [`crate::graph::reachable`], not the per-member table: the verdict
    /// needs the whole registration corpus, the repo file-set, and the import closure,
    /// none of which the member in hand carries. Bound to the **root member's**
    /// selection — the whole governed forest — because reachability is a fact about the
    /// harness, not about one kind's members (`specs/model/contract.md`, "clause").
    Reachable,
    /// `fresh`: every lock row a selected member owns still matches disk — the
    /// **projection's** byte fingerprint, and each **fingerprinted source dependency** a
    /// layout import or a composed-prose include recorded. Drift is one comparison in
    /// one vocabulary (`specs/model/pipeline.md`, "Drift"), so one predicate carries all
    /// of it: a hand-edited projection, a moved import target and a moved include target
    /// are the same freshness fact over the same lock row family, and an author hardening
    /// freshness hardens it once.
    ///
    /// Carries **no field argument**, exactly as [`Predicate::Reachable`] carries none:
    /// its argument is the committed lock read against disk, never a column of the
    /// clause.
    ///
    /// Judged by the three [`crate::drift`] staleness judges —
    /// [`crate::drift::config_stale_from_doc`],
    /// [`crate::drift::layout_import_stale_from_doc`] and
    /// [`crate::drift::include_stale_from_doc`] — not the per-member table: the verdict
    /// needs the committed lock and the bytes on disk, neither of which the member in
    /// hand carries. Bound to the **root member's** selection, like
    /// [`Predicate::Reachable`]: freshness is a fact about the harness, and a per-kind
    /// binding beside the root's would double-report one row
    /// (`specs/decisions/0054-the-root-member-carries-a-contract.md`).
    Fresh,
    /// `locus-declared`: every document discovery finds at a **governed locus** is one
    /// the lock declares a member for — a file-content kind's committed document joined
    /// against the provenance rows, and a layout host's document joined against the
    /// `layout_source` records `emit` writes when it reads one. A stranger at a governed
    /// locus is loaded by Claude Code and maintained by nobody: `emit` never reaps it,
    /// `guard` never bound it, and every address under it resolves to nothing.
    ///
    /// Carries **no field argument**, exactly as [`Predicate::Fresh`] carries none: its
    /// subject is every document the discovery walk turns up at a governed locus, never
    /// a column of the clause.
    ///
    /// Kept apart from [`Predicate::Fresh`] rather than folded into it: a stale pin and
    /// an undeclared document are different facts with different remedies — re-emit
    /// versus declare the member — and a read-only ground kind draws the second
    /// routinely while its pins stay fresh, so hardening one must not harden the other
    /// (`specs/decisions/0054-the-root-member-carries-a-contract.md`, its first rejected
    /// alternative).
    ///
    /// Judged by the two [`crate::drift`] undeclared-member judges —
    /// [`crate::drift::undeclared_locus_members`] and
    /// [`crate::drift::undeclared_layout_members_from_doc`] — not the per-member table:
    /// the verdict needs the committed lock and the discovery walk, and the document in
    /// question is by definition no member at all. Bound to the **root member's**
    /// selection, like [`Predicate::Fresh`]: what is governed is a locus, not a
    /// population, and a per-kind binding would have no member to hang off.
    LocusDeclared,
    /// `engine-matches`: the engine version the committed lock records is the one running
    /// the gate. The lock names the version that wrote it (`specs/model/pipeline.md`,
    /// "The lock"), and a run by a different engine says so: the declaration rows being
    /// read were compiled by a compiler this binary is not, so a normalized older
    /// spelling and a genuine change in what a row *means* read alike from the inside.
    /// One `emit` rewrites the lock whole in the running engine's canonical form; the
    /// file itself is never patched.
    ///
    /// Carries **no field argument**, exactly as [`Predicate::LocusDeclared`] carries
    /// none: its argument is the lock's own stamp compared against [`crate::ENGINE_STAMP`],
    /// never a column of the clause.
    ///
    /// Judged in [`crate::gate`] off the already-parsed lock document, offline and
    /// lock-only: a lock recording no stamp reads *unknown* rather than mismatched
    /// (`crate::drift::engine_from_doc`, whose robust read an absent or malformed key
    /// both reach), and a harness with no committed lock has no stamp to compare — both
    /// report nothing rather than substantiate a verdict from
    /// absent evidence. Bound to the **root member's** selection, like
    /// [`Predicate::Fresh`]: one lock carries one stamp, so a per-kind binding beside
    /// the root's would report the same fact once per kind.
    EngineMatches,
    /// `resolves`: every declared reference and mention a member carries resolves to
    /// exactly one target — the route verdict [`crate::graph::resolved_edges`] and
    /// [`crate::graph::route_mentions`] compute, dangling or ambiguous. Field-less and
    /// root-bound like [`Predicate::Fresh`]: the walk is one whole-corpus pass, so a
    /// per-kind binding would split one enumeration across owners.
    Resolves,
    /// `import-backed`: every `@path` import a member's format executes resolves to a
    /// member or a repository file ([`crate::graph::classify_directives`]). Field-less
    /// and root-bound for the same reason as [`Predicate::Resolves`]; distinct from it
    /// because an import is path-resolved against disk, never by identity.
    ImportBacked,
    /// `format-places-edges`: the edge scope, at the **each** grain — the selection is
    /// the edges incident on the member, and every one of them must be placed by the
    /// format that renders the member. A format that omits an edge its kind declares
    /// renders a contract the prose does not represent.
    ///
    /// Carries no argument: the selection is every edge the member's kind declares, and
    /// the grain is already `each`. Decidable over
    /// [`edge_placements`](crate::extract::Features::edge_placements) — `emit` observes
    /// which edges the format selected and lowers the observation into a declaration
    /// row, because the engine never sees a `render` hook and never reads a projection
    /// back.
    FormatPlacesEdges,
    /// `loads`: the member loads at the named [`LoadMoment`] — a registration fact the
    /// engine derives from where the member sits and which channel registers it, never a
    /// field. A `when` guard form only: it locates the member itself, so a `when` over it
    /// binds its body at the member.
    Loads {
        /// The moment the guard admits.
        moment: LoadMoment,
    },
    /// `when`: a guard predicate conditioning a body of ordinary clauses. Evaluates the
    /// guard at every element the guard's field locates; where the guard holds, evaluates
    /// every body clause at that element; silent (no finding, not a vacuity) where the
    /// guard doesn't hold or the guarded field is absent. Guard must be `enum`, `type` or
    /// `loads`. No nesting: a body clause may not itself be a `when` predicate.
    When {
        /// The guard predicate, restricted to scalar-decidable forms (`Enum`/`Type`) and
        /// the member's load moment (`Loads`).
        guard: Box<Predicate>,
        /// The ordinary clauses evaluated where the guard holds.
        body: Vec<Clause>,
    },
}

/// When a member loads into a session — the one registration fact a [`Predicate::Loads`]
/// guard reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LoadMoment {
    /// Loaded at session start.
    Launch,
    /// Loaded later, on a read of a file the member's channel names.
    OnDemand,
}

impl LoadMoment {
    /// The moment as the lock and a finding spell it — `launch` or `on-demand`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LoadMoment::Launch => "launch",
            LoadMoment::OnDemand => "on-demand",
        }
    }

    /// The moment a wire name spells — `None` for a name outside the set.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "launch" => Some(LoadMoment::Launch),
            "on-demand" => Some(LoadMoment::OnDemand),
            _ => None,
        }
    }
}

/// Lift one clause row's `charset` column into the typed [`Charset`] — `None`
/// when a range spec is not the `<lo>-<hi>` shape `emit` always writes, or the
/// `position` names no [`CharPosition`].
fn charset_from_row(row: &CharsetRow) -> Option<Charset> {
    let mut ranges = Vec::with_capacity(row.ranges.len());
    for spec in &row.ranges {
        match spec.chars().collect::<Vec<char>>().as_slice() {
            [lo, '-', hi] => ranges.push((*lo, *hi)),
            _ => return None,
        }
    }
    let chars = row.chars.as_deref().unwrap_or_default().chars().collect();
    let position = match row.position.as_deref() {
        None => CharPosition::Every,
        Some(name) => CharPosition::from_name(name)?,
    };
    Some(Charset {
        ranges,
        chars,
        negated: row.negated.unwrap_or(false),
        position,
    })
}

/// Lift one lock `ClauseRow` — whichever family sourced it (a kind's own floor
/// row, `crate::builtin`; a requirement's nested set-/edge-scope row,
/// `crate::main`) — into its typed [`Predicate`], the full argument payload
/// (`bound`/`charset`/`keys`/`values`/`count`/`target`/`degree`) alongside
/// `field`. `None` for a predicate key or argument shape this projection
/// carries no column for. Decodes only the predicate: severity, guidance, and
/// cite are each call site's own assembly, not this function's job. `pub`
/// (not `pub(crate)`) so the `main` binary's lift of a requirement's own
/// clause rows reuses the identical decoder, never a second copy.
///
/// A key spelled snake_case (`min_len`) is the pre-kebab spelling of the same
/// predicate an older engine wrote, so it decodes as its kebab name; the
/// committed file is never patched, and the next emit rewrites it canonical. A
/// snake name whose kebab form this engine never named (the retired
/// `max_lines`) still falls through to the closed vocabulary's reject.
pub fn predicate_from_row(row: &ClauseRow) -> Option<Predicate> {
    Some(match row.predicate.replace('_', "-").as_str() {
        "required" => Predicate::Required {
            field: row.field.clone()?,
        },
        "optional" => Predicate::Optional {
            field: row.field.clone()?,
        },
        // The declared kinds cross the lock as their lattice names; an unknown name is
        // no predicate at all, so the row is rejected at load rather than decided
        // against a guessed type. An empty set decodes fine and fails admissibility
        // instead — a vacuous clause is the engine's refusal to make, not the
        // decoder's.
        "type" => Predicate::Type {
            field: row.field.clone()?,
            kinds: row
                .value_type
                .as_ref()?
                .iter()
                .map(|name| ValueType::from_name(name))
                .collect::<Option<BTreeSet<ValueType>>>()?,
        },
        "range" => {
            let bound = row.range?;
            Predicate::Range {
                field: row.field.clone()?,
                min: bound.min,
                max: bound.max,
            }
        }
        "enum" => Predicate::Enum {
            field: row.field.clone()?,
            values: row.values.clone()?,
        },
        "must-define" => Predicate::MustDefine {
            marker: row.field.clone()?,
        },
        "require-sections" => Predicate::RequireSections {
            sections: row.sections.clone()?,
        },
        "section-contains" => {
            let section = row.section.as_ref()?;
            Predicate::SectionContains {
                heading: section.heading.clone(),
                marker: section.marker.clone(),
            }
        }
        "min-len" => Predicate::MinLen {
            field: row.field.clone()?,
            min: row.bound?.min?,
        },
        "max-len" => Predicate::MaxLen {
            field: row.field.clone()?,
            max: row.bound?.max?,
        },
        // An unknown unit is no unit at all: `from_name` returns `None`, the row is
        // rejected at load rather than lifted into a clause measuring nothing. A lock
        // still carrying the retired `max_lines` predicate falls through to the closed
        // vocabulary's ordinary unknown-predicate reject.
        "extent" => Predicate::Extent {
            unit: ExtentUnit::from_name(row.unit.as_deref()?)?,
            max: row.bound?.max?,
            whole: false,
        },
        "allowed-chars" => Predicate::AllowedChars {
            field: row.field.clone()?,
            charset: charset_from_row(row.charset.as_ref()?)?,
        },
        // The same rule the declared kinds cross under: the shape crosses the lock as its
        // name, and a name outside the closed set is no predicate at all — the row is
        // rejected at load rather than skipped into a contract that silently checks less
        // than it says.
        "shape" => Predicate::Shape {
            field: row.field.clone()?,
            shape: Shape::from_name(row.shape.as_deref()?)?,
        },
        "forbidden-keys" => Predicate::ForbiddenKeys {
            keys: row.keys.clone()?,
        },
        // No argument column to decode: the allow-list is the kind's own sibling rows.
        "closed-keys" => Predicate::ClosedKeys,
        "deny" => Predicate::Deny {
            field: row.field.clone()?,
            values: row.values.clone()?,
        },
        "name-matches-dir" => Predicate::NameMatchesDir,
        "unique-name" => Predicate::UniqueName,
        "unshadowed" => Predicate::Unshadowed,
        "count" => {
            let bound = row.count?;
            Predicate::Count {
                min: bound.min,
                max: bound.max,
            }
        }
        "unique" => Predicate::Unique {
            field: row.field.clone()?,
        },
        // The withholding field rides the `gate` column — the field that gates a member
        // out of the listing — and the per-entry cap the `bound` column beside the
        // budget, and the counted kinds the `values` column. The `field` column is the
        // synthesized label segment, never read.
        "listing" => {
            let bound = row.bound?;
            Predicate::Listing {
                fields: row.fields.clone()?,
                entry: bound.entry?,
                max: bound.max?,
                withheld_by: row.gate.clone(),
                kinds: row.values.clone().unwrap_or_default(),
            }
        }
        "glob-valid" => Predicate::GlobValid {
            field: row.field.clone()?,
        },
        // The one two-argument predicate: the source's scope rides the shared `field`
        // column, the target's gate its own `gate` column — one `field` cannot carry
        // both ends.
        "mention-reachable" => Predicate::MentionReachable {
            scope_field: row.field.clone()?,
            gate_field: row.gate.clone()?,
        },
        "trigger-agrees" => Predicate::TriggerAgrees {
            scope_field: row.field.clone()?,
            gate_field: row.gate.clone()?,
        },
        // No argument column to decode: the graph is the argument, as it is for the
        // sibling-read `closed-keys`.
        "reachable" => Predicate::Reachable,
        // Argument-free for the same reason: the lock read against disk is the
        // argument, so there is no column to decode.
        "fresh" => Predicate::Fresh,
        // And the discovery walk read against the lock's declarations is
        // `locus-declared`'s, for the same absence of a column.
        "locus-declared" => Predicate::LocusDeclared,
        // And the lock's own engine stamp read against `crate::ENGINE_STAMP` is
        // `engine-matches`'s, for the same absence of a column.
        "engine-matches" => Predicate::EngineMatches,
        "resolves" => Predicate::Resolves,
        "import-backed" => Predicate::ImportBacked,
        "format-places-edges" => Predicate::FormatPlacesEdges,
        // The moment rides the `values` column an `enum` guard's set does, exactly one.
        "loads" => match row.values.as_deref()? {
            [moment] => Predicate::Loads {
                moment: LoadMoment::from_name(moment)?,
            },
            _ => return None,
        },
        "membership" => Predicate::Membership {
            field: row.field.clone()?,
            target: row.target.clone()?,
        },
        // The roots ride the same `target` column `membership`'s source set does — one
        // naming scheme for "the requirement whose satisfiers this clause reads" — and
        // the via set the same shared `fields` column `degree`'s filter does. The
        // `field` column is not read: a `reached-from` row spells no field there but the
        // synthesized label segment.
        "reached-from" => Predicate::ReachedFrom {
            roots: row.target.clone()?,
            via: row.fields.clone(),
        },
        "degree" => {
            let bound = row.degree.as_ref()?;
            Predicate::Degree {
                incoming: bound.incoming.map(|edge| EdgeBound {
                    min: edge.min,
                    max: edge.max,
                }),
                outgoing: bound.outgoing.map(|edge| EdgeBound {
                    min: edge.min,
                    max: edge.max,
                }),
                // The filter is the clause's, so it rides the shared `fields` column
                // rather than the direction-only `degree` bound.
                fields: row.fields.clone(),
            }
        }
        // The guard's row is this row minus the `when` clause's own columns — the mirror
        // of the write side, which sets those columns over the guard's row. Clearing
        // `guard_predicate` is what closes the no-nesting rule here: a row naming `when`
        // as its own guard would otherwise rebuild itself and recurse forever, where it
        // now decodes to `None` at the inner `guard_predicate` read and the caller
        // refuses it as the corrupt lock it is.
        "when" => {
            let guard_predicate_key = row.guard_predicate.as_deref()?;
            let guard_row = ClauseRow {
                predicate: guard_predicate_key.to_string(),
                guard_predicate: None,
                body: None,
                ..row.clone()
            };
            let guard = predicate_from_row(&guard_row)?;
            let body_rows = row.body.as_ref()?;
            let body = body_rows
                .iter()
                .map(|br| crate::compose::clause_from_row(br).ok())
                .collect::<Option<Vec<_>>>()?;
            Predicate::When {
                guard: Box::new(guard),
                body,
            }
        }
        _ => return None,
    })
}

/// One direction's inclusive `[min, max]` edge-count bound for [`Predicate::Degree`],
/// each endpoint optional: absent `min` ⇒ no lower bound, absent `max` ⇒ unbounded
/// above (the routed "≥ 1" idiom is `min: Some(1), max: None`;
/// self-registering / routed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeBound {
    /// The inclusive lower bound. `None` ⇒ no lower bound.
    pub min: Option<usize>,
    /// The inclusive upper bound. `None` ⇒ unbounded above.
    pub max: Option<usize>,
}

impl EdgeBound {
    /// Whether `degree` lands inside this inclusive bound — `min <= degree <= max`
    /// with an absent endpoint imposing no limit on that side. The decidable core of
    /// the graph-scope `degree` check ([`crate::graph::degree`]).
    #[must_use]
    pub fn admits(self, degree: usize) -> bool {
        self.min.is_none_or(|min| degree >= min) && self.max.is_none_or(|max| degree <= max)
    }
}

impl Predicate {
    /// This predicate's clause key — the lock `ClauseRow`'s `predicate`
    /// discriminator, reused verbatim as the diagnostic `rule` id a finding reports
    /// under (`crate::engine`).
    #[must_use]
    pub fn key(&self) -> &'static str {
        match self {
            Predicate::Required { .. } => "required",
            Predicate::Optional { .. } => "optional",
            Predicate::Type { .. } => "type",
            Predicate::MinLen { .. } => "min-len",
            Predicate::MaxLen { .. } => "max-len",
            Predicate::Range { .. } => "range",
            Predicate::Enum { .. } => "enum",
            Predicate::Deny { .. } => "deny",
            Predicate::ForbiddenKeys { .. } => "forbidden-keys",
            Predicate::ClosedKeys => "closed-keys",
            Predicate::AllowedChars { .. } => "allowed-chars",
            Predicate::Shape { .. } => "shape",
            Predicate::Extent { .. } => "extent",
            Predicate::RequireSections { .. } => "require-sections",
            Predicate::MustDefine { .. } => "must-define",
            Predicate::SectionContains { .. } => "section-contains",
            Predicate::NameMatchesDir => "name-matches-dir",
            Predicate::UniqueName => "unique-name",
            Predicate::Unshadowed => "unshadowed",
            Predicate::DependencyExists => "dependency-exists",
            Predicate::Count { .. } => "count",
            Predicate::Unique { .. } => "unique",
            Predicate::Listing { .. } => "listing",
            Predicate::Membership { .. } => "membership",
            Predicate::Degree { .. } => "degree",
            Predicate::ReachedFrom { .. } => "reached-from",
            Predicate::Kind { .. } => "kind",
            Predicate::GlobValid { .. } => "glob-valid",
            Predicate::MentionReachable { .. } => "mention-reachable",
            Predicate::TriggerAgrees { .. } => "trigger-agrees",
            Predicate::Reachable => "reachable",
            Predicate::Fresh => "fresh",
            Predicate::LocusDeclared => "locus-declared",
            Predicate::EngineMatches => "engine-matches",
            Predicate::Resolves => "resolves",
            Predicate::ImportBacked => "import-backed",
            Predicate::FormatPlacesEdges => "format-places-edges",
            Predicate::Loads { .. } => "loads",
            Predicate::When { .. } => "when",
        }
    }

    /// Whether this predicate ranges over the **selection** a clause binds to rather
    /// than one member's own features — `count`/`unique`/`membership` at the whole
    /// grain, `degree`/`reached-from`/`kind`/`mention-reachable` at the each grain, and
    /// the root-bound `reachable`/`fresh`/`locus-declared`/`engine-matches` family.
    /// Judged by
    /// [`crate::engine::judge`], [`crate::graph::degree`],
    /// [`crate::graph::reached_from`],
    /// [`crate::graph::mention_reachable`] and [`crate::drift`]'s staleness and
    /// undeclared-member judges over
    /// the resolved
    /// selection; every other predicate is judged by [`crate::engine::validate`] over a
    /// member.
    ///
    /// The line is the *feature read*, not the grain: `mention-reachable` is each-grain
    /// over the members, but each verdict reads the mention graph and the target
    /// member's own gate field, so it belongs to the selection judges exactly as
    /// `degree` does. `extent` is the one predicate that ranges over the selection *or*
    /// the member depending on its own `whole` flag — a whole-grain budget sums the set,
    /// an each-grain budget reads one member.
    #[must_use]
    pub fn ranges_over_selection(&self) -> bool {
        matches!(
            self,
            Predicate::Count { .. }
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
                | Predicate::Extent { whole: true, .. }
        )
    }

    /// Whether this member-grain predicate decides one member against its **peers** —
    /// `unique-name`, `unshadowed` — so its verdict depends on which population the clause binds to:
    /// a kind's clause judges the kind's whole by-kind selection, its subkinds' members
    /// included, never one dispatcher's slice of it.
    #[must_use]
    pub fn decides_over_peers(&self) -> bool {
        matches!(self, Predicate::UniqueName | Predicate::Unshadowed)
    }

    /// The field (or marker) this predicate constrains, or `None` for the
    /// artifact- and cross-artifact-level predicates that name no single field
    /// (`forbidden-keys`, `extent`, `require-sections`, `name-matches-dir`,
    /// `unique-name`, `dependency-exists`).
    #[must_use]
    pub fn target(&self) -> Option<&str> {
        match self {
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
            Predicate::MustDefine { marker } => Some(marker),
            // A `section-contains` constrains the content under one heading, so the
            // heading is the field it names.
            Predicate::SectionContains { heading, .. } => Some(heading),
            Predicate::Unique { field } | Predicate::Membership { field, .. } => Some(field),
            Predicate::ForbiddenKeys { .. }
            | Predicate::ClosedKeys
            | Predicate::Extent { .. }
            | Predicate::RequireSections { .. }
            | Predicate::NameMatchesDir
            | Predicate::UniqueName
            | Predicate::Unshadowed
            | Predicate::DependencyExists
            | Predicate::Count { .. }
            | Predicate::Listing { .. }
            | Predicate::Degree { .. }
            // Its `roots` is a requirement name and its `via` a field *set*, so it
            // names no one field — `mention-reachable`'s silence below is the precedent.
            | Predicate::ReachedFrom { .. }
            | Predicate::Kind { .. }
            // Two field arguments, so no *one* field is "the" field it constrains —
            // the set predicates' silence here is the precedent.
            | Predicate::MentionReachable { .. }
            | Predicate::TriggerAgrees { .. }
            // The graph is its argument, so there is no field for it to name — and the
            // lock read against disk is `fresh`'s, the discovery walk read against it
            // `locus-declared`'s, and the lock's own engine stamp `engine-matches`'s, for
            // the same silence.
            | Predicate::Reachable
            | Predicate::Fresh
            | Predicate::LocusDeclared
            | Predicate::EngineMatches
            | Predicate::Resolves
            | Predicate::ImportBacked
            | Predicate::FormatPlacesEdges
            // The load moment is a registration fact, never a field.
            | Predicate::Loads { .. }
            // Guard and body carry no field or schema key of their own.
            | Predicate::When { .. } => None,
        }
    }

    /// Whether this predicate judges a member's frontmatter — a per-field predicate, a
    /// key-set one, or a `when` guarded on a field or bodied with one. These are the
    /// clauses a member whose frontmatter was forgiven as unparseable skips: its fields
    /// read as unset, and the one advisory naming them is the finding that holds.
    #[must_use]
    pub fn reads_frontmatter(&self) -> bool {
        match self {
            Predicate::When { guard, body } => {
                guard.target().is_some()
                    || body
                        .iter()
                        .any(|clause| clause.predicate.reads_frontmatter())
            }
            _ => {
                self.documented_field().is_some()
                    || matches!(
                        self,
                        Predicate::ForbiddenKeys { .. } | Predicate::ClosedKeys
                    )
            }
        }
    }

    /// The **frontmatter field** this predicate documents — the property a clause's
    /// [`guidance`](Clause::guidance) rides as a JSON Schema `description` in the
    /// emitted schema's docs channel. `Some` for the per-field frontmatter predicates whose property
    /// can carry hover docs; `None` for the body/structural and cross-artifact
    /// predicates that name no frontmatter property. Distinct from
    /// [`Predicate::target`] in one place: a `must-define` marker is a *body*
    /// marker, not a frontmatter field, so it documents no property here even though
    /// `target` names it.
    #[must_use]
    pub fn documented_field(&self) -> Option<&str> {
        match self {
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
            // The set predicates range over a selection, not a single member's
            // frontmatter — they document no schema property here even when
            // [`Predicate::target`] names a field.
            Predicate::MustDefine { .. }
            | Predicate::ForbiddenKeys { .. }
            | Predicate::ClosedKeys
            | Predicate::Extent { .. }
            | Predicate::RequireSections { .. }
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
            // Its scope field is a real frontmatter property, but the clause's verdict
            // is about the *target*'s gate, not this property's value — guidance about
            // the pair belongs to neither property's hover docs alone.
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
            // Guard and body carry no frontmatter field to document.
            | Predicate::When { .. } => None,
        }
    }
}

/// The top-level keys `clauses` declare — the allow-list a [`Predicate::ClosedKeys`]
/// clause consumes, read off its own siblings rather than authored a second time.
///
/// A key is declared by a `required` or `optional` row, the two rows that say a key is
/// part of the kind's schema; every other predicate refines a value whose key one of them
/// already names. What a path declares is its **head segment**: `required("owner.name")`
/// says the member carries an `owner` key, never that it carries an `owner.name` one.
///
/// An out-of-subset path declares nothing here — [`crate::engine::admissibility`] refuses
/// the clause that spelled it, so no contract reaching evaluation carries one.
#[must_use]
pub fn declared_keys(clauses: &[Clause]) -> BTreeSet<String> {
    clauses
        .iter()
        .filter_map(|clause| match &clause.predicate {
            Predicate::Required { field } | Predicate::Optional { field } => Some(field),
            Predicate::Type { .. }
            | Predicate::MinLen { .. }
            | Predicate::MaxLen { .. }
            | Predicate::Range { .. }
            | Predicate::Enum { .. }
            | Predicate::Deny { .. }
            | Predicate::AllowedChars { .. }
            | Predicate::Shape { .. }
            | Predicate::GlobValid { .. }
            | Predicate::MustDefine { .. }
            | Predicate::ForbiddenKeys { .. }
            | Predicate::ClosedKeys
            | Predicate::Extent { .. }
            | Predicate::RequireSections { .. }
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
            | Predicate::When { .. } => None,
        })
        .filter_map(|field| crate::address::FieldPath::parse(field).ok())
        .filter_map(|path| path.head_name().map(str::to_string))
        .collect()
}

/// The in-crate character set for [`Predicate::AllowedChars`]. The class is the
/// characters within one of `ranges` or in `chars`; a character is permitted iff it
/// is in the class, or — when `negated` — iff it is not. `position` says which of the
/// value's characters must be permitted. This is the deliberately weak, decidable
/// substitute for a regex character class — it expresses `[a-z0-9-]` (as
/// `ranges = ["a-z", "0-9"]`, `chars = "-"`), `[^:]`, and "never leads with `-`"
/// without admitting the full `pattern` primitive held behind the regex fork.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Charset {
    /// Inclusive character ranges, e.g. `('a', 'z')`.
    pub ranges: Vec<(char, char)>,
    /// Individually listed characters, e.g. `-`.
    pub chars: BTreeSet<char>,
    /// Whether the class lists the forbidden characters rather than the permitted ones.
    pub negated: bool,
    /// Which of the value's characters the class governs.
    pub position: CharPosition,
}

/// Which of a value's characters an [`AllowedChars`](Predicate::AllowedChars) clause
/// governs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CharPosition {
    /// Every character — the wire form omits the column.
    #[default]
    Every,
    /// The first character only (`leading`); the empty value has none, so it holds.
    Leading,
}

impl CharPosition {
    /// The position a wire `position` column names — `None` for a name outside the set.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "leading" => Some(Self::Leading),
            _ => None,
        }
    }
}

impl Charset {
    /// Whether `c` is permitted by this charset.
    #[must_use]
    pub fn allows(&self, c: char) -> bool {
        let listed =
            self.chars.contains(&c) || self.ranges.iter().any(|&(lo, hi)| (lo..=hi).contains(&c));
        listed != self.negated
    }

    /// The characters of `value` this charset refuses, in its governed position.
    #[must_use]
    pub fn refused(&self, value: &str) -> BTreeSet<char> {
        let governed: Box<dyn Iterator<Item = char>> = match self.position {
            CharPosition::Every => Box::new(value.chars()),
            CharPosition::Leading => Box::new(value.chars().take(1)),
        };
        governed.filter(|&c| !self.allows(c)).collect()
    }
}

/// The closed set of value forms a [`Predicate::Shape`] clause may name.
///
/// A member exists only where an external document states the rule and this engine
/// implements it, so the set is closed by construction and an author extends it with
/// nothing: the enum *is* the vocabulary, and [`from_name`](Shape::from_name) rejects
/// anything outside it at load. That closure is the whole safety property — it is what
/// separates a shape from an open lint, which no clause may become.
///
/// Each member's mechanics are one regex plus a polarity: [`pattern`](Shape::pattern) is
/// the expression, [`match_holds`](Shape::match_holds) says whether matching it means the
/// shape holds or is violated. One definition serves both the gate and the emitted
/// schema, so the two channels cannot decide the same shape differently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ts_rs::TS)]
#[ts(rename_all = "kebab-case")]
pub enum Shape {
    /// `hyphen-placement`: a hyphen neither leads, trails, nor doubles — the value is
    /// non-empty segments joined by single hyphens (`pdf-processing`, never `-pdf`,
    /// `pdf-`, or `pdf--processing`). Says nothing about the alphabet: an
    /// [`AllowedChars`](Predicate::AllowedChars) clause is where a value's character set
    /// is declared, and the two compose on one field without either restating the other.
    ///
    /// The empty value holds it — there is no hyphen to misplace — because emptiness is
    /// [`MinLen`](Predicate::MinLen)'s to indict, and a shape that fired there would
    /// duplicate that clause's finding under a worse name.
    HyphenPlacement,
    /// `no-xml-tags`: the value carries no XML tag.
    ///
    /// **Declared leniency:** a *tag* is read as well-formed — an element name, then
    /// quoted attributes if any — so `<br/>`, `</note>`, and `<a href="x">` are tags
    /// while prose like `use when x < y and y > z` is not. A malformed near-tag
    /// therefore passes. That direction is deliberate: the reading is the narrow one, so
    /// every finding is a true positive and the clause can gate, where a loose reading
    /// would fire on ordinary prose that spells a comparison.
    NoXmlTags,
    /// `leading-dot-slash`: the value is a relative path starting with `./`.
    LeadingDotSlash,
}

/// `hyphen-placement`'s expression: optional non-empty segments joined by single
/// hyphens. Anchored, so it decides the whole value.
const HYPHEN_PLACEMENT_PATTERN: &str = r"^([^-]+(-[^-]+)*)?$";

/// `no-xml-tags`' expression: one well-formed start, end, or empty-element tag —
/// `<name>`, `</name>`, `<name/>`, `<name attr="v">`. Unanchored: a tag anywhere in the
/// value is the violation.
const NO_XML_TAGS_PATTERN: &str = r#"</?[A-Za-z_:][-A-Za-z0-9._:]*(\s+[A-Za-z_:][-A-Za-z0-9._:]*\s*=\s*("[^"]*"|'[^']*'))*\s*/?>"#;

/// `leading-dot-slash`'s expression: the value starts with `./`.
const LEADING_DOT_SLASH_PATTERN: &str = r"^\.\/.*";

/// Compile one shape's [`pattern`](Shape::pattern) — the one home of the
/// name-to-expression mapping, so a compiled form can never pair a shape with another's
/// expression. Compilation cannot fail: the patterns are crate constants, exercised by
/// `tests/it/shape_predicate.rs`, so the shape's own judge never reaches for a fallible
/// path at check time.
fn compile_shape_pattern(shape: Shape) -> regex::Regex {
    regex::Regex::new(shape.pattern())
        .unwrap_or_else(|error| panic!("`{}`'s pattern is a valid regex: {error}", shape.name()))
}

impl Shape {
    /// This shape's declared name — the spelling the lock's `shape` column carries and
    /// the author names in the SDK.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Shape::HyphenPlacement => "hyphen-placement",
            Shape::NoXmlTags => "no-xml-tags",
            Shape::LeadingDotSlash => "leading-dot-slash",
        }
    }

    /// Parse a declared shape name into its [`Shape`], or `None` when it names no member
    /// of the closed set. The single home of the shape name table.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Shape> {
        match name {
            "hyphen-placement" => Some(Shape::HyphenPlacement),
            "no-xml-tags" => Some(Shape::NoXmlTags),
            "leading-dot-slash" => Some(Shape::LeadingDotSlash),
            _ => None,
        }
    }

    /// The regex this shape is decided by, paired with [`match_holds`](Shape::match_holds).
    /// The engine judges by it and [`crate::schema`] projects it, so the gate and the
    /// keystroke check one expression rather than two that could drift.
    #[must_use]
    pub fn pattern(self) -> &'static str {
        match self {
            Shape::HyphenPlacement => HYPHEN_PLACEMENT_PATTERN,
            Shape::NoXmlTags => NO_XML_TAGS_PATTERN,
            Shape::LeadingDotSlash => LEADING_DOT_SLASH_PATTERN,
        }
    }

    /// Whether matching [`pattern`](Shape::pattern) means the shape **holds** (`true`) or
    /// is **violated** (`false`) — a shape stating what a value must be reads positively,
    /// one stating what it must not carry reads negatively, and the regex crate spells no
    /// lookaround to collapse the two.
    #[must_use]
    pub fn match_holds(self) -> bool {
        match self {
            Shape::HyphenPlacement => true,
            Shape::NoXmlTags => false,
            Shape::LeadingDotSlash => true,
        }
    }

    /// Whether `value` holds this shape.
    ///
    /// One compiled static per variant, selected by an exhaustive match: a fourth shape
    /// stops compiling here rather than resolving to no expression and reading as held.
    #[must_use]
    pub fn admits(self, value: &str) -> bool {
        static HYPHEN_PLACEMENT: LazyLock<regex::Regex> =
            LazyLock::new(|| compile_shape_pattern(Shape::HyphenPlacement));
        static NO_XML_TAGS: LazyLock<regex::Regex> =
            LazyLock::new(|| compile_shape_pattern(Shape::NoXmlTags));
        static LEADING_DOT_SLASH: LazyLock<regex::Regex> =
            LazyLock::new(|| compile_shape_pattern(Shape::LeadingDotSlash));

        let pattern: &regex::Regex = match self {
            Shape::HyphenPlacement => &HYPHEN_PLACEMENT,
            Shape::NoXmlTags => &NO_XML_TAGS,
            Shape::LeadingDotSlash => &LEADING_DOT_SLASH,
        };
        pattern.is_match(value) == self.match_holds()
    }

    /// What this shape demands, in the prose a finding quotes — the teaching a clause's
    /// own guidance then widens on.
    #[must_use]
    pub fn demand(self) -> &'static str {
        match self {
            Shape::HyphenPlacement => {
                "a hyphen may not lead, trail, or double — the value is segments joined \
                 by single hyphens"
            }
            Shape::NoXmlTags => "the value carries no XML tag",
            Shape::LeadingDotSlash => "the value is a relative path starting with `./`",
        }
    }
}

/// The unit an [`Extent`](Predicate::Extent) bound is measured in — the closed set of
/// stable render-side size proxies. Token count is deliberately absent: it moves when a
/// tokenizer or model updates, and a verdict that changes with no diff is not a gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtentUnit {
    /// The rendered line count.
    Lines,
    /// The rendered character count.
    Characters,
}

impl ExtentUnit {
    /// This unit's declared name — the spelling the lock's `unit` column carries and the
    /// author names in the SDK. The single home of the unit name table.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            ExtentUnit::Lines => "lines",
            ExtentUnit::Characters => "characters",
        }
    }

    /// Parse a declared unit name into its [`ExtentUnit`], or `None` when it names no
    /// member of the closed set — the admissibility of an author's unit, refused at load.
    #[must_use]
    pub fn from_name(name: &str) -> Option<ExtentUnit> {
        match name {
            "lines" => Some(ExtentUnit::Lines),
            "characters" => Some(ExtentUnit::Characters),
            _ => None,
        }
    }
}
