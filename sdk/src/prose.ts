/**
 * Prose — one field type. A member's words are data the
 * member declares: `file()` for a document that keeps its medium, an inline
 * {@link Text} for short prose — spelled `` text`…` `` or `span()` — and `blocks()`
 * for a composed body that interleaves verbatim prose spans with embedded-member values in
 * authored order. Whatever the constructor, the words land byte-identical to their
 * authored text. The two inline spellings build the same {@link Text} and differ
 * only in where the words come from: reach for `` text`…` `` when they are literal, for
 * `span()` when they are a string the program derived — the tag's interpolations are
 * references, never words, so a computed string has no slot to ride in.
 * Interpolations in `` text`…` `` are references, two intents apart: a **mention**
 * (a {@link Mentionable}) is a declared one-way edge that moves no content, and an
 * **include** (an {@link Include}) pulls the target file's bytes into the host's emitted
 * projection. Both are authored per word and resolution-checked at emit, never mined.
 */

import type { EmbeddedMemberValue, LeafValue, Member } from "./kind.js";
import { isRootHosted, registrationOf, templatesOf } from "./kind.js";
import {
  memberAddress,
  nestedAddress,
  parseHostAddress,
  parseLeafAddress,
  parseNestedAddress,
} from "./member-address.js";

/** A declared value a mention may name — the target of the one-way citation edge. */
export interface Mentionable {
  /** The mention's rendered form and graph edge target (`kind:name` or a leaf address). */
  readonly address: string;
  /** The display text the one corpus-wide rule renders in place. */
  readonly display: string;
  /**
   * The mention's rendered form, when not {@link display}: `"path"` renders the target's
   * projection path relative to the host's own, derived at emit off both members'
   * placements — so a link to a supporting doc is the one bound spelling of where the
   * doc lands, never a hand-written restatement of it. Absent, the display renders.
   */
  readonly form?: MentionForm;
}

/**
 * How a mention renders in its host's words: `"name"` (the default) as the target's
 * {@link Mentionable.display}, `"path"` as the target's projection path relative to the
 * host's — a target that projects no file has no path, and emit refuses it by name.
 */
export type MentionForm = "name" | "path";

/** The rendering choice {@link mentionOf} takes. */
export interface MentionOptions {
  /** The form the mention renders as; `"name"` when omitted. */
  readonly as?: MentionForm;
}

/**
 * Spell a member as the {@link Mentionable} a mention carries: its own
 * {@link memberAddress}, its bare name the display text — the convention every corpus
 * repeats to cite a member from prose. A nested file child spells the host-qualified
 * address it resolves at, exactly as its declaration rows key by it.
 *
 * A user-invoked member placed under a subdirectory's own locus displays the invocation
 * spelling its placement gives instead ({@link nestedInvocation}): the address stays the
 * identity, the display is what the user types.
 *
 * `{ as: "path" }` renders the mention as the target's projection path relative to the
 * host's instead ({@link MentionForm}) — `text\`See [the reference](${mentionOf(doc, { as:
 * "path" })}).\`` in a skill body emits `reference.md`, wherever the two land.
 *
 * Given a host member and an embedded value it composes, the mention names that value
 * instead: its address is the host's own {@link memberAddress} nested by the value's kind
 * and key — the very key its declaration rows carry — and its key is the display. Whether
 * the host actually composes the value is emit's to resolve, as for every mention: a value
 * no host composes dangles there, by its address.
 */
