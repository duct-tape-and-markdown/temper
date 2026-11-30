/**
 * Needs — the capabilities a member's behavior uses, declared as typed values.
 * Emit derives the settings permission lists from their union, so a permission is never
 * authored twice: `permissions.allow` and `permissions.ask` are the unions of the
 * members' declared `needs`, and a permission with no member is visible as exactly that.
 */

import type { Member } from "./kind.js";

/**
 * The settings permission list a capability's entry joins: `"allow"` runs the tool
 * without a prompt, `"ask"` prompts for confirmation even where an allow rule also
 * matches — rules evaluate deny, then ask, then allow (code.claude.com/docs/en/permissions,
 * "Manage permissions", retrieved 2026-11-26).
 */
export type PermissionList = "allow" | "ask";

/** A declared capability — its `permission` is the entry it derives in the union. */
export interface Capability {
  /** The permission-rule entry this capability derives. */
  readonly permission: string;
  /** The list the entry joins; absent, `"allow"`. */
  readonly list?: PermissionList;
}

/**
 * A shell-command capability. Its derived permission is the Claude Code allow
 * entry `Bash(<command>)` (code.claude.com/docs/en/settings, retrieved
 * 2026-07-04) — e.g. `bash("git diff")`.
 */
export function bash(command: string): Capability {
  return { permission: `Bash(${command})` };
}

/** Any capability whose permission entry the author states verbatim, on `list` (default `"allow"`). */
export function capability(permission: string, opts: { list?: PermissionList } = {}): Capability {
  return opts.list === undefined || opts.list === "allow" ? { permission } : { permission, list: opts.list };
}

/** The derived settings permission lists — each the deduped, sorted union of its entries. */
export interface PermissionLists {
  readonly allow: readonly string[];
  readonly ask: readonly string[];
}

/**
 * The derived permission lists — the union of every capability's entry on its list,
 * deduped and sorted so the derived artifact is byte-stable across runs. The
 * permission is derived here, never authored.
 */
export function permissionUnion(needs: readonly Capability[]): PermissionLists {
  const union = (list: PermissionList) =>
    [...new Set(needs.filter((need) => (need.list ?? "allow") === list).map((need) => need.permission))].sort();
  return { allow: union("allow"), ask: union("ask") };
}

/** The committed settings kind — the manifest the derived permission lists project into. */
const SETTINGS_KIND = "settings";

/**
 * `authored` with every entry of `derived` it lacks appended — the authored order kept.
 * An absent list joins as empty; an authored value that is not an array is refused, since
 * replacing it would drop the author's value with no finding naming it.
 */
function joined(member: string, list: PermissionList, authored: unknown, derived: readonly string[]): unknown[] {
  if (authored !== undefined && !Array.isArray(authored)) {
    throw new Error(
      `settings \`${member}\`: \`permissions.${list}\` is authored as ${describe(authored)}, not an array, so the derived \`${list}\` entries cannot join it — author it as an array of rule strings.`,
    );
  }
  const own = authored ?? [];
  return [...own, ...derived.filter((entry) => !own.includes(entry))];
}

/** A short description of a JSON value's shape, for a refusal naming it. */
function describe(value: unknown): string {
  if (value === null) return "null";
  if (Array.isArray(value)) return "an array";
  return typeof value === "object" ? "an object" : `a ${typeof value}`;
}

/**
 * `harness` with its derived permission lists projected into the committed `settings`
 * member's `permissions` field — the manifest's derived aggregate beside its authored keys.
 * An authored `allow` or `ask` keeps its entries and order, and gains each derived entry it
 * lacks; every other `permissions` key stays as authored. A `permissions` carried as
 * undefined is absent, as an undefined `allow`/`ask` is. A present `permissions` that is
 * not an object, or an `allow`/`ask` that is not an array, is refused rather than replaced:
 * the author's value would otherwise vanish with no finding. A harness whose members need
 * nothing, or that declares no `settings` member, comes back as is: with no member there is
 * no manifest to project into.
 */
export function withDerivedPermissions<H extends { readonly members: readonly Member[] }>(harness: H): H {
  const lists = permissionUnion(harness.members.flatMap((member) => [...member.needs]));
  if (lists.allow.length === 0 && lists.ask.length === 0) return harness;
  const project = (member: Member): Member => {
    const carried = member.fields.some(([key]) => key === "permissions");
    const authored = member.fields.find(([key]) => key === "permissions")?.[1];
    if (authored !== undefined && (authored === null || typeof authored !== "object" || Array.isArray(authored))) {
      throw new Error(
        `settings \`${member.name}\`: \`permissions\` is authored as ${describe(authored)}, not an object, so the derived permission lists cannot join it — author it as an object of rule arrays.`,
      );
    }
    const base: Record<string, unknown> = { ...(authored as Record<string, unknown> | undefined) };
    if (lists.allow.length > 0) base.allow = joined(member.name, "allow", base.allow, lists.allow);
    if (lists.ask.length > 0) base.ask = joined(member.name, "ask", base.ask, lists.ask);
    const fields = carried
      ? member.fields.map(([key, value]) => [key, key === "permissions" ? base : value] as const)
      : [...member.fields, ["permissions", base] as const];
    return { ...member, fields };
  };
  return { ...harness, members: harness.members.map((member) => (member.kind === SETTINGS_KIND ? project(member) : member)) };
}
