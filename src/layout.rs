//! The layout-document reader — the typed reading of a `layout`-content document's
//! heading tree into fields, edges, members, and prose.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::extract;

/// The reserved leaf key a nested member's **own span** lands under — the text directly
/// under the member's heading, before its first child heading. The name is the
/// one `representation.md` and the SDK already spell a member's verbatim authored words
/// with, so the leaf key names at leaf grain what the member-level value names at member
/// grain: `<host-address>/<kind>/<key>/prose`. It is reserved on both halves — a child
/// heading slugging to it refuses loud ([`LayoutError::ReservedLeaf`]), the way the SDK
/// refuses a composed leaf of the same name.
pub const OWN_SPAN_LEAF: &str = "prose";

/// A declared **layout** — the ordered regions a `layout`-content kind's body is read as,
/// each one of the three corpus primitives ([`LayoutRegion`]). The regions are the
/// declared template; matching them against a member's actual heading tree is the
/// reader's job, not this fact's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// The layout's regions, in declared document order.
    pub regions: Vec<LayoutRegion>,
}

/// One region of a [`Layout`] — a single corpus primitive over the body's heading tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutRegion {
    /// **prose** — a verbatim span, or, when `import` is declared, a reference resolving
    /// to a file's contents (fingerprinted, refusing when dangling — the resolver's job).
    Prose {
        /// The import reference this region resolves from, when it imports a file's
        /// contents rather than carrying its own verbatim words.
        import: Option<String>,
    },
    /// **field section** — a heading whose span fills the named field `slot`.
    Field {
        /// The field slot the heading's span fills.
        slot: String,
    },
    /// **member collection** — a heading whose child headings are each one member of the
    /// named kind; a member's identity is its slugged child heading, or `key` when an
    /// explicit one is declared (surviving a retitle).
    Collection {
        /// The child member kind each child heading instantiates.
        member_kind: String,
        /// An explicit identity key overriding the slugged heading, when declared.
        key: Option<String>,
    },
}

/// The typed reading of a `layout`-content document: what emit derives its
/// declaration rows from and the gate reads its fields off, all off the one authored
/// source. Field sections fill named [`fields`](LayoutReading::fields); member
/// collections yield [`members`](LayoutReading::members) carrying slugged-heading (or
/// explicit-key) identity; verbatim prose regions land in
/// [`prose`](LayoutReading::prose), in document order. The document is never written
/// back — it is the source, read (`pipeline.md`, "Emit").
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LayoutReading {
    /// Each field section's named slot filled by its heading's verbatim span.
    pub fields: BTreeMap<String, String>,
    /// Each **edge** section's slot mapped to its parsed address entries, in document
    /// order. A field section whose slot the kind marks as an edge field carries
    /// addresses, not a verbatim span, so its entries land here rather than in
    /// [`fields`](LayoutReading::fields) — `satisfies` among them.
    pub edges: BTreeMap<String, Vec<String>>,
    /// Each member collection's members, in document order — one per child heading of
    /// a collection heading.
    pub members: Vec<LayoutMember>,
    /// Each verbatim prose region's span, in document order (an importing prose region
    /// is out of this reader's scope and lands empty).
    pub prose: Vec<String>,
}

/// One member read off a layout document's member collection: its child kind, its
/// identity (the slugged heading, or the explicit key when the collection declares
/// one — surviving a retitle of the heading), the authored heading it was read from,
/// and its own leaves (the immediate deeper sub-headings' spans, keyed by slug, plus
/// the member's own span under the reserved [`OWN_SPAN_LEAF`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutMember {
    /// The child kind this member instantiates — the collection region's `member_kind`.
    pub member_kind: String,
    /// The member's identity: the slugged child heading, or the explicit key's value
    /// when the collection declares a `key` (stable across a heading retitle).
    pub key: String,
    /// The authored child heading this member was read from — its identity source when
    /// no explicit key overrides, so a retitle without an explicit key is a delete and a
    /// create, never a rename the reader reconciles.
    pub heading: String,
    /// The member's own prose leaves — its immediate deeper sub-headings' spans, keyed
    /// by the slug of each sub-heading, plus the member's **own span** under the
    /// reserved [`OWN_SPAN_LEAF`] key when it authored one: the text directly under its
    /// heading, cut at the first child heading. An own span that is blank
    /// authored nothing, so it declares no leaf.
    pub leaves: BTreeMap<String, String>,
}