export function mentionOf(member: Member, options?: MentionOptions): Mentionable;
export function mentionOf(host: Member, value: EmbeddedMemberValue, options?: MentionOptions): Mentionable;
export function mentionOf(
  member: Member,
  valueOrOptions?: EmbeddedMemberValue | MentionOptions,
  embeddedOptions?: MentionOptions,
): Mentionable {
  const embedded = valueOrOptions !== undefined && "key" in valueOrOptions ? valueOrOptions : undefined;
  const options = embedded === undefined ? ((valueOrOptions as MentionOptions | undefined) ?? {}) : (embeddedOptions ?? {});
  const host = memberAddress(member, isRootHosted);
  const mention =
    embedded === undefined
      ? { address: host, display: nestedInvocation(member) ?? member.name }
      : { address: nestedAddress(host, embedded.kind, embedded.key), display: embedded.key };
  return options.as === "path" ? { ...mention, form: "path" } : mention;
}

/**
 * The invocation a member nested under a subdirectory is typed by, rendered from its
 * placement, never its identity — or `undefined` for every other member. It applies to a
 * user-invoked directory unit claimed at any depth (`**\/…`), whose identity prefixes the
 * subdirectory's segments with `:` (`apps:web:deploy`): those segments are a path, so
 * they render `/`-joined ahead of the `:`-joined leaf — `/apps/web:deploy`
 * (code.claude.com/docs/en/skills, "Load skills in monorepos and subdirectories",
 * retrieved 2026-11-25). A root member's identity is its whole name and keeps it.
 */
function nestedInvocation(member: Member): string | undefined {
  const facts = member.facts;
  if (facts.locus.kind !== "at" || facts.unitShape !== "directory") return undefined;
  if (!templatesOf(facts.locus).some((glob) => glob.startsWith("**/"))) return undefined;
  if (!registrationOf(facts).some((channel) => channel.via === "user-invoked")) return undefined;
  const colon = member.name.lastIndexOf(":");
  if (colon < 0) return undefined;
  return `/${member.name.slice(0, colon).replaceAll(":", "/")}:${member.name.slice(colon + 1)}`;
}

/** One authored interpolation: position in the template plus its target. */
export interface Mention {
  readonly index: number;
  readonly target: Mentionable;
}

/**
 * An include the author interpolates into `` text`…` `` — it moves content, not a
 * citation: at emit the engine pulls the target file's bytes into the host's projection
 * at this slot and fingerprints the dependency. The path resolves against the stating
 * module ({@link moduleUrl}), never the workspace — the same anchor {@link file} takes.
 */
export interface Include {
  readonly kind: "include";
  /** Path to the include target, resolved against {@link moduleUrl}. */
  readonly path: string;
  /** The declaring module's own `import.meta.url` — what {@link path} resolves against. */
  readonly moduleUrl: string;
}

/** A `` text`…` `` interpolation — a mention (moves no content) or an include (moves content). */
export type Reference = Mentionable | Include;

/**
 * The resolution universe an authored reference is checked against at emit: the addresses
 * that resolve here and now ({@link mentionable}), and the kinds whose members the program
 * declares but does not compose ({@link deferrableKinds}) — a reference naming one of those
 * defers to `check` rather than refusing at emit.
 */
export interface MentionScope {
  /** Every address a mention may resolve against in the program's own universe. */
  readonly mentionable: ReadonlySet<string>;
  /** The discoverable (`at`-locus) kinds the program declares — the deferral signal. */
  readonly deferrableKinds: ReadonlySet<string>;
  /** Every kind the program declares — what each nested segment beneath a deferrable host must name. */
  readonly declaredKinds: ReadonlySet<string>;
  /** The kinds whose document is read in place under a declared layout — the hosts a nested address defers beneath. */
  readonly inPlaceKinds: ReadonlySet<string>;
}

/**
 * Whether an unresolved address **defers to the gate** rather than refusing at emit: a
 * host address ({@link parseHostAddress}) whose kind is one the program declares at a
 * discovery locus (an `at`-locus kind) may name a member discovered on disk, so `check`
 * owns the verdict. A member or leaf address beneath a document read in place (a host
 * whose kind declares a layout) defers too when every kind it names is declared: the
 * document hides only its keys from emit, while a misspelled kind is still the program's
 * own error. Anything else — a key missing from a composed body, a root-hosted address, a
 * bare requirement name, a name-less `kind:`, a leaf headed by a bare member id — names
 * no discoverable member and stays a dangling refusal.
 *
 * The predicate reads an address, never the reference that carries it, so a mention
 * ({@link checkMentions}) and an embedded value's edge target (`emit.ts`'s
 * `edgeTargetFacts`) draw the same boundary at the same place.
 */
