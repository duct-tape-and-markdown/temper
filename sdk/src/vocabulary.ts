/**
 * The block vocabulary — the embedded kinds a body is typed into, each with its leaves and its
 * render. Shape, never content: a block carries the consumer's words. Only a `directive`
 * carries imperative force; an `orientation` states, a `step` orders, an `invariant` names
 * what must hold and what holds it, and a `contract` is derived from invariants, never
 * authored. A citation is a mention inside a leaf, so its text renders from its target.
 *
 * Every kind here is an ordinary declared kind: a consumer admits these, extends them, or
 * declares its own instead.
 */

import type { Admission, ExpectBinding } from "./assembly.js";
import { clause, deny } from "./contract.js";
import type { EmbeddedMemberValue, Input, KindDefinition } from "./kind.js";
import { embeddedMemberValue, kind } from "./kind.js";
import type { Text } from "./prose.js";
import { supportingDoc } from "./builtins.js";

/** A leaf's authored words: a plain string, or a `text` carrying mentions. */
export type Words = string | Text;

const embedded = { locus: { kind: "embedded" }, unitShape: "file" } as const;

/** Context a reader needs, stated without imperative force. */
export const orientation = kind<{ says: string }>(
  { name: "orientation", ...embedded, leaves: { says: true } },
  { render: (value) => value.leaves.says ?? "" },
);

/** An instruction: the one block that carries imperative force. */
export const directive = kind<{ says: string }>(
  { name: "directive", ...embedded, leaves: { says: true } },
  { render: (value) => value.leaves.says ?? "" },
);

/** One numbered step of a procedure. */
export const step = kind<{ n: string; says: string }>(
  { name: "step", ...embedded, leaves: { n: true, says: true } },
  { render: (value) => `${value.leaves.n}. ${value.leaves.says ?? ""}` },
);

/** An invariant's leaves; `title` and `why` may be absent. */
export interface InvariantFields {
  rule: string;
  title: string;
  why: string;
  tell: string;
  holder: string;
  held: string;
}

/**
 * What must always hold: its rule, the shorter title its heading may take, why it holds, the
 * tell a violation shows, and what holds it — the words a reader sees, and the `held` species
 * a contract judges.
 */
export const invariant = kind<InvariantFields>(
  {
    name: "invariant",
    ...embedded,
    leaves: { rule: true, title: true, why: true, tell: true, holder: true, held: true },
  },
  {
    render: (value) => {
      const { rule, title, why, tell, holder } = value.leaves;
      return [`# ${title ?? rule}`, ...(why === undefined ? [] : [why]), `**Tell:** ${tell} **Held by:** ${holder}`].join("\n\n");
    },
  },
);

/** A roll-up of invariants' rules, one line each — derived by {@link contractOf}, never authored. */
export const contract = kind<{ rules: string }>(
  { name: "contract", ...embedded, leaves: { rules: true } },
  { render: (value) => value.leaves.rules ?? "" },
);

/**
 * One line of a router: the moment to open a topic, and a link to it rendered from the
 * resolved target, so a renamed or moved topic re-renders its link.
 */
export const route = kind<{ when: string; topic: string }>(
  { name: "route", ...embedded, leaves: { when: true, topic: true }, edgeFields: [{ field: "topic", to: [supportingDoc] }] },
  {
    render: (value) => {
      const target = value.targets.topic;
      return target === undefined ? "" : `- When ${value.leaves.when}: read [${target.name}](${target.path}).`;
    },
  },
);

/** Every kind in the vocabulary, in declaration order. */
export const vocabulary = [orientation, directive, step, route, invariant, contract] as const;

/**
 * What holds an invariant. A `test` is a test or script file that executes the judgment; a
 * `compiler` is a source file whose types the compiler enforces it through (an exhaustive
 * match). Each is a declared input, fingerprinted by the lock, so deleting it refuses at emit.
 * `"review"` is a person or agent judging it; `"none"` says nothing holds it, so a contract
 * can report it.
 */
export type Holder = { readonly test: Input } | { readonly compiler: Input } | "review" | "none";

/** The species a holder records in its invariant's `held` leaf. */
function species(holder: Holder): string {
  if (typeof holder === "string") return holder;
  return "test" in holder ? "test" : "compiler";
}

