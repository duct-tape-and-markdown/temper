# Spec system — the corpus's own form

The corpus is the source of truth for intent and contract; code is the truth
below the line it draws. If they disagree on intent, the corpus wins — fix
the code, or amend the corpus if intent has shifted. The pipeline reconciles
the two every tick.

## Document kinds

Four, by placement:

- **intent** (`intent.md`) — why, the spine rule, the invariants, positioning.
- **model** (`model/*.md`) — the kernel: one file per layer, one section per
  noun. The stable center.
- **facts & delivery** (`builtins.md`, `distribution.md`) — what ships, how
  it is delivered, what gates the release.
- **process** (`process/*.md`) — how the corpus itself works. How code
  enters the repository, the engineering posture, is harness and never a
  corpus page: it loads at write time through the engineering playbook,
  while a corpus page reaches a build only when an entry cites it, so the
  spec locus never widens over the harness and the corpus stays intent
  alone.

## Form rules

- **Thing-oriented.** A noun lives in exactly one section of one model file.
  Changing a noun touches one file.
- **Contained.** A file reads stand-alone; cross-file references are few and
  explicit. Sections are the addressable grain.
- **Present tense; history evicted.** Body text states current intent: the
  rule, the failure it prevents, and any rejected alternative that still
  binds ("X is not done, because Y"). The story of how it came to be, what
  was argued and what was rejected, is history and lives in git: commit
  bodies and tags, never inline, and no decisions log beside the corpus.
- **The spec states the product's intent.** Whether the code conforms is the
  loop's job: plan reconciles code against the corpus, and a claim the code
  does not meet is an entry, never an edit to the claim. A claim is cut only
  by a ruling that it is no longer intent. Each claim's holder is a test, a
  clause or review, and a review-only claim is the queue for a pin.
- **Equal representation.** The corpus owns intent and the model's shape;
  code owns all mechanism and all instance data — the predicate enum, the
  default contracts' clauses, the external-fact citations. The corpus never
  enumerates what code enumerates.
- **Budgets are a review trigger, never a cap.** intent ~100 lines, a model
  file ~150. A file past its budget is read for restated code or hoarded
  history, and either is cut. A file the kernel grew is not: it grows, and
  the commit says so, or it splits along a seam its nouns already have.
  Meaning is never trimmed to fit a number.
- **External facts cited at the point of enforcement.** A claim about a
  format the outside world owns carries its source and retrieval date where
  it is enforced — a clause's `cite` — and is verified against current docs
  when written, never encoded from memory. The corpus states only the rule
  that this must hold.
- **One name per concept.** The kernel nouns are API. Search before coining;
  new coinage is ratification-tier, and plain words beat metaphor.
- **No middles.** Body text admits no state defined by its own transition —
  no "yet", no "until", no residual, no roadmap. A fact that names its own
  replacement belongs to the queue or the fork board, never the corpus,
  because the corpus restating the roadmap is a second, unchecked home. A
  design states as one plain sentence, with no exempting clause. Two states,
  never three: a third state costs a case in every seam. The name is the
  spec: where a verb or noun diverges from its plain reading, the reading
  wins. A declared surface ships with its consumer, never ahead of it: a
  column, field or option nothing reads is untestable, so it is not
  declared, and a surface typed only to be refused is no exception.

## Change ceremony

A change to `model/` is deliberate: one ruling per `specs:` commit. The
commit updates the section it governs to the new truth, and its body carries
the why and the rejected alternatives. Tag the pre-state when the change
retires a noun or a mechanism, so the retired text stays one `git show`
away. A `specs:` commit belongs to the
session, where the human is in the loop — never to an autonomous phase; the
session verifies its own draft against corpus and code before it lands, and
that verification is nobody else's to perform after the fact. A dissolution
names what it retires; derived layers demolish only what a ruling names.

## Depth rule

The corpus owns WHAT and WHY; code owns HOW. State a fact here only if code
changing should not be free to change it. If an implementer can change a
detail without breaking intent, the detail belongs to code.