export function defersToGate(address: string, scope: DeferralScope): boolean {
  const host = parseHostAddress(address);
  if (host !== undefined) return scope.deferrableKinds.has(host.kind);
  const leaf = parseLeafAddress(address);
  return nestedDefers(leaf === undefined ? address : nestedAddress(leaf.member, leaf.kind, leaf.key), scope);
}

/** The part of a {@link MentionScope} {@link defersToGate} reads — every set but the resolving one. */
export type DeferralScope = Omit<MentionScope, "mentionable">;

/** Whether a member address beneath a host defers: every kind it names declared, one of its hosts read in place. */
function nestedDefers(address: string, scope: DeferralScope): boolean {
  const kinds = chainKinds(address);
  if (kinds === undefined || !kinds.every((kind) => scope.declaredKinds.has(kind))) return false;
  return kinds.slice(0, -1).some((kind) => scope.inPlaceKinds.has(kind));
}

/** Every kind a member address beneath a host names, outermost host first, or `undefined` when it is none. */
function chainKinds(address: string): string[] | undefined {
  const nested = parseNestedAddress(address);
  if (nested === undefined) return undefined;
  const host = parseHostAddress(nested.host);
  const outer = host === undefined ? chainKinds(nested.host) : [host.kind];
  return outer === undefined ? undefined : [...outer, nested.kind];
}

/**
 * Refuse a mention whose address neither resolves against the scope's `mentionable`
 * set nor defers to the gate ({@link defersToGate}) — the one dangling-mention refusal,
 * shared by a member-level `Text` body, a composed body's prose span, and an embedded
 * `Text` leaf. `context` prefixes the error so it names the host.
 *
 * # Throws
 * If a mention names no declared value and its address has no discovery locus.
 */
export function checkMentions(mentions: readonly Mention[], scope: MentionScope, context: string): void {
  for (const mention of mentions) {
    const { address } = mention.target;
    if (!scope.mentionable.has(address) && !defersToGate(address, scope)) {
      throw new Error(
        `${context}: mention of \`${address}\` resolves to no declared value — ` +
          `a mention cannot dangle (specs/model/contract.md).`,
      );
    }
  }
}

/** Whether an interpolation target is an include rather than a mention. */
function isInclude(reference: Reference): reference is Include {
  return (reference as Include).kind === "include";
}

/**
 * The interpolation marker {@link text} plants in the template — `U+0000`, one
 * per mention in authored order. Authored markdown never carries a NUL, so
 * splitting the template on it recovers the literal chunks unambiguously.
 */
const MENTION_SLOT = "\u0000";

/**
 * The include marker {@link text} plants per include — `U+0001`, the content-moving
 * counterpart to {@link MENTION_SLOT}. A rendered body keeps it (mentions resolve to
 * display text, includes stay slots for the engine to splice); authored markdown never
 * carries one, so the split is unambiguous.
 */
const INCLUDE_SLOT = "\u0001";

/**
 * `file(moduleUrl, path)` — the document keeps its medium: markdown in a
 * markdown file, full tooling, forever legal. Resolved and read in
 * byte-for-byte at emit, relative to the declaring module, never the
 * process cwd.
 */
export interface File {
  readonly kind: "file";
  /** Path to the authored document, resolved against {@link moduleUrl}. */
  readonly path: string;
  /** The declaring module's own `import.meta.url` — what {@link path} resolves against. */
  readonly moduleUrl: string;
}

