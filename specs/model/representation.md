# Representation — member · kind · layout · locus · nesting

Layer 1 of the model: the harness as a typed forest of nested members,
rooted at the harness itself. The value is the contract over it
(`contract.md`), but everything the contract can reach, this layer models.

## member

One authored unit: an instance of a kind. A member carries

- an **identity**, spelled as an **address**: `<kind>:<name>` for a
  top-level member, `<host-address>/<kind>/<key>` for a nested one, as deep
  as the model nests, and `/<leaf>` beneath it; every name, key and leaf is
  one segment (a leaf's child path joins with `.`), so a member address has
  an odd segment count and a leaf's an even one — one grammar every row
  spells and every verb accepts; resolution is total — an address names
  exactly one thing or the verb refuses — and coincident addresses are a
  malformed lock, so a key is unique under its host and two nested members
  composing one address refuse at compose, naming the address and its host; a name derived from a field is opaque behind any
  path-derived prefix, and a member's placement is its own path fact,
  declared where its kind's templates cannot place its name whole, carried
  on its lock row, and never parsed out of its identity; the grammar has no
  escaping, so a name, key or leaf that cannot be spelled as one segment (a
  hook matcher holding `/`) is refused, never encoded,
- typed **fields**, projected to frontmatter or structured config,
- **prose** — its authored words, copied verbatim, byte-for-byte,
- **edges** — its declared references (`contract.md`),
- and, when its kind nests, **nested members**.

## kind

The type of a member. A kind declares

- the **field schema**,
- the **content** — `file`: the body is one verbatim prose value (the
  default; what install hoists), or a **layout** (below),
- the **edge fields** — which fields are references, and to what. An
  embedded kind's edge field may be declared **many**: its value is an
  ordered list of addresses, each element one edge that resolves, refuses
  when it dangles and counts toward degree as a single edge does, and a
  render reads the resolved targets in that order. The list is a typed
  value on the wire, never a delimiter inside a string leaf, since
  splitting a leaf is mining. Only an edge field takes a list; a prose leaf
  is one string. An edge to an embedded member may name the composed value
  itself: the program resolves it to the address where it is composed, so
  the target's identity travels by import as a kind's does, never as an
  address spelled by convention. A value composed nowhere is a dangling
  edge and one composed in two places is ambiguous, both refused at emit.
  An edge field to the requirement kind may declare that, left absent, it
  takes each requirement the nearest enclosing member satisfies; the
  program writes those edges to the lock as the node's own. It is a fact
  of the field, so emit branches on no field's name, and any kind may
  declare it. So is refusing a cycle: an edge field between members of one
  kind may declare its edges acyclic, and emit refuses a composition whose
  edges through it lead back to where they start, naming the cycle,
- a **format**, one of a closed set the engine implements
  (`yaml-frontmatter`, `json-document`, `toml-document`), each with two
  one-way faces: the canonical writer for projections and the lenient reader
  for sources, never a round trip, the reader declaring the leniency it
  forgives. A structured sublanguage is a field naming a schema, never
  syntax spelled as constant text. An **embedded**-locus kind renders
  through its kind's render hook, writer-only, a projection whose facts are
  declared (`pipeline.md`, "The lock") and never read back. A rendered
  reference to an edge field's target comes from the engine's facts about it
  (name, address, kind, projection path relative to the host's), never from
  instance prose, so it is true by construction. A target that owns no
  projection (a tool, a requirement) has no path: an edge to it resolves,
  and a render that reads its path refuses at emit, so a link to nothing
  never renders. A format omitting a declared edge is a clause's finding.
- and, when it nests, a **template** per inner layer: the child kind, plus
  the path pattern (relative to the parent's unit) when children are files.
  A nested member's kind is declared by its host's template or admission,
  as a file's is by its position, so a nested kind is extended by an
  extended host naming the subkind as its child.

A kind is data, never code, its extractor composed from that data; its
identity travels by import, never by string. Built-in and user-declared
kinds are the same construct — ownership, not privilege (`../builtins.md`) —
and a kind may **extend** another. A subkind keeps its base's facts, adds
fields, edge fields and counsel, and governs a locus within its base's;
every selection of the base binds its document, and its fields live where
the base's format admits them, never as an undocumented key. Keeping the
base's name it is a relocation, which replaces the built-in there; any other
kind of a built-in's name is refused. Every kind, at any locus, is made by
the one kind constructor: locus is a fact the kind declares, never a species
of kind with a constructor of its own. A kind carries no ownership or amend
authority: who may change a kind or its members is the consumer's rule,
never a temper fact.

## layout

A kind's declared template over its body's heading tree. It structures the
body and nothing else: the format's other slots, frontmatter among them,
read as on a `file`-content kind, and the document's identity follows its
kind's locus as any file member's does. Exactly three primitives:

- **prose** — a verbatim span; a region may be an import, a declared
  reference resolving to a file's contents, fingerprinted and refusing
  when dangling. Only a prose region imports; a member collection never
  does, since a member held in its own file is a nested-file member,
- a **field section** — the heading naming its slot, whose span fills it;
  a heading names a slot when the two agree in their ASCII letters and
  digits, case aside. A slot the kind marks as an edge field declares the
  member's edges (`satisfies` among them), its entries addresses. A layout
  member's edges are declared there, in its own document, never by the
  program that declares its kind, since a link held away from its author's
  hand rots,
- a **member collection** — a heading whose child headings are each one
  member of a named kind, identity the slugged heading, so a retitle
  without an explicit key is a delete and a create. An entry is a member
  in every respect — selected, judged, addressed as any of its kind — read
  off the host's layout, source, never projection, with no format of its own.

A lone leading heading is the document's title: its span is the document's
own `prose`, and the regions bind to its child headings. Regions bind in
their declared order. A field section binds only the heading naming its
slot, so a missing section reads empty and no later heading shifts into it.
A member collection, which no heading names, binds the next heading that
names no later field. Two field slots of one layout that agree in letters
and digits are refused, since no heading could name just one of them. A
layout admits no syntax beyond markdown's own and has one face, the
reader: the document is
the authored home, read, never regenerated. What does not fit the three
primitives is two kinds, or it is prose. Regions state what may appear,
never what must: a document conforms with a region empty, and any floor —
a required section, a minimum member count — is a dialable clause. A region
that can never carry a byte (a verbatim prose region past the first, with no
import) is inadmissible, as a vacuous clause is.

## locus

Where a member serializes. Three spellings:

- **file** — the member owns a file at a path its kind governs through one
  or more **templates**, each literal segments with at most one `*`,
  optionally under a leading `**/` and with at most one interior `**` after
  literal segments (a folder the runtime searches recursively), less the
  paths the kind declares **excluded**, a directory excluding what lies
  beneath it. An exclusion is a literal path the template matches or a
  directory it reaches beneath; one carrying a wildcard, or one the template
  cannot reach, refuses at load, since it states nothing. Any other pattern syntax refuses at load; names narrow by
  clause, never by pattern. A placed member's identity joins every span a
  wildcard covers with `:`, leaving out the literal folders, so two
  documents whose spans join alike are coincident addresses, refused naming
  both paths. A document's kind is declared by its position alone, so two
  kinds never govern one document (a subkind's is its base's), judged per
  document and answered by excluding it from the kind that does not own it;
  a registration kind's starless locus names its manifest and governs no
  document. A file locus may declare a commitment class of **local**:
  per-machine and uncommitted, the kind reviewed and its documents not. A
  local member is read-side only — the governed source, read at check under
  its kind's format, never an emit input or target (`pipeline.md`) — and its
  rows derive at read time, never in the lock,
- **embedded** — the member lives inside its parent's body, loading through
  its host, never on its own, so it registers nothing — a non-empty
  registration is a well-formedness fault, or
- **nested file** — the member's path composes from its host's unit and
  the host template's path pattern; the child kind governs no path itself.
  A path another kind's file locus governs leaves every host template's
  discovery, that path and no other, so one path is one member: a declared
  locus is reviewed authorship, a host template a default.

## nesting

A kind may template inner layers of members, to arbitrary depth; a nested
member is a full member with its own kind — one member type, never a
parallel value shape. Nesting is **model containment** and locus is
**serialization**, and the two are orthogonal: a skill's bundled reference
documents are nested in the model yet own their files; a spec invariant is
nested and embedded in its document. An embedded member's facts reach the
lock one of two declared ways: carried from the composing program — a
projection is never mined for them (`pipeline.md`, "Emit") — or read off a
layout host's document under its declared layout. A prose **leaf** — one
addressable authored string — is a nested member at the finest grain; every
nested member's own span is its reserved `prose` leaf, cut at the first
child heading. An embedded member type declares no host: which types may
compose a kind's body is the adopting corpus's **admission** — a contract
declaration over the host kind — so one type means the same in every body
that admits it, a shipped kind's included (`../builtins.md`). Where a host
declares admission, the admitted kinds are the whole of its members' bodies:
a bare prose span in a composed body, or a body that is prose alone, refuses
at emit unless the admission names prose, so a block type's admission is a
check an untyped span cannot step around. Text the product writes in full
(its counsel, or wording the product supplies in full) is not the corpus's
prose and takes no admission check. Nor does a guidance rule: it projects a
kind's counsel, a typed fact of the kind judged as kind data
(`contract.md`), never an untyped span of a member's body. A host that declares no
admission composes prose alone. The engine
ships no block vocabulary: the member types a body grains into (an
orientation, a directive, a step) are declared kinds, which the engine
resolves without understanding them. The opt-in patterns ship one
(`../distribution.md`, "What ships") as ordinary declared kinds an adopter
uses, extends or replaces, so nothing in it is engine behavior.

## The root member

The harness itself is a member — the root of the forest. Its kind's template
names the top layers (`.claude/`, the memory files, settings), the contract
attaches to it as to any member, and harness-wide declarations are its
fields — the enforcement mode among them — overridable per member, never
per path, since a path is only where a member serializes. Its
address is `root`, so a member it hosts (a tool, a requirement) is a nested
member, `root/<kind>/<key>`, whose leaves reach the lock and the read verbs
like any nested member's, and whose containment is an edge from the root.

## Reach

- Structured config trees (`settings.json`, `.mcp.json`, a plugin's
  manifests) are **manifests**: projections of a controlled segment of their
  container member — its fields, its members' registration facts, derived
  aggregates like the permission list. A registration member (a hook, an MCP
  server) is a file-less kind at a collection address within the manifest
  its locus names; unschematized keys remain as opaque fields, named. A
  collection address holds only entries that are members, each with an
  identity and a channel; a keyed map whose entries have neither (settings'
  `env`) is a typed field of its container. A registration kind declares the
  entry shape of its collection address from a closed set the engine
  implements, and reading and writing dispatch on that declared shape, never
  on which collection the entry sits in. No transform language over entry
  values exists: the closed set keeps decomposition decidable, and a new
  manifest format is a declaration, never an engine branch.
- Claude Code's artifact levels — user, project, project-local, enterprise —
  are peer forests of one shape, merged at runtime by the surface per
  documented, cited per-kind precedence. temper governs the project forest,
  including the local-locus members its committed kinds declare
  (`adoption.md`, the discovery override); another level is another target
  path, never a model change.
- The engine is corpus-generic — any corpus of authored artifacts can be
  modeled as members and gated — but exactly one governed corpus ships: the
  harness. A second corpus is a feature, never a founding assumption.
