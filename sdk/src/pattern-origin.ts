/**
 * Which pattern emitted a member — the provenance the harness map indexes a harness by.
 * A pattern constructor records each member it emits, as the surface it fills; the map
 * groups the members of one declared pattern into one unit with its own topic.
 */

import type { Member } from "./kind.js";

/** One declared pattern, as the map names it. */
export interface PatternOrigin {
  /** The unit's identity and topic stem, after `pattern-` — `playbook-deploy`, `gate-hooks`. */
  readonly id: string;
  /** How the map's index line names it — "the `deploy` playbook". */
  readonly title: string;
  /** The pattern's declared axes, one line each, as its topic states them. */
  readonly axes: readonly string[];
}

/** A member's provenance: the pattern that emitted it, and the surface it fills there. */
export interface PatternProvenance {
  readonly origin: PatternOrigin;
  readonly surface: string;
}

const PROVENANCE = new WeakMap<Member, PatternProvenance>();

/** Record `members`, each with its surface, as emitted by the pattern `origin`. */
export function recordPattern(origin: PatternOrigin, members: readonly (readonly [Member, string])[]): void {
  for (const [member, surface] of members) PROVENANCE.set(member, { origin, surface });
}

/** The pattern that emitted `member`, or `undefined` for a member authored on its own. */
export function patternOf(member: Member): PatternProvenance | undefined {
  return PROVENANCE.get(member);
}