/**
 * `` text`…` `` — short prose inline, dedented, byte-deterministic; the
 * three-line rule that would be silly as a sidecar file. Mentions ride beside
 * the text, never inside it.
 */
export interface Text {
  readonly kind: "text";
  /**
   * The dedented authored text with one {@link MENTION_SLOT} per mention and one
   * {@link INCLUDE_SLOT} per include, each in authored order.
   */
  readonly template: string;
  readonly mentions: readonly Mention[];
  /** The includes riding beside the text, in authored order — one per {@link INCLUDE_SLOT}. */
  readonly includes: readonly Include[];
}

/**
 * `blocks(…)` — a composed body of ordered children: verbatim prose spans
 * ({@link Text}) and embedded-member values interleaved in authored order,
 * the write-side mirror of a layout's ordered regions. A {@link Text} span stays
 * prose — it carries its own mentions and includes and mints no wrapper member;
 * an embedded value renders to its `member.<kind> <key>` TOML fence, byte-identical
 * to the same value authored as a fence directly.
 */
export interface Blocks {
  readonly kind: "blocks";
  readonly values: readonly (Text | EmbeddedMemberValue)[];
}

/** A member's prose — one of the three constructors' values, one field type. */
export type Prose = File | Text | Blocks;

/**
 * A member init's `prose`, checked to be one of the three constructors' values. The
 * type already refuses a bare string; an untyped program reaching here with one would
 * otherwise crash emit far from the member that authored it.
 *
 * # Throws
 * If `prose` is present and is not a `text`, `file()` or `blocks()` value.
 */
export function memberProse(prose: unknown, member: string, kind: string): Prose | undefined {
  if (prose === undefined) return undefined;
  const tag = (prose as Partial<Prose> | null)?.kind;
  if (typeof prose === "object" && (tag === "text" || tag === "file" || tag === "blocks")) {
    return prose as Prose;
  }
  const shape = typeof prose === "string" ? "a plain string" : `a ${prose === null ? "null" : typeof prose}`;
  throw new Error(
    `member \`${member}\` of kind \`${kind}\`: field \`prose\` is ${shape} — a member's prose is ` +
      `a \`text\` span, a \`file()\` or a \`blocks()\` body; tag the template literal with \`text\`.`,
  );
}

/**
 * Refuse authored words carrying {@link MENTION_SLOT} or {@link INCLUDE_SLOT} — the
 * markers are the tool's alone. A stray one would split into a chunk no reference
 * claims, and {@link renderText} drops every chunk past the last mention, so the loud
 * error is the only alternative to silently swallowing the words after it.
 *
 * # Throws
 * If `words` carries either reserved marker.
 */
function refuseReservedMarkers(words: string): void {
  if (words.includes(MENTION_SLOT) || words.includes(INCLUDE_SLOT)) {
    throw new Error("authored prose contains a reserved reference marker (U+0000/U+0001); remove it.");
  }
}

/** Strip the common leading indentation a template literal picks up from its module. */
function dedent(text: string): string {
  const lines = text.split("\n");
  const indents = lines
    .filter((line) => line.trim().length > 0)
    .map((line) => line.match(/^[ \t]*/)![0].length);
  const cut = indents.length > 0 ? Math.min(...indents) : 0;
  return lines
    .map((line) => line.slice(cut))
    .join("\n")
    .replace(/^\n/, "")
    .replace(/\n[ \t]*$/, "\n");
}

/**
 * Declare a document whose medium is preserved — read in whole at emit.
 * `moduleUrl` is the declaring module's own `import.meta.url`,
 * so `path` resolves relative to that module, never the process cwd:
 * `file(import.meta.url, "./long.md")`.
 */
export function file(moduleUrl: string, path: string): File {
  return { kind: "file", path, moduleUrl };
}