/// The failures a layout read surfaces loud — each naming the file, and the heading at
/// fault where the fault is structural, never a degraded empty reading (invariant 6:
/// loud or nothing). An unfilled region is not among them: a region states what may
/// appear, never what must, so it reads empty. What refuses is a document the reader
/// cannot load at all, or malformed structure it cannot place.
#[derive(Debug, thiserror::Error, miette::Diagnostic)]
pub enum LayoutError {
    /// A layout document could not be read off disk.
    #[error("failed to read {path}")]
    #[diagnostic(code(temper::layout::io))]
    Io {
        /// The path that failed to read.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// A layout document's bytes are not valid UTF-8, so no heading tree can be cut
    /// from them — the document refuses in the layout vocabulary rather than as an
    /// uncoded I/O string.
    #[error("{path} is not valid UTF-8")]
    #[diagnostic(code(temper::layout::not_utf8))]
    NotUtf8 {
        /// The offending file.
        path: PathBuf,
        /// The decode error.
        #[source]
        source: std::string::FromUtf8Error,
    },

    /// A collection declares an explicit identity `key`, but a member carries no
    /// sub-heading of that name to read the key from.
    #[error(
        "{path}: collection member `{heading}` has no `{key}` sub-heading for its explicit key"
    )]
    #[diagnostic(code(temper::layout::missing_key))]
    MissingKey {
        /// The layout document at fault.
        path: PathBuf,
        /// The member heading missing the key sub-heading.
        heading: String,
        /// The declared key sub-heading name.
        key: String,
    },

    /// The document carries a top-level heading the layout's regions never admit —
    /// structure no primitive covers (`representation.md`: "two kinds, or it is prose").
    #[error(
        "{path}: heading `{heading}` fits no declared layout region; a field section's \
         heading names its slot, case and punctuation aside (`## Depends on` names \
         `dependsOn`)"
    )]
    #[diagnostic(code(temper::layout::unadmitted))]
    Unadmitted {
        /// The layout document at fault.
        path: PathBuf,
        /// The unadmitted heading.
        heading: String,
    },

    /// A collection member carries a sub-heading slugging to the reserved
    /// [`OWN_SPAN_LEAF`] key, which the member's own span already claims — a coincident
    /// leaf address, refused the way a coincident lock address is, never
    /// resolved by precedence.
    #[error(
        "{path}: collection member `{heading}` has a `{leaf}` sub-heading, the reserved key its own span lands under"
    )]
    #[diagnostic(code(temper::layout::reserved_leaf))]
    ReservedLeaf {
        /// The layout document at fault.
        path: PathBuf,
        /// The member heading whose sub-heading collides.
        heading: String,
        /// The reserved leaf key the sub-heading slugged to.
        leaf: String,
    },

    /// A collection region bound a heading with children, while a later collection —
    /// any one, not only the next, short of a bound field between them — stayed unbound:
    /// the heading's structure was swallowed by the wrong collection, shifting every
    /// later binding — a missing-section shift: a declared section is absent, so its
    /// position consumes an unrelated heading. A field section binds only the heading
    /// naming it, so it never consumes or starves; one that binds ends the suspicion,
    /// since a heading before it cannot belong to a region after it. It takes two
    /// top-level headings to reach; a lone leading one is the document's title, which
    /// binds one level down rather than shifting.
    #[error(
        "{path}: heading `{swallowed}` has children but was consumed by {consumed_slot}, leaving {starved_slot} unbound"
    )]
    #[diagnostic(code(temper::layout::swallowed_heading))]
    SwallowedHeading {
        /// The layout document at fault.
        path: PathBuf,
        /// The heading whose children were swallowed.
        swallowed: String,
        /// The collection that wrongly consumed the heading.
        consumed_slot: String,
        /// The collection left unbound because its heading was consumed.
        starved_slot: String,
    },
}

impl From<crate::hash::ReadUtf8Error> for LayoutError {
    fn from(err: crate::hash::ReadUtf8Error) -> Self {
        match err {
            crate::hash::ReadUtf8Error::Io { path, source } => Self::Io { path, source },
            crate::hash::ReadUtf8Error::NotUtf8 { path, source } => Self::NotUtf8 { path, source },
        }
    }
}