/** What {@link invariantOf} takes. */
export interface InvariantInit {
  /** The block's key, unique among its host's invariants. */
  readonly key: string;
  /** The invariant, one line — what a contract rolls up. */
  readonly rule: string;
  /** A shorter heading, where the rule is long; absent, the rule heads the block. */
  readonly title?: string;
  /** Why it holds. */
  readonly why?: Words;
  /** The observable sign of a violation at one place. */
  readonly tell: Words;
  /** What holds it: the words a reader sees, and the holders behind them. */
  readonly holder: { readonly says: Words; readonly by: readonly [Holder, ...Holder[]] };
}

/** An invariant's block value, and the inputs its file holders fingerprint on the host member. */
export interface InvariantBlock {
  readonly value: EmbeddedMemberValue;
  readonly rule: string;
  readonly inputs: readonly Input[];
}

/**
 * Compose an invariant block. Spread its `inputs` into the hosting member's, so a deleted
 * holder refuses at emit.
 *
 * # Throws
 * If `"none"` is listed beside another holder.
 */
export function invariantOf(init: InvariantInit): InvariantBlock {
  const held = init.holder.by.map(species);
  if (held.includes("none") && held.length > 1) {
    throw new Error(`invariant \`${init.key}\`: \`"none"\` says nothing holds it — list it alone, or drop it.`);
  }
  const leaves: Record<string, Words> = {
    rule: init.rule,
    tell: init.tell,
    holder: init.holder.says,
    held: [...new Set(held)].join(", "),
  };
  if (init.title !== undefined) leaves.title = init.title;
  if (init.why !== undefined) leaves.why = init.why;
  const inputs = init.holder.by.flatMap((holder) =>
    typeof holder === "string" ? [] : ["test" in holder ? holder.test : holder.compiler],
  );
  // `title` and `why` are optional leaves: the record carries only those the author supplied.
  const typed = leaves as Readonly<Record<keyof InvariantFields, Words>>;
  return { value: embeddedMemberValue({ kind: invariant, key: init.key, leaves: typed }), rule: init.rule, inputs };
}

/** Compose an orientation block. */
export const orient = (key: string, says: Words): EmbeddedMemberValue =>
  embeddedMemberValue({ kind: orientation, key, leaves: { says } });

/** Compose a directive block. */
export const direct = (key: string, says: Words): EmbeddedMemberValue =>
  embeddedMemberValue({ kind: directive, key, leaves: { says } });

/** Compose a route to the topic at `address` — its host-qualified address. */
export const routeTo = (when: Words, address: string, key: string): EmbeddedMemberValue =>
  embeddedMemberValue({ kind: route, key, leaves: { when, topic: address } });

/** Compose a procedure's steps, numbered in order and keyed `step-<n>`. */
export function steps(...says: readonly Words[]): EmbeddedMemberValue[] {
  return says.map((words, i) =>
    embeddedMemberValue({ kind: step, key: `step-${i + 1}`, leaves: { n: String(i + 1), says: words } }),
  );
}

/**
 * Derive a contract block from invariants: one `- <rule>` line each, in order, so the
 * roll-up cannot disagree with the invariants it summarizes.
 */
export function contractOf(key: string, invariants: readonly Pick<InvariantBlock, "rule">[]): EmbeddedMemberValue {
  return embeddedMemberValue({
    kind: contract,
    key,
    leaves: { rules: invariants.map((block) => `- ${block.rule}`).join("\n") },
  });
}

/** The admission of every vocabulary kind over each of `hosts`. */
export function admitVocabulary(...hosts: readonly KindDefinition<never>[]): Admission[] {
  return hosts.map((host) => ({ host, admits: [...vocabulary] as KindDefinition<never>[] }));
}

/**
 * The opt-in contract that makes an invariant held by nothing a finding: an advisory clause
 * over the `held` leaf. Bind it in `expect`; absent, an unheld invariant is narrated, never
 * judged.
 */
export const invariantContract: ExpectBinding = {
  kind: invariant as KindDefinition<never>,
  clauses: [
    clause(deny("held", ["none"]), {
      severity: "advisory",
      guidance: "An invariant held by nothing is a promise no check keeps: name the test, compiler or review that holds it.",
    }),
  ],
};