/**
 * The inline dedenting prose constructor. Interpolate {@link Reference} values — a
 * {@link Mentionable} is a mention (moves no content), an {@link Include} pulls the
 * target's bytes in; either is opt-in per word, and plain prose with zero references is
 * fully legal forever.
 *
 * # Throws
 * If an authored chunk carries {@link MENTION_SLOT} or {@link INCLUDE_SLOT} — the markers
 * are the tool's alone, so a stray one is a loud authoring error, not a silent mis-split.
 */
export function text(strings: TemplateStringsArray, ...targets: Reference[]): Text {
  let template = strings[0];
  const mentions: Mention[] = [];
  const includes: Include[] = [];
  strings.forEach((chunk, i) => {
    refuseReservedMarkers(chunk);
    if (i === 0) return;
    const target = targets[i - 1];
    if (isInclude(target)) {
      template += INCLUDE_SLOT + chunk;
      includes.push(target);
    } else {
      mentions.push({ index: mentions.length, target });
      template += MENTION_SLOT + chunk;
    }
  });
  return { kind: "text", template: dedent(template), mentions, includes };
}

/**
 * The computed-prose constructor: the same inline prose as `` text`…` ``, from a string
 * the program built rather than a template the author typed — a rolled-up participants
 * line, a table derived from the members. Only the tag can carry a {@link Reference}
 * — its interpolations *are* the references — so a computed string cannot. So a span is prose with
 * zero references by construction, dedented by the same rule, and composes wherever a
 * `` text`…` `` span does — a member's whole body or a {@link blocks} child.
 *
 * # Throws
 * If `words` carries {@link MENTION_SLOT} or {@link INCLUDE_SLOT} ({@link refuseReservedMarkers}).
 */
export function span(words: string): Text {
  refuseReservedMarkers(words);
  return { kind: "text", template: dedent(words), mentions: [], includes: [] };
}

/**
 * Declare an include target — its bytes are pulled into the host's projection at emit,
 * a dependency the lock fingerprints. `moduleUrl` is the declaring module's own
 * `import.meta.url`, so `path` resolves relative to that module, never the process cwd:
 * `include(import.meta.url, "./fragment.md")`.
 */
export function include(moduleUrl: string, path: string): Include {
  return { kind: "include", path, moduleUrl };
}

/**
 * Compose a member's body from ordered children: verbatim prose spans
 * ({@link text}) and embedded-member values interleaved in authored order. A prose
 * span rides as prose — no wrapper member is minted to carry a narrative.
 *
 * # Throws
 * If a child is a {@link File} — the parameter type excludes one, so only a JS or
 * cast caller arrives here, and the alternative is a raw crash downstream on the
 * `leaves` a `File` has no reason to carry.
 */
export function blocks(...values: (Text | EmbeddedMemberValue)[]): Blocks {
  values.forEach((value, index) => {
    if (isFileValue(value)) {
      throw new Error(
        `blocks(): block ${index} is a \`file()\` value — a composed body admits a ` +
          `\`text\` span or an embedded member value. A document is a member's whole ` +
          `\`prose\` body (\`prose: file(…)\`); to pull its bytes into a composed body, ` +
          `interpolate \`include()\` into a \`text\` span (specs/model/authoring.md, "The SDK").`,
      );
    }
  });
  return { kind: "blocks", values };
}

/**
 * Whether a composed-body child is a {@link File}. A child kind may itself be named
 * `file`, so the kind tag alone is ambiguous — an embedded value always carries
 * `leaves`, and only a `File` anchors a `moduleUrl`.
 */
function isFileValue(value: Text | EmbeddedMemberValue): boolean {
  const candidate = value as Partial<File>;
  return candidate.kind === "file" && typeof candidate.moduleUrl === "string";
}

/**
 * Whether a composed-body child is a verbatim prose span rather than an embedded
 * member value — the discriminant emit and the row builders branch on to render a
 * span as prose and count its refs at host level, never as a nested member.
 */