impl Layout {
    /// Read `body` under this declared layout, off the document at `source_path` (named
    /// only in diagnostics). The regions map in document order onto the body's top-level
    /// headings ([`extract::body_heading_tree`]): a field section fills its slot with
    /// the heading's verbatim span — unless the slot is one of `edge_fields`, when its
    /// entries are parsed as addresses into [`edges`](LayoutReading::edges) instead — a
    /// member collection turns each child heading into a member, and a verbatim prose
    /// region takes the document preamble. A region the document has no heading for reads
    /// empty — a region states what may appear, never what must — so one layout serves a
    /// tree ranging from prose-only to fully membered. An explicit key with no sub-heading,
    /// or a top-level heading no region admits, still refuses loud ([`LayoutError`]).
    ///
    /// A **lone leading heading is the document's title**: one top-level heading with
    /// nothing before it binds the regions to its *children*, and its own span — cut at
    /// its first child heading — is what a verbatim prose region takes in place of the
    /// blank preamble, dropped like any preamble when the layout declares no such
    /// region. Every other shape leaves the top level as the regions' ground: prose
    /// before the heading, two or more top-level headings, or no heading at all.
    ///
    /// # Errors
    ///
    /// Returns a [`LayoutError`] naming the file and heading when the document carries
    /// structure the declared layout cannot place.
    pub fn read(
        &self,
        body: &str,
        source_path: &Path,
        edge_fields: &BTreeSet<String>,
    ) -> Result<LayoutReading, LayoutError> {
        // The one door every parse of a layout document comes through, so the count is the
        // pass's true parse total (`drift::layout_document_parse_count`) — counted here
        // rather than per caller for the reason the read count is counted at its own door.
        crate::drift::increment_layout_document_parses();
        let top = extract::body_heading_tree(body);
        let preamble = extract::body_preamble(body);
        // `leading` is the load-bearing half of the title rule: prose before the heading
        // means the author wrote a preamble under a section heading, not a title, and
        // binding one level down there would lose the section's every member.
        let title = (top.len() == 1 && preamble.trim().is_empty()).then(|| &top[0]);
        let tree: &[extract::HeadingNode] = match title {
            Some(node) => &node.children,
            None => &top,
        };
        let prose_span = match title {
            Some(node) => extract::body_preamble(&node.body),
            None => preamble,
        };
        let mut reading = LayoutReading::default();
        let mut cursor = 0;
        let mut preamble_taken = false;
        // The first collection that bound a heading with children, held until a field
        // binds its own heading or every later region is judged: a later collection left
        // unbound before then means that heading's structure was swallowed, however far
        // downstream.
        let mut swallowed: Option<(String, String)> = None;

        for (index, region) in self.regions.iter().enumerate() {
            match region {
                LayoutRegion::Prose { import } => {
                    let span = if import.is_none() && !preamble_taken {
                        preamble_taken = true;
                        prose_span.trim().to_string()
                    } else {
                        String::new()
                    };
                    reading.prose.push(span);
                }
                LayoutRegion::Field { slot } => {
                    // A field binds only the heading that names it, so a missing section
                    // reads absent and the next heading stays for the region it names.
                    // A name-bound field is never a swallow, neither recording one nor
                    // starved by one: no collection can take the heading naming it.
                    // Binding clears any pending swallow: regions bind in declared order,
                    // so a heading before this one cannot belong to a region after it.
                    let Some(node) = tree
                        .get(cursor)
                        .filter(|node| names_slot(&node.heading, slot))
                    else {
                        continue;
                    };
                    cursor += 1;
                    swallowed = None;
                    if edge_fields.contains(slot) {
                        reading
                            .edges
                            .insert(slot.clone(), parse_edge_entries(&node.body));
                    } else {
                        reading
                            .fields
                            .insert(slot.clone(), node.body.trim().to_string());
                    }
                }
                LayoutRegion::Collection { member_kind, key } => {
                    // No heading left for the collection, or the next one names a later
                    // field: it reads with zero members, leaving that heading to its field.
                    let Some(node) = tree.get(cursor).filter(|node| {
                        !names_later_field(&node.heading, &self.regions[index + 1..])
                    }) else {
                        if let Some((swallowed, consumed)) = swallowed {
                            let collection_name = format!("{member_kind} (collection)");
                            return Err(LayoutError::SwallowedHeading {
                                path: source_path.to_path_buf(),
                                swallowed,
                                consumed_slot: consumed,
                                starved_slot: collection_name,
                            });
                        }
                        continue;
                    };
                    cursor += 1;
                    if swallowed.is_none() && !node.children.is_empty() {
                        swallowed = Some((node.heading.clone(), member_kind.clone()));
                    }
                    for child in &node.children {
                        reading.members.push(read_collection_member(
                            child,
                            member_kind,
                            key,
                            source_path,
                        )?);
                    }
                }
            }
        }
        // Every top-level heading the regions did not consume is structure no primitive
        // admits — loud, never silently dropped.
        if let Some(extra) = tree.get(cursor) {
            return Err(LayoutError::Unadmitted {
                path: source_path.to_path_buf(),
                heading: extra.heading.clone(),
            });
        }
        Ok(reading)
    }
}

