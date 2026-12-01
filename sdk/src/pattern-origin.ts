/**
 * Which pattern emitted a member. A pattern constructor records each member it emits, as
 * the surface it fills; {@link patternUnits} groups the members of one declared pattern into
 * one unit — what the lock's pattern rows read.
 */

import type { Member } from "./kind.js";

/** One declared pattern, as the lock's pattern row names it. */
export interface PatternOrigin {
  /** The unit's identity, as `temper explain pattern:<id>` addresses it — `playbook-deploy`, `gate-hooks`. */
  readonly id: string;
  /** How the pattern row titles it — "the `deploy` playbook". */
  readonly title: string;
  /** The pattern's declared axes, one line each — the pattern row's `area`. */
  readonly axes: readonly string[];
}

/** A member's provenance: the pattern that emitted it, and the surface it fills there. */
interface PatternProvenance {
  readonly origin: PatternOrigin;
  readonly surface: string;
}

const PROVENANCE = new WeakMap<Member, PatternProvenance>();

/** Record `members`, each with its surface, as emitted by the pattern `origin`. */
export function recordPattern(origin: PatternOrigin, members: readonly (readonly [Member, string])[]): void {
  for (const [member, surface] of members) PROVENANCE.set(member, { origin, surface });
}

/** One declared pattern over a set of members: its origin and the members it emitted, with their surfaces. */
export interface PatternUnit {
  readonly origin: PatternOrigin;
  readonly members: readonly { readonly member: Member; readonly surface: string }[];
}

/** The declared patterns over `members`, grouped by the pattern that emitted them, in first-emitted order. */
export function patternUnits(members: readonly Member[]): PatternUnit[] {
  const units = new Map<string, { origin: PatternOrigin; members: { member: Member; surface: string }[] }>();
  for (const member of members) {
    const provenance = PROVENANCE.get(member);
    if (provenance === undefined) continue;
    const unit = units.get(provenance.origin.id) ?? { origin: provenance.origin, members: [] };
    unit.members.push({ member, surface: provenance.surface });
    units.set(provenance.origin.id, unit);
  }
  return [...units.values()];
}