export function isTextSpan(value: Text | EmbeddedMemberValue): value is Text {
  return (value as Text).kind === "text";
}

/**
 * Render an inline body to its final text — the display rule applied: each
 * mention slot becomes its target's display form, the surrounding words
 * untouched. The chunk count is `mentions.length + 1` by {@link text}'s
 * construction, so the walk consumes every slot. `render` is the per-mention rule; emit
 * passes one that also derives a path-form mention's relative path, and the default
 * ({@link displayOf}) refuses one, having no host placement to derive it from.
 *
 * # Throws
 * If the default rule meets a path-form mention ({@link displayOf}).
 */
export function renderText(prose: Text, render: (target: Mentionable) => string = displayOf): string {
  const chunks = prose.template.split(MENTION_SLOT);
  let out = chunks[0];
  prose.mentions.forEach((mention, i) => {
    out += render(mention.target) + chunks[i + 1];
  });
  return out;
}

/**
 * The display rule alone: a mention renders as its {@link Mentionable.display}. A
 * path-form mention ({@link MentionForm}) is refused — its path is derived off the host's
 * placement, which only emit knows, so rendering it here would spell the name where the
 * author bound a path.
 *
 * # Throws
 * If the target is a path-form mention.
 */
function displayOf(target: Mentionable): string {
  if (target.form === "path") {
    throw new Error(
      `mention of \`${target.address}\` renders as a path, which is derived off its host's ` +
        `projection at emit — render the host through \`emit\` (specs/model/authoring.md, "The SDK").`,
    );
  }
  return target.display;
}

/**
 * Resolve a leaf's authored value to its stored/rendered string: a bare string
 * is unchanged; a `Text` leaf is mention-resolution-checked against `scope`
 * ({@link checkMentions}: loud on a dangling address, a discovery-locus one
 * deferred) and rendered by {@link renderText} — the same rule a member-level
 * `Text` body resolves by. `context` prefixes the dangling-mention error so it
 * names the leaf, not just the mention.
 *
 * # Throws
 * If a mention names no declared value and has no discovery locus.
 */
export function resolveLeaf(value: string | Text, scope: MentionScope, context: string): string {
  if (typeof value === "string") return value;
  if (value.includes.length > 0) {
    throw new Error(
      `${context}: an embedded-member leaf cannot carry an include — a content pull is a ` +
        `member-body intent, not a fenced-value one (specs/model/authoring.md, "The SDK").`,
    );
  }
  checkMentions(value.mentions, scope, context);
  const path = value.mentions.find((mention) => mention.target.form === "path");
  if (path !== undefined) {
    throw new Error(
      `${context}: mention of \`${path.target.address}\` renders as a path, but an embedded-member ` +
        `leaf is a fenced value, not a document a relative path is read from — mention it by ` +
        `name here (specs/model/authoring.md, "The SDK").`,
    );
  }
  return renderText(value);
}

/**
 * One embedded member value's leaves after {@link resolveEmbeddedLeaves} — the
 * top-level fields and each collection's entries, every `Text` already rendered to
 * its final stored string. Both faces of a composed body spell this same pair:
 * `kind.ts`'s `ResolvedEmbeddedMemberValue` (what a `render` hook receives) and the
 * generated `NestedMemberRow` (what the engine reads), the entry shape theirs share
 * as `ResolvedEmbeddedMemberCollectionEntry` and `CollectionEntryWire`.
 */
export interface ResolvedEmbeddedLeaves {
  /** Top-level leaves, keyed by field name, in authored order. */
  readonly leaves: Record<string, string>;
  /** Sibling collections, each entry's leaves resolved, in authored order. */
  readonly collections: Record<string, { readonly key: string; readonly leaves: Record<string, string> }[]>;
  /** Each `many` edge field's addresses, in authored order — a list carries no mention to resolve. */
  readonly addresses: Record<string, readonly string[]>;
}