/// Whether `heading` names the field `slot`: both reduce to the same [`slot_key`], so
/// case and punctuation aside (`Depends on` names `dependsOn`).
fn names_slot(heading: &str, slot: &str) -> bool {
    slot_key(heading) == slot_key(slot)
}

/// Whether `heading` names any field region in `later`.
fn names_later_field(heading: &str, later: &[LayoutRegion]) -> bool {
    later
        .iter()
        .any(|region| matches!(region, LayoutRegion::Field { slot } if names_slot(heading, slot)))
}

/// The key a heading and a field slot are compared on: their ASCII alphanumerics,
/// lower-cased, everything else dropped. Two slots of one layout sharing a key cannot
/// both be named, which admissibility refuses.
#[must_use]
pub fn slot_key(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// Read one collection member off its child heading `node`: its identity is the
/// slugged heading, or — when the collection declares an explicit `key` — the slug of
/// the value under the member's `key` sub-heading, which a heading retitle leaves
/// untouched. Its leaves are the member's immediate sub-headings' spans, keyed by slug,
/// plus its **own span** under the reserved [`OWN_SPAN_LEAF`] key — the text directly
/// under the member's heading, cut at the first child heading, which `node.body`
/// carries the sub-headings' text along with. Every authored span reaches a leaf this
/// way (invariant 6), so a member's own paragraph is addressable exactly as a
/// sub-heading's is.
///
/// The identity resolves off the sub-heading leaves alone, before the own span joins
/// them: an explicit `key` names a sub-heading the author wrote, never the span the
/// reader derived.
fn read_collection_member(
    node: &extract::HeadingNode,
    member_kind: &str,
    key: &Option<String>,
    source_path: &Path,
) -> Result<LayoutMember, LayoutError> {
    let mut leaves = BTreeMap::new();
    for child in &node.children {
        let slug = slugify(&child.heading);
        if slug == OWN_SPAN_LEAF {
            return Err(LayoutError::ReservedLeaf {
                path: source_path.to_path_buf(),
                heading: node.heading.clone(),
                leaf: OWN_SPAN_LEAF.to_string(),
            });
        }
        leaves.insert(slug, child.body.trim().to_string());
    }
    let identity = match key {
        None => slugify(&node.heading),
        Some(key) => {
            let slug = slugify(key);
            let value = leaves.get(&slug).ok_or_else(|| LayoutError::MissingKey {
                path: source_path.to_path_buf(),
                heading: node.heading.clone(),
                key: key.clone(),
            })?;
            slugify(value)
        }
    };
    // The own span: `node.body` runs to the member's end, sub-headings included as text,
    // so the preamble of that span — the same fence-aware cut `body_preamble` makes for a
    // document's leading prose region — is exactly the text the member itself authored.
    let own_span = extract::body_preamble(&node.body).trim().to_string();
    if !own_span.is_empty() {
        leaves.insert(OWN_SPAN_LEAF.to_string(), own_span);
    }
    Ok(LayoutMember {
        member_kind: member_kind.to_string(),
        key: identity,
        heading: node.heading.clone(),
        leaves,
    })
}

/// Parse an edge slot's heading span into its ordered address entries: one entry per
/// non-empty line, a leading markdown list marker (`-`/`*`/`+`) and surrounding
/// whitespace stripped. The authored form a `satisfies` (or other edge-field) section
/// lists its targets as — bare requirement names for `satisfies`, `kind:name` addresses
/// for a declared relationship.
fn parse_edge_entries(span: &str) -> Vec<String> {
    span.lines()
        .map(|line| line.trim().trim_start_matches(['-', '*', '+']).trim())
        .filter(|entry| !entry.is_empty())
        .map(str::to_string)
        .collect()
}

/// Slugify a heading (or explicit-key value) into a stable identity token: ASCII
/// alphanumerics lower-cased, every other run collapsed to a single `-`, leading and
/// trailing `-` trimmed. The identity a member collection keys on when no explicit key
/// overrides — `## Baked projection` → `baked-projection`.
fn slugify(text: &str) -> String {
    let mut out = String::new();
    let mut pending_sep = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_sep && !out.is_empty() {
                out.push('-');
            }
            pending_sep = false;
            out.push(ch.to_ascii_lowercase());
        } else {
            pending_sep = true;
        }
    }
    out
}