/**
 * Resolve one embedded member value's leaves — the top-level fields and each
 * collection entry's — to their final stored strings, each through
 * {@link resolveLeaf} against `scope`, in authored order.
 *
 * The one walk behind both faces of a composed body: the `member.<kind> <key>`
 * fence `emit` renders and the `nested_member` declaration row the engine reads.
 * Each face still reads the authored value for itself (a second read), but
 * off this one resolution, so a dangling leaf mention refuses identically
 * whichever face runs — both name the leaf by the one context grammar
 * ``member.<kind> <key>: leaf `<child-path>` ``, a collection entry's child path
 * spelled `<collection>.<entry-key>.<field>`.
 *
 * # Throws
 * If a leaf's mention names no declared value and has no discovery locus, or a
 * leaf carries an include ({@link resolveLeaf}).
 */
export function resolveEmbeddedLeaves(value: EmbeddedMemberValue, scope: MentionScope): ResolvedEmbeddedLeaves {
  const context = (childPath: string): string => `member.${value.kind} ${value.key}: leaf \`${childPath}\``;
  const leaves: Record<string, string> = {};
  const addresses: Record<string, readonly string[]> = {};
  for (const [field, leaf] of Object.entries(value.leaves)) {
    if (isAddressList(leaf)) addresses[field] = [...leaf];
    else leaves[field] = resolveLeaf(leaf, scope, context(field));
  }
  const collections: ResolvedEmbeddedLeaves["collections"] = {};
  for (const [collection, entries] of Object.entries(value.collections)) {
    collections[collection] = entries.map((entry) => {
      const entryLeaves: Record<string, string> = {};
      for (const [field, leaf] of Object.entries(entry.leaves)) {
        entryLeaves[field] = resolveLeaf(leaf, scope, context(`${collection}.${entry.key}.${field}`));
      }
      return { key: entry.key, leaves: entryLeaves };
    });
  }
  return { leaves, collections, addresses };
}

/** Whether a leaf is a `many` edge field's address list rather than text. */
function isAddressList(leaf: LeafValue): leaf is readonly string[] {
  return Array.isArray(leaf);
}

/**
 * Rendered prose still carrying its links: literal chunks with one mention between each
 * pair, so a link to a topic is a typed edge to its doc — never a hand-typed path the
 * gate cannot see — while the rendered bytes stay the path the doc lands at.
 */
export interface Linked {
  readonly chunks: readonly string[];
  readonly targets: readonly Mentionable[];
}

/**
 * A {@link Linked} from a template — `` linked`read [x.md](${link("x")})` ``: a string
 * interpolation is literal text, a {@link Mentionable} one a link.
 */
export function linked(strings: TemplateStringsArray, ...values: (string | Mentionable)[]): Linked {
  const chunks = [strings[0]];
  const targets: Mentionable[] = [];
  values.forEach((value, i) => {
    if (typeof value === "string") {
      chunks[chunks.length - 1] += value + strings[i + 1];
    } else {
      targets.push(value);
      chunks.push(strings[i + 1]);
    }
  });
  return { chunks, targets };
}

/** Join pieces with `separator`, as `Array.join` would, keeping every piece's links. */
export function joined(pieces: readonly (string | Linked)[], separator = "\n\n"): Linked {
  const chunks: string[] = [""];
  const targets: Mentionable[] = [];
  pieces.forEach((piece, i) => {
    const part = typeof piece === "string" ? { chunks: [piece], targets: [] } : piece;
    chunks[chunks.length - 1] += (i === 0 ? "" : separator) + part.chunks[0];
    chunks.push(...part.chunks.slice(1));
    targets.push(...part.targets);
  });
  return { chunks, targets };
}

/** The prose a {@link Linked} composes to: the same bytes, each link a mention. */
export function linkedText(value: Linked): Text {
  const strings = Object.assign([...value.chunks], { raw: [...value.chunks] });
  return text(strings, ...value.targets);
}
