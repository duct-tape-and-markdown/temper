/**
 * The built-in Claude Code kinds — the face nouns a harness author imports.
 * Each is an
 * ordinary `kind<T>()` value built with the same constructor every provider uses
 * (ownership not privilege). Their facts are external facts about the Claude
 * Code harness, cited at the point of claim.
 *
 * These are the SDK's own provider-face exports, surfaced through the
 * `@dtmd/temper/claude-code` subpath
 * — never from the root.
 */

import { TAP_EVENT_HOOKS } from "./generated/index.js";
import { extendsKind, isTool, kind } from "./kind.js";
import type { EdgeField, KindDefinition, Member, MemberInit, Remedy, Residue } from "./kind.js";
import { ROOT_HOSTED_KINDS, isNameQualifier } from "./member-address.js";
import type { Prose, Text } from "./prose.js";
import { renderText } from "./prose.js";
import {
  allowedChars,
  clause,
  closedKeys,
  count,
  degree,
  deny,
  enumOf,
  extent,
  forbiddenKeys,
  globValid,
  loads,
  maxLen,
  mentionReachable,
  minLen,
  nameMatchesDir,
  optional,
  required,
  resolves,
  shape,
  triggerAgrees,
  type,
  uniqueName,
  unshadowed,
  when,
} from "./contract.js";
import type { Clause, Requirement, RequirementValue, Verifier } from "./contract.js";

/** A Claude Code skill — a directory whose entry file is `SKILL.md` with YAML frontmatter. */
export interface Skill {
 /**
   * The description trigger — always in context; the body loads on invocation
   * (code.claude.com/docs/en/skills, retrieved 2026-07-15).
 */
  readonly description: string;
  /**
   * Extra trigger context — phrases and example requests appended to
   * `description` in the skill listing, sharing its 1,536-character cap
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved
   * 2026-07-15).
   */
  readonly when_to_use?: string;
  /**
   * Autocomplete hint for the arguments the skill expects, e.g. `[issue-number]`
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly "argument-hint"?: string;
  /**
   * Named positional arguments for `$name` substitution in the body — a
   * space-separated string or a YAML list, mapped to positions in order
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly arguments?: readonly string[] | string;
  /**
   * Tools Claude may use without a permission prompt while the skill is active —
   * a space/comma-separated string or a YAML list; it grants, never restricts
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly "allowed-tools"?: readonly string[] | string;
  /**
   * Tools removed from the pool while the skill is active, cleared on your next
   * message — a space/comma-separated string or a YAML list
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly "disallowed-tools"?: readonly string[] | string;
  /**
   * Model for the rest of the turn while the skill is active — a `/model` value
   * or `inherit`; not saved to settings
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly model?: string;
  /**
   * Effort level while the skill is active, overriding the session's; the
   * available levels depend on the model
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly effort?: "low" | "medium" | "high" | "xhigh" | "max";
  /**
   * Set `fork` to run the skill in a forked subagent context, its body the
   * subagent's prompt
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly context?: "fork";
  /**
   * The subagent type a `context: fork` skill runs as — a built-in
   * (`Explore`/`Plan`/`general-purpose`) or a custom agent; defaults to
   * `general-purpose`
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly agent?: string;
  /**
   * Hooks scoped to this skill's lifecycle, in the hooks configuration format
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly hooks?: Readonly<Record<string, unknown>>;
  /**
   * Shell for the skill's `` !`command` `` injections — `bash` (default) or
   * `powershell`
   * (code.claude.com/docs/en/skills, "Frontmatter reference", retrieved 2026-07-15).
   */
  readonly shell?: "bash" | "powershell";
  /** The optional license field the skill spec carries (agentskills.io/specification). */
  readonly license?: string;
  /**
   * Set `true` to prevent Claude from automatically loading this skill — only
   * the user-invoked channel stays live (code.claude.com/docs/en/skills,
   * "Control who invokes a skill", retrieved 2026-07-15). Default: `false`.
   */
  readonly "disable-model-invocation"?: boolean;
  /**
   * Set `false` to hide the skill from the `/` menu — only the
   * description-trigger channel stays live (code.claude.com/docs/en/skills,
   * "Control who invokes a skill", retrieved 2026-07-15). Default: `true`.
   */
  readonly "user-invocable"?: boolean;
  /**
   * The optional path scope — the skill's `paths-listing` channel. A present
   * list removes the skill from *every* invocation channel — the `/` listing,
   * model invocation, and description-trigger invocation — until a file tool
   * (read, edit, write) touches a matching path, and the read joins it to the
   * listing; an absent one lists it from session start. A simple single-file
   * shell read of the same path (`cat <path>`, `sed -n <range> <path>`) opens
   * it too, while a pipeline (`cat <path> | head`) and a search open none.
   * Distinct from a rule's `paths`, which registers `paths-match` — the rule's body
   * loads on the read; here the read registers the listing, and the body still
   * loads only on invocation (code.claude.com/docs/en/skills, retrieved
   * 2026-07-15; verified against 2.1.210; the shell forms probed on Claude
   * Code 2.1.333, 2026-12-01, one probe per form; the listing, not the
   * body, is what the gate holds, probed on Claude Code 2.1.332, 2026-11-26).
   */
  readonly paths?: readonly string[];
  readonly prose?: Prose;
}

/**
 * A skill's bundled reference document — a supporting file beside its `SKILL.md`,
 * loaded only when the skill's body points Claude at it. Prose and nothing else:
 * the documented shape is a markdown file in the skill's directory with no
 * frontmatter schema of its own (code.claude.com/docs/en/skills, "Add supporting
 * files", retrieved 2026-07-16).
 */
export interface SupportingDoc {
  readonly prose?: Prose;
}

/**
 * `supporting-doc` — a skill's bundled reference document, at the nested-file locus:
 * its path composes from its host skill's unit and the host's template pattern, so it
 * governs no glob of its own. Fields-free and frontmatterless (no `format` — the whole
 * file is body), identity from the filename. It declares no registration — the
 * nested-file locus derives it — and the engine derives the one documented channel,
 * `on-read`: a supporting file loads on demand when it is read, as the skill body that
 * references it directs (code.claude.com/docs/en/skills, "Add supporting files",
 * retrieved 2026-11-26).
 * The locus is the host's: "Skills can include multiple files in their directory", the
 * documented layout placing `reference.md` and `examples.md` beside `SKILL.md`
 * (code.claude.com/docs/en/skills, "Add supporting files", retrieved 2026-11-24).
 */
export const supportingDoc: KindDefinition<SupportingDoc> = kind<SupportingDoc>({
  name: "supporting-doc",
  locus: { kind: "nested-file" },
  unitShape: "file",
  cite: "https://code.claude.com/docs/en/skills (retrieved 2026-11-25)",
  guidance:
    "a supporting doc never loads on its own: it reaches context only when its skill's body sends Claude to it, after the skill is invoked — so the body names the file and says when to open it, and a doc the body never mentions is never read. Keep each doc to one concern, so following one pointer loads only what that step needs.",
});

/**
 * `skill` — `**\/.claude/skills/<name>/SKILL.md`, a directory unit, YAML frontmatter
 * carrying `name` then `description`; registers on both documented invocation
 * channels — user-invoked (`/name`) and description-trigger — modulated per
 * member by the `disable-model-invocation`/`user-invocable` fields, and on
 * `paths-listing(paths)`, the read of a match that joins a scoped skill to the listing
 * (code.claude.com/docs/en/skills, agentskills.io/specification, retrieved
 * 2026-07-15).
 *
 * Its one template layer names the bundled reference documents a skill's directory
 * carries: `supporting-doc` children at the directory's own markdown, the documented
 * placement (`my-skill/reference.md` beside `SKILL.md`; same source, "Add supporting
 * files"). The pattern claims the markdown subset the prose-only child kind can hold —
 * a supporting file of another type (the docs' own `scripts/helper.py`) matches nothing
 * and stays unmodeled rather than mis-typed.
 *
 * The locus is the project row of the documented load table,
 * `.claude/skills/<skill-name>/SKILL.md` (code.claude.com/docs/en/skills, "Choose where
 * skills load", retrieved 2026-11-24), at any depth: a subdirectory's own
 * `.claude/skills/` loads once Claude works there, its skill named by the subdirectory's
 * segments joined with `:` (`apps/web/.claude/skills/deploy` is `apps:web:deploy`;
 * same source, "Load skills in monorepos and subdirectories", retrieved 2026-11-25).
 *
 * A skill whose frontmatter YAML does not parse still loads, with no fields set (same
 * source, retrieved 2026-11-25), so the kind forgives `malformed-yaml`.
 *
 * The guidance's front-load counsel rests on the listing's per-entry cap and its
 * least-used-first drop (same source, "Skill descriptions are cut short": "put the key
 * use case first", retrieved 2026-11-30). Description wording stays undecidable, so it
 * is teaching, never a clause.
 */
export const skill: KindDefinition<Skill> = kind<Skill>({
  name: "skill",
  locus: { kind: "at", root: ".", glob: "**/.claude/skills/*/SKILL.md" },
  format: "yaml-frontmatter",
  leniency: ["malformed-yaml"],
  unitShape: "directory",
  registration: [
    { via: "user-invoked" },
    { via: "description-trigger", field: "description" },
    { via: "paths-listing", field: "paths" },
  ],
  identityField: "name",
  templates: [{ kind: supportingDoc, path: "*.md" }],
  cite: "https://code.claude.com/docs/en/skills (retrieved 2026-11-25); https://code.claude.com/docs/en/skills#skill-descriptions-are-cut-short (retrieved 2026-11-30)",
  guidance:
    "a skill reaches context in two steps: its `description` is listed from session start, and its body loads only when the skill is invoked — by `/name`, or by Claude matching the description — so the description carries the trigger and the body the procedure. Lead the description with its distinctive trigger word or phrase: the listing cuts each entry's combined `description` and `when_to_use` text at 1,536 characters, and when it overflows the budget it drops descriptions from the least-used skills first, so the opening words are the part that reliably reaches Claude. A `paths` list withholds even the listing until Read, Write or Edit touches a matching file, and supporting files load only when the body sends Claude to one. Set `disable-model-invocation: true` for side-effectful workflows you want to time yourself — it drops the description from context too, so only `/name` loads the skill; `user-invocable: false` for background knowledge that is not a command. Prefer gerund or noun-phrase names (`processing-pdfs`, `pdf-processing`) over vague ones (`helper`, `utils`); `metadata` is the sanctioned home for versioning — there is no top-level `version` field.",
});

/**
 * `command` — `.claude/commands/**\/*.md`, the skill surface's legacy file placement
 * (Claude Code merged commands into skills; code.claude.com/docs/en/skills,
 * retrieved 2026-07-15): a lone file named by its path under `commands/`, each `/` a
 * `:` (`unitShape: "path"`, so no `identityField` — like `rule`), the skill's field
 * schema by import, registering on the same two documented invocation channels as
 * `skill`.
 *
 * The locus is the documented placement: "a Markdown file in `.claude/commands/` is the
 * older format and still works" (code.claude.com/docs/en/skills, "Choose where skills
 * load", retrieved 2026-11-24), and a subdirectory names the command —
 * `.claude/commands/frontend/component.md` is `/frontend:component`
 * (code.claude.com/docs/en/skills, retrieved 2026-11-25).
 *
 * It loads as a skill does, so it forgives `malformed-yaml` as `skill` does. `agent`
 * forgives nothing: a subagent whose YAML does not parse is skipped
 * (code.claude.com/docs/en/sub-agents, retrieved 2026-11-25).
 */
export const command: KindDefinition<Skill> = kind<Skill>({
  name: "command",
  locus: { kind: "at", root: ".claude/commands", glob: "**/*.md" },
  format: "yaml-frontmatter",
  leniency: ["malformed-yaml"],
  unitShape: "path",
  registration: [{ via: "user-invoked" }, { via: "description-trigger", field: "description" }],
  cite: "https://code.claude.com/docs/en/skills (retrieved 2026-11-25)",
  guidance:
    "a command loads as a skill does: its `description` is listed from session start, and its body reaches context only when invoked — by `/` plus its path under `commands/` with each `/` a `:`, or by Claude matching the description. It is one file, so it bundles no supporting files; reach for `.claude/skills/<name>/SKILL.md` when the procedure needs reference material loaded on demand.",
});

/** A Claude Code subagent definition. */
export interface Agent {
 /**
   * When Claude should delegate to this subagent — the sole registration
   * channel (code.claude.com/docs/en/sub-agents, retrieved 2026-07-15).
 */
  readonly description: string;
  /**
   * Tools the subagent may use; inherits all when omitted — a space/comma-separated
   * string or a YAML list
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly tools?: readonly string[] | string;
  /**
   * Tools denied — removed from the inherited or specified pool
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly disallowedTools?: readonly string[] | string;
  /**
   * Model to run as: `sonnet`/`opus`/`haiku`/`fable`, a full model id, or `inherit`
   * (the default)
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly model?: string;
  /**
   * Permission mode the subagent runs under, overriding the inherited one where the
   * parent mode does not take precedence (`manual` aliases `default`)
   * (code.claude.com/docs/en/sub-agents, "Permission modes", retrieved 2026-07-15).
   */
  readonly permissionMode?:
    | "default"
    | "acceptEdits"
    | "auto"
    | "dontAsk"
    | "bypassPermissions"
    | "plan"
    | "manual";
  /**
   * Maximum agentic turns before the subagent stops
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly maxTurns?: number;
  /**
   * Skills preloaded into the subagent's context at startup — full content, not just
   * descriptions
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly skills?: readonly string[] | string;
  /**
   * MCP servers available to the subagent — each entry a configured server's name or
   * an inline `name → config` definition
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly mcpServers?: readonly string[] | Readonly<Record<string, unknown>>;
  /**
   * Lifecycle hooks scoped to this subagent
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly hooks?: Readonly<Record<string, unknown>>;
  /**
   * Persistent memory scope enabling cross-session learning: `user`, `project`, or
   * `local`
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly memory?: "user" | "project" | "local";
  /**
   * Set `true` to always run this subagent as a background task
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly background?: boolean;
  /**
   * Effort level while the subagent is active, overriding the session's; the
   * available levels depend on the model
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly effort?: "low" | "medium" | "high" | "xhigh" | "max";
  /**
   * Set `worktree` to run the subagent in a temporary git worktree — an isolated repo
   * copy, auto-cleaned when it makes no changes
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly isolation?: "worktree";
  /**
   * Display color in the task list and transcript
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly color?: "red" | "blue" | "green" | "yellow" | "purple" | "orange" | "pink" | "cyan";
  /**
   * Auto-submitted first user turn when the agent runs as the main session agent (via
   * `--agent`/the `agent` setting); prepended to any user prompt
   * (code.claude.com/docs/en/sub-agents, "Supported frontmatter fields", retrieved 2026-07-15).
   */
  readonly initialPrompt?: string;
  readonly prose?: Prose;
}

/**
 * `agent` — every markdown file under `.claude/agents`, discovered recursively (a
 * containing subdirectory is purely organizational), YAML frontmatter carrying
 * `name` then `description`; identity is the `name` field (never the filename),
 * the named-field mode; registers on the description-trigger channel only — no
 * user-invoked slash command (code.claude.com/docs/en/sub-agents, retrieved
 * 2026-07-15). The locus is the project row, `.claude/agents/`, and recurses: "Claude
 * Code scans `.claude/agents/` and `~/.claude/agents/` recursively, so you can organize
 * definitions into subfolders" (code.claude.com/docs/en/sub-agents, "Choose the subagent
 * scope", retrieved 2026-11-24).
 */
export const agent: KindDefinition<Agent> = kind<Agent>({
  name: "agent",
  locus: { kind: "at", root: ".claude/agents", glob: "**/*.md" },
  format: "yaml-frontmatter",
  unitShape: "named-field",
  registration: [{ via: "description-trigger", field: "description" }],
  identityField: "name",
});

/**
 * A Claude Code output style — a markdown file whose body replaces the system prompt's
 * default style instructions. Every frontmatter field is optional, and a misspelled field
 * is ignored without an error (code.claude.com/docs/en/output-styles, retrieved
 * 2026-11-25).
 */
export interface OutputStyle {
  /**
   * The style's description, shown in the `/config` picker (same source).
   */
  readonly description?: string;
  /**
   * Set `true` to keep Claude Code's built-in software-engineering instructions alongside
   * the style; defaults to `false` (same source).
   */
  readonly "keep-coding-instructions"?: boolean;
  /**
   * Plugin output styles only: set `true` to apply the style whenever the plugin is
   * enabled, overriding the user's `outputStyle` setting; defaults to `false` (same
   * source).
   */
  readonly "force-for-plugin"?: boolean;
  readonly prose?: Prose;
}

/**
 * `outputStyle` — a markdown file under `.claude/output-styles/`, optional YAML frontmatter
 * over a body that is the style's instructions. "The file name becomes the style name
 * unless you set `name` in the frontmatter", so identity is the `name` field, else the
 * file stem (`unitShape: "named-field-or-file"`); settings select the style by that exact
 * name (code.claude.com/docs/en/output-styles, retrieved 2026-11-25). "If the YAML doesn't
 * parse, the style still loads under its file name with no fields set" (same source), so
 * the kind forgives `malformed-yaml`. Styles load from every `.claude/output-styles/`
 * folder, a nested one once Claude works there (same source), so the locus reaches every
 * depth; a nested style's identity is its subdirectory's segments then its name, each
 * joined with `:` (`apps:web:terse`), and its frontmatter `name` stays the leaf. The docs
 * say nothing on subdirectories inside `output-styles/`, so each folder's direct `*.md`
 * files are claimed and no deeper. A style is selected by a setting rather than invoked
 * or triggered, so it registers the `selected` channel over the `outputStyle` edge
 * field: the active style's instructions ride every request from launch, where a settings
 * file selects it (code.claude.com/docs/en/output-styles, "How output styles work",
 * retrieved 2026-11-27).
 */
export const outputStyle: KindDefinition<OutputStyle> = kind<OutputStyle>({
  name: "output-style",
  locus: { kind: "at", root: ".", glob: "**/.claude/output-styles/*.md" },
  format: "yaml-frontmatter",
  leniency: ["malformed-yaml"],
  unitShape: "named-field-or-file",
  registration: [{ via: "selected", field: "outputStyle" }],
  identityField: "name",
  cite: "https://code.claude.com/docs/en/output-styles (retrieved 2026-11-25)",
});

/**
 * The styles Claude Code ships itself, selectable by the same `outputStyle` field as a
 * project style: "write the built-in names as `Proactive`, `Concise`, `Explanatory`, and
 * `Learning`", and "`default` appears in the `/output-style` list with the other styles"
 * (code.claude.com/docs/en/output-styles, retrieved 2026-11-25). Spelled exactly, since
 * "the value is case-sensitive" (same source). The runtime loads them, so naming one is no
 * dangling edge.
 */
const BUILTIN_OUTPUT_STYLES: readonly string[] = ["default", "Proactive", "Concise", "Explanatory", "Learning"];

/**
 * The `outputStyle` edge `settings` and `settings-local` both carry: the key selects the
 * {@link outputStyle} member whose name it spells exactly — "A value that doesn't match a
 * style name exactly, such as `explanatory`, gives you the Default style"
 * (code.claude.com/docs/en/output-styles, retrieved 2026-11-25) — so a value naming no
 * project style and no {@link BUILTIN_OUTPUT_STYLES} entry silently selects the default,
 * and dangles. The field stays the documented string the file carries; the edge reads it.
 */
const OUTPUT_STYLE_EDGE: EdgeField = {
  field: "outputStyle",
  to: [outputStyle],
  provided: BUILTIN_OUTPUT_STYLES,
};

/** A Claude Code rule — a flat markdown file with an optional `paths` scope. */
export interface Rule {
 /**
   * The path scope — a present list matching zero files is a dead edge; an absent
   * one loads unconditionally (code.claude.com/docs/en/memory, retrieved 2026-07-15).
 */
  readonly paths?: readonly string[];
  readonly prose?: Prose;
}

/**
 * `rule` — a `<name>.md` at any depth under `.claude/rules/`, a lone file (identity
 * from the stem), YAML frontmatter; registers a path scope
 * (code.claude.com/docs/en/memory, retrieved 2026-07-15). The locus recurses: "All `.md` files are discovered recursively, so
 * you can organize rules into subdirectories like `frontend/` or `backend/`"
 * (code.claude.com/docs/en/memory, "Organize rules with `.claude/rules/`", retrieved 2026-11-24).
 * It claims a subdirectory's own `.claude/rules/` too, whose rules load on demand once
 * Claude works there (code.claude.com/docs/en/memory, "Claude ignores the end of my
 * subdirectory CLAUDE.md", retrieved 2026-11-26). Identity joins the spans the two `**`
 * cover, never the literal `.claude/rules` folders: `apps/web/.claude/rules/frontend/x.md`
 * is `apps:web:frontend:x`, and a root rule keeps `frontend:x`.
 *
 * It registers `on-read-beneath` beside `paths-match`: a subdirectory's own rules load
 * once Claude reads a file beneath that subdirectory, as its `CLAUDE.md` does,
 * so a nested rule without `paths` loads on demand, and its `paths` is
 * the other on-demand cause.
 */
export const rule: KindDefinition<Rule> = kind<Rule>({
  name: "rule",
  locus: { kind: "at", root: ".", glob: "**/.claude/rules/**/*.md" },
  format: "yaml-frontmatter",
  unitShape: "file",
  registration: [{ via: "paths-match", field: "paths" }, { via: "on-read-beneath" }],
  cite: "https://code.claude.com/docs/en/memory (retrieved 2026-11-25); path-rule load timing observed on Claude Code 2.1.332",
  guidance:
    "a rule reaches context on one of two schedules: with no `paths` frontmatter it loads at launch, beside `CLAUDE.md`; with `paths` it loads the first time Read, Write or Edit touches a matching file, once per session. A subdirectory's own `.claude/rules/` loads with that subdirectory's `CLAUDE.md`, the first time Claude reads a file beneath it. So keep a rule to facts Claude should hold whenever the rule is loaded — concrete enough to verify ('use 2-space indentation', not 'format code properly'). If an entry is a multi-step procedure or only matters occasionally, it belongs in a skill, whose body loads only when invoked, rather than a rule, which loads whole once its scope opens. Prefer path-scoped rules when one convention governs scattered paths; prefer per-directory CLAUDE.md when directory owners maintain their own. Treat rules like code: prune them when behavior drifts, and test a change by watching whether Claude's behavior actually shifts.",
});

/** A Claude Code memory file — `CLAUDE.md` or `AGENTS.md`, loaded whole, no frontmatter. */
export interface Memory {
  readonly prose?: Prose;
}

/**
 * `memory` — a `CLAUDE.md` or `AGENTS.md`, a lone file loaded whole, with **no
 * frontmatter** (code.claude.com/docs/en/memory,
 * retrieved 2026-07-15): the whole file is the body, so the kind declares no
 * `format`. A project `CLAUDE.md` may sit at either `./CLAUDE.md` or
 * `./.claude/CLAUDE.md` — equal documented locations (same source) — and the
 * any-depth locus (a `CLAUDE.md` at any directory) covers both. A nested memory is
 * named by its placement, `:`-joined (`apps:web:CLAUDE`), so it projects back where it
 * was found. The locus is the project row,
 * "`./CLAUDE.md` or `./.claude/CLAUDE.md`", at any depth because "Claude also discovers
 * `CLAUDE.md` and `CLAUDE.local.md` files in subdirectories under your current working
 * directory" (code.claude.com/docs/en/memory, "Choose where to put CLAUDE.md files" and
 * "How CLAUDE.md files load", retrieved 2026-11-24). The locus excludes the root `.claude/`
 * folders another built-in loader owns — `agents`, `commands`, `output-styles`, `skills`:
 * the memory docs describe no `CLAUDE.md` inside them loading as memory
 * (code.claude.com/docs/en/memory, retrieved 2026-11-24). A `.claude/rules/`
 * at any depth needs no exclusion: the rules loader discovers every `.md` under it
 * recursively, and memory cedes that folder claim to `rule`.
 *
 * The second template claims `AGENTS.md` at any depth — `.claude/AGENTS.md` among them,
 * which loads at launch beside `AGENTS.md` — behind two absence gates
 * (code.claude.com/docs/en/memory, "AGENTS.md", retrieved 2026-11-26). At launch one
 * loads only where there is no "`CLAUDE.md`, `.claude/CLAUDE.md`, or `CLAUDE.local.md` in
 * your working directory or any directory above it"; a subdirectory's loads when Claude
 * reads a file there only where "that subdirectory has none of the three `CLAUDE.md`
 * files of its own", so a `CLAUDE.md` above it never shuts it. Reading it directly
 * "requires Claude Code v2.1.277 or later" (same source). An `AGENTS.md` a `CLAUDE.md`
 * shadows is still a member, and an `@AGENTS.md` import still loads it.
 *
 * It registers `on-read-beneath`: the root's memory loads at launch, and a
 * subdirectory's loads "only when Claude reads a file there" (same source, "How
 * CLAUDE.md files load", retrieved 2026-11-24), so the load moment is read off the
 * member's placement — one fact `explain` and the advisories share.
 */
export const memory: KindDefinition<Memory> = kind<Memory>({
  name: "memory",
  locus: {
    kind: "at",
    root: ".",
    glob: [
      "**/CLAUDE.md",
      { glob: "**/AGENTS.md", absent: ["CLAUDE.md", ".claude/CLAUDE.md", "CLAUDE.local.md"] },
    ],
    exclude: [
      ".claude/agents",
      ".claude/commands",
      ".claude/output-styles",
      ".claude/skills",
    ],
  },
  unitShape: "file",
  registration: [{ via: "on-read-beneath" }],
  guidance:
    "a `paths:` frontmatter block belongs on a `.claude/rules/*.md` file, not on `CLAUDE.md` — the memory docs document `paths` only for rules, so a rules-style header on `CLAUDE.md` is dead configuration. Split a large file with `@path` imports (resolved relative to the importing file, absolute allowed, recursion capped at four hops; wrap a path in backticks to mention it without importing). If the repo already ships an `AGENTS.md` for other agents, don't duplicate it — create a `CLAUDE.md` that `@AGENTS.md`-imports it (or symlink, except on Windows where the import is the recommended bridge). Mind the loading asymmetry: every ancestor `CLAUDE.md` loads in full at launch, while files in subdirectories load only when Claude reads a file there — so a rule that must always hold belongs above the working directory, not below it. Personal, un-shared notes go in `CLAUDE.local.md` (gitignored), appended after `CLAUDE.md` at its level.",
});

/** A Claude Code local memory file — `CLAUDE.local.md`, personal and uncommitted, loaded whole, no frontmatter. */
export interface MemoryLocal {
  readonly prose?: Prose;
}

/**
 * `memory-local` — a `CLAUDE.local.md` at any depth, a lone file loaded whole with no
 * frontmatter, "loaded alongside" the `CLAUDE.md` of its directory and "treated the same
 * way" (code.claude.com/docs/en/memory, "Choose where to put CLAUDE.md files", retrieved
 * 2026-11-27). It is personal and gitignored (same source), so it sits at the **local**
 * commitment class as {@link settingsLocal} does beside {@link settings}: read in place at
 * check and gated, never an `emit` input or target, no row of its members ever landing in
 * the lock. Claude also discovers "`CLAUDE.md` and `CLAUDE.local.md` files in
 * subdirectories" (same source, "How CLAUDE.md files load"), so the locus reaches any
 * depth and the kind registers `on-read-beneath` exactly as {@link memory} does: the root's
 * at launch, a subdirectory's when Claude reads a file there. It leaves the root `.claude/`
 * loader folders memory leaves.
 */
export const memoryLocal: KindDefinition<MemoryLocal> = kind<MemoryLocal>({
  name: "memory-local",
  locus: {
    kind: "at",
    root: ".",
    glob: "**/CLAUDE.local.md",
    commitment: "local",
    exclude: [
      ".claude/agents",
      ".claude/commands",
      ".claude/output-styles",
      ".claude/skills",
    ],
  },
  unitShape: "file",
  registration: [{ via: "on-read-beneath" }],
});

/**
 * One entry in a hook's `hooks` array — the handler that actually fires when the group's
 * event and matcher admit it. Its fields are the documented handler table's own: the
 * common row every handler kind carries, then each kind's, each cited where it is
 * claimed. The group's `matcher` is deliberately absent — that is the matcher group's
 * own key, lifted beside the handlers rather than carried by one
 * (code.claude.com/docs/en/hooks, "Matcher patterns", retrieved 2026-09-29).
 *
 * `once` is deliberately untyped for the reason {@link Hook} states: the docs honor it
 * only on a hook declared in skill frontmatter and ignore it in settings files
 * (code.claude.com/docs/en/hooks, "Common fields", retrieved 2026-09-25).
 */
export interface Handler {
  /**
   * The handler kind — how the hook fires when its event matches. Required and
   * default-less: a handler naming no `type` is a registration Claude Code has no way to
   * run (code.claude.com/docs/en/hooks, "Common fields", retrieved 2026-09-25).
   */
  readonly type: "command" | "http" | "mcp_tool" | "prompt" | "agent";
  /**
   * One permission rule scoping the fire (`"Bash(git *)"`, `"Edit(*.ts)"`). Holds exactly
   * one rule — there is no `&&`/`||`/list syntax — and is evaluated only on the tool
   * events; on any other event a hook carrying it never runs
   * (code.claude.com/docs/en/hooks, "Common fields", retrieved 2026-09-25).
   */
  readonly if?: string;
  /** Seconds before the handler is canceled; the default varies by handler kind and event (code.claude.com/docs/en/hooks, "Common fields", retrieved 2026-09-25). */
  readonly timeout?: number;
  /** The spinner message shown while the handler runs (code.claude.com/docs/en/hooks, "Common fields", retrieved 2026-09-25). */
  readonly statusMessage?: string;
  /** The shell command a `command` handler runs, or — beside `args` — the executable it spawns (code.claude.com/docs/en/hooks, "Command hook fields", retrieved 2026-09-25). */
  readonly command?: string;
  /** A `command` handler's argument vector; its presence spawns `command` directly, with no shell (same source). */
  readonly args?: readonly string[];
  /** A `command` handler runs in the background without blocking (same source). */
  readonly async?: boolean;
  /** A `command` handler runs in the background and wakes Claude on exit code 2 (same source). */
  readonly asyncRewake?: boolean;
  /** The shell a `command` handler runs under; ignored when `args` is set (same source). */
  readonly shell?: "bash" | "powershell";
  /** The endpoint an `http` handler POSTs the event's JSON input to (code.claude.com/docs/en/hooks, "HTTP hook fields", retrieved 2026-09-25). */
  readonly url?: string;
  /** Extra headers on an `http` handler's request; values interpolate `$VAR` names drawn from `allowedEnvVars` (same source). */
  readonly headers?: Readonly<Record<string, string>>;
  /** The environment variable names an `http` handler's headers may interpolate; unlisted references resolve empty (same source). */
  readonly allowedEnvVars?: readonly string[];
  /** The already-connected MCP server an `mcp_tool` handler calls — the scoped `plugin:<plugin>:<server>` name for a plugin-bundled one (code.claude.com/docs/en/hooks, "MCP tool hook fields", retrieved 2026-09-25). */
  readonly server?: string;
  /** The tool an `mcp_tool` handler calls on that server (same source). */
  readonly tool?: string;
  /** The arguments an `mcp_tool` handler passes; string values substitute `${path}` from the hook's JSON input (same source). */
  readonly input?: Readonly<Record<string, unknown>>;
  /** The prompt text a `prompt` or `agent` handler sends to the model; `$ARGUMENTS` stands for the hook input JSON (code.claude.com/docs/en/hooks, "Prompt and agent hook fields", retrieved 2026-09-25). */
  readonly prompt?: string;
  /** The model a `prompt` or `agent` handler evaluates under; absent means a fast default (same source). */
  readonly model?: string;
  /**
   * The {@link tool} a `command` handler runs — a `{ file }` tool for a committed script.
   * temper's own edge, never projected: the handler entry in `settings.json` keeps the
   * documented fields alone, and the edge rides the lock to the tool, whose file is a
   * declared input. Declared rather than read off `command`, because parsing a command
   * string for the path it runs is mining (intent invariant 1); the script's path is
   * stated once, on the tool.
   */
  readonly runs?: Member;
}

/** The edge field a runner names the {@link tool} it runs under — temper's own, never a
 * projected key. The engine's `RUNS_FIELD` (`src/drift.rs`). */
export const RUNS_FIELD = "runs";

/**
 * A tool — the one home of a command the harness runs: a package's bin, a committed file,
 * or a system tool. Exactly one variant; its runners point at the member by edge.
 */
export type Tool =
  | {
      readonly package: string;
      readonly bin: string;
      /**
       * The project whose dependency the package is, a directory relative to the
       * repository root: its `packageManager` and lockfile record the version and its
       * `node_modules/.bin` holds the bin, in place of the program's.
       */
      readonly project?: string;
    }
  | { readonly file: string }
  | { readonly system: string };

/** Every leaf a tool member may carry — the union of {@link Tool}'s variants, flat. */
export interface ToolFields {
  readonly package?: string;
  readonly bin?: string;
  readonly project?: string;
  readonly file?: string;
  readonly system?: string;
}

/** What `tool(...)` takes: one {@link Tool} variant, plus an optional member `name`. */
export type ToolInit = Tool & { readonly name?: string };

/** The default tool: the temper package's own bin. */
const TEMPER_TOOL: Tool = { package: "@dtmd/temper", bin: "temper" };

/**
 * `tool` at the embedded locus, hosted by the root member: it owns no file, projects
 * nothing, and registers nothing. Fields-only.
 */
const toolKind: KindDefinition<ToolFields> = kind<ToolFields>({
  name: "tool",
  locus: { kind: "embedded" },
  unitShape: "file",
  shape: "fields",
  leaves: { package: true, bin: true, project: true, file: true, system: true },
});

/**
 * `handler` — one entry in a hook's `hooks` array, at the **embedded** locus: it owns no
 * file and no glob, living inside its host matcher group and keyed by its position there
 * (`…/handler/0`). Fields-only (no body slot) and channel-less: a handler reaches the
 * world only through the hook whose event fires it. Matching handlers run in parallel, so
 * the position is an address and carries no runtime meaning.
 *
 * The kind's own format fact — that a matcher group carries its handlers in a `hooks`
 * array, keyed by position — is cited here, the point of claim.
 */
export const handler: KindDefinition<Handler> = kind<Handler>({
  name: "handler",
  locus: { kind: "embedded" },
  unitShape: "file",
  shape: "fields",
  cite: "https://code.claude.com/docs/en/hooks (retrieved 2026-09-29)",
  edgeFields: [{ field: RUNS_FIELD, to: [toolKind] }],
});

/**
 * A tool member's name, absent an authored one: the bin, the file's last segment, or the
 * system tool's name.
 */
function toolName(init: Tool): string {
  if ("package" in init) return init.bin;
  if ("file" in init) return init.file.split("/").filter((segment) => segment !== "").pop() ?? init.file;
  return init.system;
}

/**
 * Build a tool member. Absent an init, the tool is the temper package's bin.
 *
 * # Throws
 * If a variant's value is blank, the init carries more than one variant, or a `file`
 * runs through a `node_modules` directory.
 */
function toolMember(init: ToolInit = TEMPER_TOOL): Member {
  const variants = (["package", "file", "system"] as const).filter((key) => key in init);
  if (variants.length !== 1) {
    throw new Error(
      `tool: state exactly one of \`{ package, bin }\`, \`{ file }\` or \`{ system }\` — ` +
        `got ${variants.length === 0 ? "none" : variants.map((key) => `\`${key}\``).join(", ")}.`,
    );
  }
  const { name, ...variant } = init;
  if ("project" in variant && !("package" in variant)) {
    throw new Error("tool: `project` names where a `{ package, bin }` tool's package is installed — a `{ file }` or `{ system }` tool has none.");
  }
  for (const [key, value] of Object.entries(variant)) {
    if (typeof value !== "string" || value.trim() === "") {
      throw new Error(`tool: \`${key}\` is blank — a tool names what it runs.`);
    }
  }
  // An installed file is per machine and uncommitted (pnpm's `.bin` shim embeds the
  // checkout's absolute path), so the repository never carries it.
  if ("file" in variant && variant.file.split(/[\\/]/).includes("node_modules")) {
    throw new Error(
      `tool: \`${variant.file}\` runs through a \`node_modules\` directory, which a package manager installs per machine — ` +
        "declare the package form `{ package, bin, project? }` instead, whose anchored `.bin` path its lockfile pins.",
    );
  }
  const tool = variant as Tool;
  return toolKind({ ...tool, name: name ?? toolName(tool) });
}

/**
 * A requirement's template beyond its identity and its prose — the slots every member of
 * the `requirement` kind, and of each subkind of it, carries as fields
 * (specs/model/contract.md, "requirement — a shipped kind, not a primitive"). The
 * identity is the member's `name`, the one satisfies edges target; the prose is the
 * member's own `prose`, a `text` span carried verbatim and never interpreted.
 */
export interface RequirementFields {
  /** What may fill it — the kind's value; absent, any kind's member may. */
  readonly kind?: KindDefinition<any>;
  /** Whether it must be filled; absent inherits the shipped fill default (at least one satisfier, at error). */
  readonly required?: boolean;
  /** Clauses over its opt-in selection — the members whose `satisfies` names it. */
  readonly clauses?: readonly Clause[];
  /** The typed delegate judging its behavioral remainder; absent, it is unheld. */
  readonly verifier?: Verifier;
}

/** What `requirement(…)` takes: a {@link Requirement} literal, plus the member's `name` where no map key supplies it. */
export type RequirementInit = Requirement & { readonly name?: string };

/**
 * `requirement` at the embedded locus, hosted by the root member: it owns no file and
 * projects nothing. A member of it, or of a subkind `extend(requirement, …)` mints, is a
 * requirement the harness declares.
 */
const requirementKind: KindDefinition<RequirementFields> = kind<RequirementFields>({
  name: "requirement",
  locus: { kind: "embedded" },
  unitShape: "file",
  shape: "fields",
  leaves: { kind: true, required: true, clauses: true, verifier: true },
});

/**
 * Build a requirement member from a literal. The string prose becomes the member's
 * `text` span byte for byte — no dedent, since the lock carries a requirement's prose
 * exactly as authored. Absent a `name`, the requirement map's key supplies one.
 *
 * # Throws
 * If `prose` is not a string, or carries a marker the prose constructors reserve.
 */
function requirementMember(init: RequirementInit): Member {
  const { name, prose, ...fields } = init;
  if (typeof prose !== "string") {
    throw new Error(`requirement${name === undefined ? "" : ` \`${name}\``}: \`prose\` is the authored intent, a string.`);
  }
  if (prose.includes("\u0000") || prose.includes("\u0001")) {
    throw new Error(
      `requirement${name === undefined ? "" : ` \`${name}\``}: \`prose\` carries U+0000 or U+0001, ` +
        `the markers temper's prose constructors reserve for mentions and includes.`,
    );
  }
  const words: Text = { kind: "text", template: prose, mentions: [], includes: [] };
  return requirementKind({ ...fields, name: name ?? "", prose: words });
}

/**
 * The authored `requirement` constructor — {@link requirementKind}'s facts over
 * {@link requirementMember}. As a kind value it is what `extend(requirement, { name, … })`
 * takes, minting a subkind whose members are requirements too.
 */
export const requirement: KindDefinition<RequirementFields, RequirementInit> & ((init: RequirementInit) => Member) =
  Object.assign(requirementMember, {
    facts: requirementKind.facts,
    key: requirementKind.key,
  });

/**
 * The default contract for `requirement` — two clauses, each judged over every declared
 * requirement's own opt-in selection rather than over the kind's population. `count` is
 * the fill default, at least one satisfier; a requirement declared `required: false`
 * reads it at advisory rather than not at all. `resolves` holds every `satisfies` link to a
 * declared requirement.
 */
export const requirementDefaultContract: readonly Clause[] = [
  clause(count({ min: 1 }), {
    severity: "required",
    guidance:
      "No member opts in to fill this requirement: nothing in the harness declares a `satisfies` link naming it, so the intent its prose states has no home. Add the requirement's name to the `satisfies` of the member that carries the intent, or author that member. A requirement declared `required: false` reads this clause at advisory, so an aspiration still reports; dial this label to `advisory` while a tree mid-adoption has not filled its requirements yet.",
    cite: "https://github.com/duct-tape-and-markdown/temper/blob/main/specs/model/contract.md#requirement--a-shipped-kind-not-a-primitive (retrieved 2026-11-26)",
  }),
  clause(resolves(), {
    severity: "required",
    guidance:
      "This member's `satisfies` names a requirement the harness does not declare, so the claim fills nothing — most often a typo, or a requirement renamed or retired under it. Fix the name, declare the requirement in the harness `require` map or a member's `requires`, or drop the link. Dial this label to `advisory` while a renamed requirement's old claims are still being moved.",
    cite: "https://github.com/duct-tape-and-markdown/temper/blob/main/specs/model/contract.md#requirement--a-shipped-kind-not-a-primitive (retrieved 2026-11-26)",
  }),
];

/** Whether a member is a requirement: of the `requirement` kind, or a subkind anywhere down its chain. */
export function isRequirement(member: Member): boolean {
  return extendsKind(member.facts, requirementKind.facts);
}

/**
 * The requirement a map entry declares under `name`, as the declaration rows read it. A
 * literal is itself; a requirement member yields its template, its prose rendered from
 * its `text` span.
 *
 * # Throws
 * If the value is a member of no requirement kind, a member named other than `name`, or a
 * member whose prose is absent or not a `text` span.
 */
export function requirementOf(name: string, value: RequirementValue): Requirement {
  if (!("facts" in value)) return value;
  const at = `requirement \`${name}\``;
  if (!isRequirement(value)) {
    throw new Error(
      `${at}: a requirement map holds requirements, and \`${value.name}\` is a member of kind ` +
        `\`${value.kind}\` — pass \`requirement(…)\` or a member of a kind extending it.`,
    );
  }
  if (value.name !== "" && value.name !== name) {
    throw new Error(`${at}: the member is named \`${value.name}\`, and a requirement has one identity — name it once.`);
  }
  if (value.prose?.kind !== "text") {
    throw new Error(
      `${at}: a requirement's prose is the authored intent, a \`text\` span — ` +
        `${value.prose === undefined ? "it states none" : `got a \`${value.prose.kind}\` body`}.`,
    );
  }
  const field = (key: keyof RequirementFields): unknown => value.fields.find(([held]) => held === key)?.[1];
  const read: Requirement = {
    prose: renderText(value.prose),
    kind: field("kind") as RequirementFields["kind"],
    required: field("required") as boolean | undefined,
    clauses: field("clauses") as readonly Clause[] | undefined,
    verifier: field("verifier") as Verifier | undefined,
  };
  REQUIREMENT_MEMBERS.set(read, value);
  return read;
}

/**
 * The member each requirement {@link requirementOf} read off a member came from, keyed by
 * the requirement it returned — so the lowering that keys a requirement as the root's
 * nested member reads its kind (a subkind's own name) and its leaves (a subkind's own
 * fields) off the member, while every other reader keeps the erased {@link Requirement}.
 */
const REQUIREMENT_MEMBERS = new WeakMap<Requirement, Member>();

/** The member a requirement was read off ({@link requirementOf}), or `undefined` for a literal. */
export function requirementSource(requirement: Requirement): Member | undefined {
  return REQUIREMENT_MEMBERS.get(requirement);
}

/** The embedded kinds the root member hosts — the grammar's set, re-exported beside the kinds. */
export { ROOT_HOSTED_KINDS };

/** The authored `tool` constructor — {@link toolKind}'s facts over {@link toolMember}. */
export const tool: KindDefinition<ToolFields, ToolInit> & ((init?: ToolInit) => Member) = Object.assign(toolMember, {
  facts: toolKind.facts,
  key: toolKind.key,
});

/**
 * A Claude Code hook — a fields-only registration member surfacing inside
 * `settings.json`, keyed under its lifecycle event. It owns no artifact of its own: one
 * `hook(...)` call mints one **matcher group**, carrying the group's own `matcher` beside
 * the ordered {@link Handler}s it fires, however many that is. The typed fields fold into
 * its manifest entry; emit erases it into a registration write fact (`emit.ts`).
 *
 * The two levels are two surfaces, with nothing duplicated across them: the group's own
 * field is `matcher`, and every handler field — the documented common row plus each
 * handler kind's, each cited where it is claimed — belongs to {@link Handler} alone. The
 * read gives each entry of `hooks` back as a `handler` member at
 * `<hook-address>/handler/<position>`, which is where {@link handlerDefaultContract}
 * judges it; {@link hookDefaultContract} judges the group's own field alone.
 *
 * `once` is deliberately untyped: the docs honor it only on a hook declared in skill
 * frontmatter and ignore it in settings files, and this kind's locus *is* a settings file
 * — typing it would invite dead configuration (code.claude.com/docs/en/hooks, "Common
 * fields", retrieved 2026-09-25).
 */
export interface Hook {
  /**
   * The tool-name filter a tool-scoped event fires on (`"*"`/`""`/absent = all) — the
   * matcher group's own key, scoping every handler under it, since Claude Code carries the
   * matcher at the group level (code.claude.com/docs/en/hooks, "Matcher patterns",
   * retrieved 2026-09-25).
   */
  readonly matcher?: string;
  /**
   * The handlers this group fires, in wire order — the group's `hooks` array, each entry
   * addressed by its position (`…/handler/0`). Required: the handlers are what the group
   * does, and a group carrying no handler array is a shape Claude Code itself ignores.
   * Matching handlers run in parallel, so the order is an address and carries no runtime
   * meaning (code.claude.com/docs/en/hooks, "Matcher patterns", retrieved 2026-09-29).
   */
  readonly hooks: readonly Handler[];
}

/**
 * The manifest Claude Code's harness-level settings reside in — the file the assembly's
 * residual settings keys fold into as opaque residue, the same manifest the `hook` kind's
 * registrations surface inside (code.claude.com/docs/en/settings, retrieved 2026-07-16).
 */
export const SETTINGS_MANIFEST = "settings.json";

/** The `hooks.<Event>` collection address's key-path — the `hook` kind's own address, and
 * the tap hook registration's, since a tap hook is an ordinary `hook` entry. */
const HOOK_KEY_PATH = "hooks.<Event>";

/**
 * The key a matcher group carries its handler array under — {@link Hook}'s `hooks` field,
 * the `member_key` of the kind's group-array entry shape, and the field name the join in
 * `declarations.ts` reads to merge a synthesized tap hook into an authored group. One
 * home, so the authored surface, the declared entry shape and the join cannot drift
 * (code.claude.com/docs/en/hooks, "Matcher patterns", retrieved 2026-09-29).
 */
export const HOOK_HANDLER_KEY = "hooks";

/** The one group-level field a matcher group lifts beside its handlers — {@link Hook}'s
 * `matcher`, and the other half of the group's identity the join keys on (same source). */
export const HOOK_MATCHER_KEY = "matcher";

/**
 * A hook member's **name** — its lifecycle `event`, then `:` and the matcher's authored
 * bytes; the bare event where the group binds no matcher
 * (`hook:PostToolUse:Edit|Write`, `hook:SessionStart`).
 *
 * Name and collection key part company because the **group** is the member and the event
 * keys them all: Claude Code nests several matcher groups under one event, and two
 * members at one address is a malformed lock. The matcher is joined verbatim, never
 * normalized — `Edit|Write` and `Edit, Write` are two groups on the wire and two members
 * here — which is also why an authored empty matcher joins as the empty bytes it is.
 */
function hookMemberName(event: string, matcher: string | undefined): string {
  return matcher === undefined ? event : `${event}:${matcher}`;
}

/**
 * The `hooks.<Event>` collection key a hook member's name was joined onto — its text
 * before its own first `:`. The inverse of {@link hookMemberName} for the one reader that
 * needs the key back: a registration row keys where the group writes, and the group still
 * writes under `hooks.<Event>` (`declarations.ts`). No documented lifecycle event carries
 * a colon, so the first one is the join's.
 */
export function hookCollectionKey(name: string): string {
  const colon = name.indexOf(":");
  return colon < 0 ? name : name.slice(0, colon);
}

/**
 * `hook` — a `settings.json` `hooks.<Event>` registration member: a fields-only kind (no
 * body slot), its members discovered off the `.claude/settings.json` manifest at the
 * `hooks.<Event>` collection address, keyed by lifecycle event; registers on the `event`
 * channel (code.claude.com/docs/en/hooks, retrieved 2026-07-15). The first manifest kind
 * temper ships — the read side of the manifest-authoring surface.
 *
 * Its one template layer names {@link handler}, the embedded kind of each entry in the
 * group's `hooks` array. An embedded layer, so it carries no `path` — a handler owns no
 * unit of its own, unlike `skill`'s file-child twin.
 */
const hookGroup: KindDefinition<Hook> = kind<Hook>({
  name: "hook",
  locus: { kind: "at", root: ".claude", glob: SETTINGS_MANIFEST },
  unitShape: "file",
  registration: [{ via: "event", field: "event" }],
  shape: "fields",
  collectionAddress: {
    keyPath: HOOK_KEY_PATH,
    entryShape: `group-array(${HOOK_HANDLER_KEY};${HOOK_MATCHER_KEY})`,
  },
  templates: [{ kind: handler }],
  guidance:
    "keep a handler's `type` among `command`/`http`/`mcp_tool`/`prompt`/`agent`; a `command` handler needs a `command`, an `http` handler a `url`; the `matcher` filters tool-scoped events and is inert on events that carry no tool (`UserPromptSubmit`, `Stop`, and their siblings).",
});

/**
 * The one kind whose author writes no `name`: the author names the lifecycle **event** —
 * the runtime's word for the fact, keyed `event` — and the member's identity is that
 * event joined with its matcher ({@link hookMemberName}), because the event keys every
 * group under it and two members at one address is a malformed lock. The module the lift
 * scaffolds and the row the emit writes both spell the key the wire uses; the composition
 * happens here, once, rather than at every reader of a hook's address.
 *
 * # Throws
 * If `name` is handed without `event` ({@link HOOK_NAME_REMEDY}) — the moved spelling an
 * untypechecked program can still pass. If the matcher carries a `/` — the separator the member-address grammar cuts an
 * address at, which in a name truncates the member and re-seats every handler beneath it
 * ({@link isNameQualifier}).
 */
function hookMember(init: HookInit): Member {
  refuseAuthoredName("hook", init, HOOK_NAME_REMEDY);
  const { event, ...group } = init;
  if (group.matcher !== undefined && !isNameQualifier(group.matcher)) {
    throw new Error(
      `hook \`${event}\`: matcher \`${group.matcher}\` carries a \`/\`, and a hook's name ` +
        `joins its matcher after a \`:\` (\`hook:${event}:${group.matcher}\`) — the \`/\` is ` +
        `the separator an address is cut at, so the member and its handlers would answer to ` +
        `an address naming something else (specs/model/representation.md, "member").`,
    );
  }
  return hookGroup({ ...group, name: hookMemberName(event, group.matcher) });
}

/** The words `hook({ name })` fails with — at `tsc` through {@link HookInit}'s
 * {@link Remedy} slot, and at runtime through {@link refuseAuthoredName}: one spelling. */
const HOOK_NAME_REMEDY = "a hook's lifecycle event is its `event`: write `hook({ event, matcher, hooks })`";

/** The words `gateHook({ name })` fails with, as {@link HOOK_NAME_REMEDY} is `hook`'s. */
const GATE_HOOK_NAME_REMEDY = "a gate hook's lifecycle event is its `event`: write `gateHook({ event, matcher })`";

/**
 * Refuses an init carrying the moved `name` and no `event` — the spelling the
 * {@link Remedy} slot fails at `tsc`, met at runtime by a program nothing typechecked, so
 * it throws the Remedy's own words rather than reading through an absent event.
 */
function refuseAuthoredName(constructor: string, init: { readonly event?: unknown; readonly name?: unknown }, remedy: string): void {
  if (init.name !== undefined && init.event === undefined) {
    throw new Error(`${constructor} \`${String(init.name)}\`: ${remedy}.`);
  }
}

/**
 * What `hook(...)` takes: a matcher group's init keyed by its lifecycle `event` in place
 * of a `name` — the member's name is composed from the event and matcher, never authored
 * — plus a {@link Remedy} slot for each field that moved, so the old spelling fails `tsc`
 * naming where the field went.
 */
export type HookInit = Omit<MemberInit<Hook>, "name"> & {
  /** The lifecycle event the group registers under — the `hooks.<Event>` key
   * (code.claude.com/docs/en/hooks, retrieved 2026-09-25). */
  readonly event: string;
  readonly name?: Remedy<typeof HOOK_NAME_REMEDY>;
  readonly type?: Remedy<"`type` moved to a handler: write `hooks: [{ type, command }]`">;
  readonly command?: Remedy<"`command` moved to a handler: write `hooks: [{ type, command }]`, or use `gateHook()` for a temper gate">;
  readonly timeout?: Remedy<"`timeout` moved to a handler: write `hooks: [{ type, command, timeout }]`">;
};

/** The authored `hook` constructor — {@link hookGroup}'s facts over {@link hookMember}'s
 * name composition. */
export const hook: KindDefinition<Hook, HookInit> = Object.assign(hookMember, {
  facts: hookGroup.facts,
  key: hookGroup.key,
  render: hookGroup.render,
});

/**
 * The lifecycle events temper's own gate rides — the session-start report and the guard's
 * two edges. A gate hook on any other event fires no temper verb, so the type refuses it.
 */
export type GateHookEvent = "SessionStart" | "PreToolUse" | "PostToolUse";

/**
 * A gate hook's authored surface: the event and matcher that place its matcher group, and
 * the one fact the member states — the {@link tool} it runs. Absent, the tool is the temper
 * package's bin, run from the program's `node_modules/.bin`. The command is never
 * authored: the engine renders it from the tool at emit, so the bytes a gate hook runs
 * have one home.
 */
export interface GateHookInit {
  /** The lifecycle event the group registers under, as on {@link hook}. */
  readonly event: GateHookEvent;
  readonly name?: Remedy<typeof GATE_HOOK_NAME_REMEDY>;
  /** The tool-name filter the group binds, as on {@link Hook}; absent on `SessionStart`. */
  readonly matcher?: string;
  /** The {@link tool} the hook runs as temper — a composed `tool(...)` member. */
  readonly tool?: Member;
  readonly binary?: Remedy<"`binary` gave way to `tool`: write `gateHook({ event, tool: tool({ package, bin }) })`, or omit it for the temper package's bin">;
  /** The requirements this member fills — every member's `satisfies` edge, as on
   * {@link hook} (specs/model/contract.md, "edge"). */
  readonly satisfies?: readonly string[];
}

/**
 * The tool-name matcher the guard's `PreToolUse` edge binds — Claude Code's own
 * file-writing tools (`code.claude.com/docs/en/hooks`, retrieved 2026-07-24).
 */
export const GUARD_MATCHER = "Write|Edit|MultiEdit";

/**
 * The tool-name matcher the guard's `PostToolUse` edge binds: Claude Code's shell tool,
 * whose write carries no file path, so the guard judges the tree the call left
 * (`code.claude.com/docs/en/hooks`, retrieved 2026-12-03).
 */
export const SHELL_MATCHER = "Bash";

/**
 * The key a gate hook's registration row carries the address of the tool it runs under —
 * the engine's `GATE_TOOL_KEY` (`src/drift.rs`), which consumes it at emit and renders the
 * handler's command in its place. Colon-qualified so no typed {@link Hook} field can spell
 * it. `null` is a gate hook declaring no tool, so the default has one spelling, the
 * engine's.
 */
export const GATE_TOOL_KEY = "temper:gate-tool";

/**
 * The key a member carries the address of the tool its temper command runs under (`null`
 * declaring none) — the engine's `COMMAND_TOOL_KEY` (`src/drift.rs`), which consumes it at
 * emit and renders that tool's command wherever the member spells {@link COMMAND_SLOT}, in
 * its body and its field strings. The command has one spelling, the engine's, the same one a
 * gate hook's handler runs.
 */
export const COMMAND_TOOL_KEY = "temper:command-tool";

/** Where a member carrying {@link COMMAND_TOOL_KEY} places the rendered temper command. */
export const COMMAND_SLOT = "{{temper:command}}";

/**
 * The key a delivery hook's registration row carries the address of the tool it runs under
 * — the engine's `DELIVER_TOOL_KEY` (`src/drift.rs`), which renders the handler's command
 * as `deliver .` in its place. Its own key, apart from {@link GATE_TOOL_KEY}, because the
 * delivery and the guard's shell edge both ride `PostToolUse`: the row names its verb.
 */
export const DELIVER_TOOL_KEY = "temper:deliver-tool";

/** The tool-name matcher the delivery's `PostToolUse` hook binds: the shell and the search tool. */
export const DELIVERY_MATCHER = "Bash|Grep";

/** The lifecycle events the delivery rides: the touch, the runtime's own load, and the compaction that clears what is held. */
type DeliveryHookEvent = "PostToolUse" | "InstructionsLoaded" | "PostCompact";

/** A temper-verb hook's fact: the row key its tool address rides under, which names the
 * verb the engine renders, and its declared tool (`null` declaring none). */
interface VerbHookFact {
  readonly key: typeof GATE_TOOL_KEY | typeof DELIVER_TOOL_KEY;
  readonly tool: Member | null;
}

/** Each temper-verb hook member's fact — what {@link gateHook} and {@link deliveryHook}
 * record and {@link verbHookFact} reads, keyed by the member itself so the member's typed
 * fields stay exactly the manifest entry they project to. */
const verbHookFacts = new WeakMap<Member, VerbHookFact>();

/** The one `command` handler a temper-verb hook carries, its `runs` edge the tool. */
function verbHookMember(
  constructor: string,
  init: { readonly event: string; readonly matcher?: string; readonly tool?: Member; readonly satisfies?: readonly string[] },
  key: VerbHookFact["key"],
): Member {
  if (init.tool !== undefined && !isTool(init.tool)) {
    throw new Error(
      `${constructor} \`${init.event}\`: \`tool\` names what the hook runs — pass a \`tool(...)\` ` +
        `member, or omit it for the temper package's bin.`,
    );
  }
  const handlers: readonly Handler[] = [init.tool === undefined ? { type: "command" } : { type: "command", runs: init.tool }];
  const satisfies = init.satisfies === undefined ? {} : { satisfies: init.satisfies };
  const member =
    init.matcher === undefined
      ? hook({ event: init.event, hooks: handlers, ...satisfies })
      : hook({ event: init.event, matcher: init.matcher, hooks: handlers, ...satisfies });
  verbHookFacts.set(member, { key, tool: init.tool ?? null });
  return member;
}

/**
 * A temper gate hook — a {@link hook} member whose single `command` handler runs the
 * temper verb its event fires, with the tool it reaches. The handler carries the tool as
 * its `runs` edge, so the lock records which tool the gate runs. The member is an ordinary
 * matcher group in every other respect: its name joins its matcher as any hook's does,
 * and a tap hook at the same event and matcher joins it as a further handler.
 *
 * # Throws
 * If `name` is handed without `event` ({@link GATE_HOOK_NAME_REMEDY}), `tool` is not a
 * `tool(...)` member, or the matcher carries a `/` ({@link hook}).
 */
export function gateHook(init: GateHookInit): Member {
  refuseAuthoredName("gateHook", init, GATE_HOOK_NAME_REMEDY);
  return verbHookMember("gate hook", init, GATE_TOOL_KEY);
}

/** What {@link deliveryHook} takes: the event and matcher that place its group, and the tool it runs. */
interface DeliveryHookInit {
  /** The lifecycle event the group registers under. */
  readonly event: DeliveryHookEvent;
  /** The tool-name filter the group binds — {@link DELIVERY_MATCHER} on `PostToolUse`. */
  readonly matcher?: string;
  /** The {@link tool} the hook runs as temper; absent, the temper package's bin. */
  readonly tool?: Member;
  /** The requirements this member fills, as on {@link hook}. */
  readonly satisfies?: readonly string[];
}

/**
 * A temper delivery hook — a {@link hook} member whose single `command` handler runs
 * `temper deliver`, the engine rendering the command from the tool as it does a gate
 * hook's. A matcher group like any other in every other respect.
 *
 * # Throws
 * If `tool` is not a `tool(...)` member, or the matcher carries a `/` ({@link hook}).
 */
export function deliveryHook(init: DeliveryHookInit): Member {
  return verbHookMember("delivery hook", init, DELIVER_TOOL_KEY);
}

/**
 * The tool a gate hook member reaches — `null` where it declares none (the temper
 * package's bin) — or `undefined` where `member` is not a gate hook (a delivery hook is
 * not one: the gate's command is the guard's and the report's alone).
 */
export function gateHookTool(member: Member): Member | null | undefined {
  const fact = verbHookFacts.get(member);
  return fact?.key === GATE_TOOL_KEY ? fact.tool : undefined;
}

/** A gate or delivery hook member's fact — its row key and tool — or `undefined` where
 * `member` is neither. The one reader is the registration erasure (`declarations.ts`). */
export function verbHookFact(member: Member): VerbHookFact | undefined {
  return verbHookFacts.get(member);
}

/**
 * The key a tap handler carries its declaration's tool address under — the engine's
 * `TAP_TOOL_KEY` (`src/drift.rs`), which consumes it at emit and renders the handler's
 * command in its place, anchored at the project. Carried on the **handler**, not the row,
 * because a tap joins an authored group at the same (event, matcher) as a further handler
 * (`declarations.ts`). Colon-qualified so no typed {@link Handler} field can spell it;
 * `null` is a declaration naming no tool, so the default has one spelling, the engine's.
 */
export const TAP_TOOL_KEY = "temper:tap-tool";

/**
 * The key a tap handler carries the name of the telemetry declaration it speaks for — the
 * engine's `TAP_DECLARATION_KEY` (`src/drift.rs`), which names it when two declarations
 * sharing a tap resolve to different commands, then drops it before a byte is projected.
 */
export const TAP_DECLARATION_KEY = "temper:tap-declaration";

/**
 * The tap hook registration's `hooks.<Event>` key-path and {@link Hook} fields — the
 * provider fact {@link tapHookRows} (`declarations.ts`) fills rather than authors inline.
 * One matcher group like any authored one: the per-event `matcher`
 * {@link TELEMETRY_EVENT_HOOKS} names lifted beside one `command` handler per distinct
 * declared tool, each carrying that tool's address ({@link TAP_TOOL_KEY}; `null` naming
 * none) and the declaration naming it ({@link TAP_DECLARATION_KEY}) — the engine renders
 * each tool's command, merges the handlers that agree into one tap, and refuses the rest —
 * so a synthesized row and an authored one are the same shape and the join in
 * `declarations.ts` can merge one into the other.
 */
export function tapHookRegistration(
  declarations: readonly { readonly tool: string | null; readonly named: string }[],
  matcher: string,
): { readonly keyPath: string; readonly fields: Array<[string, unknown]> } {
  const handlers = declarations.map(({ tool, named }) => ({
    type: "command",
    [TAP_TOOL_KEY]: tool,
    [TAP_DECLARATION_KEY]: named,
  }));
  return {
    keyPath: HOOK_KEY_PATH,
    fields: [
      [HOOK_MATCHER_KEY, matcher],
      [HOOK_HANDLER_KEY, handlers],
    ],
  };
}

/**
 * A Claude Code MCP server — a fields-only registration member surfacing inside
 * `.mcp.json`, keyed by name under `mcpServers`. It owns no artifact of its own; its
 * `type` names the transport (`stdio` default, or `http`/`streamable-http`/`sse`/`ws`),
 * and each transport reads a different field set — `command`/`args`/`env` for a local
 * stdio process, `url`/`headers` for a remote connection
 * (code.claude.com/docs/en/mcp, retrieved 2026-07-15). Authoring `mcpServer(...)` builds a
 * member whose typed fields fold into its `mcpServers.*` entry; emit erases it into a
 * registration write fact (`emit.ts`).
 */
export interface McpServer {
  /**
   * The transport. Absent reads as `stdio`, so an entry that carries a `url` but no
   * `type` is a configuration error — Claude Code treats it as a stdio server and skips
   * it. `streamable-http` is an alias for `http`.
   */
  readonly type?: "stdio" | "http" | "streamable-http" | "sse" | "ws";
  /** The executable a stdio server runs. */
  readonly command?: string;
  /** The arguments passed to a stdio server's `command`. */
  readonly args?: readonly string[];
  /** Environment variables set in a stdio server's process. */
  readonly env?: Readonly<Record<string, string>>;
  /** The endpoint a remote (`http`/`sse`/`ws`) server connects to. */
  readonly url?: string;
  /** Static headers sent to a remote server. */
  readonly headers?: Readonly<Record<string, string>>;
  /** Milliseconds before a tool call to this server aborts. */
  readonly timeout?: number;
}

/**
 * `mcpServer` — a `.mcp.json` `mcpServers.*` registration member: a fields-only kind (no
 * body slot), its members discovered off the `.mcp.json` manifest at the `mcpServers.*`
 * collection address, keyed by server name; registers on the `connection` channel
 * (code.claude.com/docs/en/mcp, retrieved 2026-07-15). The second manifest kind temper
 * ships, and the first whose entries are objects — each server's fields fold into the
 * member the read surfaces.
 */
export const mcpServer: KindDefinition<McpServer> = kind<McpServer>({
  name: "mcp-server",
  locus: { kind: "at", root: ".", glob: ".mcp.json" },
  unitShape: "file",
  registration: [{ via: "connection" }],
  shape: "fields",
  collectionAddress: { keyPath: "mcpServers.*", entryShape: "object" },
});

/**
 * A Claude Code installed plugin — a fields-only registration member surfacing inside
 * `.claude/settings.json`, keyed by its `<plugin>@<marketplace>` identity
 * (`formatter@my-marketplace`). It owns no artifact of its own, and unlike a hook (array
 * value) or an MCP server (object value) its entry's value is a bare scalar, so the
 * member carries exactly one field (code.claude.com/docs/en/plugins-reference, retrieved
 * 2026-07-16).
 *
 * The members a plugin *contributes* — its skills, agents, hooks, MCP servers — live in
 * the plugin cache, outside the corpus. Their reach is unmodeled and named as such: this
 * kind types the enablement entry, never the plugin's own surface.
 */
export interface InstalledPlugin {
  /**
   * Whether the harness loads the plugin. Claude Code writes `true` at install or enable
   * time; `false` is a plugin left installed but not loaded, and its documented semantics
   * gate the member off its one channel — the gate rides this field, never a second
   * registration entry.
   */
  readonly enabled: boolean;
}

/**
 * A Claude Code known marketplace — the consumer half of the plugin-distribution graph, a
 * fields-only registration member surfacing inside `.claude/settings.json` under
 * `extraKnownMarketplaces`, keyed by the marketplace name a user has registered. Distinct
 * from the publisher-side {@link Marketplace} catalog: that document is a marketplace's own
 * `.claude-plugin/marketplace.json`, this entry is one consumer's record that they have
 * added it — two documents, two owners. The product stores the same registry per-user in
 * `known_marketplaces.json`; `extraKnownMarketplaces` is the committable, project-scoped
 * spelling temper types (code.claude.com/docs/en/plugin-marketplaces, retrieved 2026-07-17).
 *
 * Its value is an object (unlike an installed plugin's bare boolean), so the member folds
 * the object's fields: where to fetch the marketplace from, and whether the harness keeps it
 * up to date.
 */
export interface KnownMarketplace {
  /**
   * Where the harness fetches this marketplace from — the same documented `source` union a
   * marketplace lists its plugins by ({@link MarketplaceSource}): a `./`-relative path, or an
   * object naming `github`, `url`, `git-subdir`, or `npm`
   * (code.claude.com/docs/en/plugin-marketplaces, retrieved 2026-07-17).
   */
  readonly source: MarketplaceSource;
  /**
   * Whether the harness re-fetches the marketplace catalog on its own. Omitting it leaves the
   * harness's default in force; the field only pins the choice
   * (code.claude.com/docs/en/plugin-marketplaces, retrieved 2026-07-17).
   */
  readonly autoUpdate?: boolean;
}

/**
 * `knownMarketplace` — a `settings.json` `extraKnownMarketplaces` registration member: a
 * fields-only kind (no body slot), its members discovered off the `.claude/settings.json`
 * manifest at the `extraKnownMarketplaces.*` collection address, keyed by marketplace name;
 * registers on the `registry` channel — the entry's own presence is the registration, and
 * whether the marketplace it names actually resolves is a fetch-time fact temper cannot
 * decide, so the channel is never provably dead (code.claude.com/docs/en/plugin-marketplaces,
 * retrieved 2026-07-17). The fourth registration member temper ships.
 */
export const knownMarketplace: KindDefinition<KnownMarketplace> = kind<KnownMarketplace>({
  name: "known-marketplace",
  locus: { kind: "at", root: ".claude", glob: SETTINGS_MANIFEST },
  unitShape: "file",
  registration: [{ via: "registry" }],
  shape: "fields",
  collectionAddress: { keyPath: "extraKnownMarketplaces.*", entryShape: "object" },
});

/**
 * The default contract for `known-marketplace` — **deliberately empty**. The format
 * documents no decidable schema beyond the shape the {@link KnownMarketplace} type already
 * holds: `source` is the same union {@link Marketplace} carries and reuses its typing,
 * `autoUpdate` is a bare optional boolean, and the key is the member's identity (a
 * marketplace name) rather than a declared field a clause could range over. Nothing decidable
 * survives that the type does not already enforce, so the honest encoding is the empty
 * contract, not a forged clause — the `installedPluginDefaultContract` precedent.
 */
export const knownMarketplaceDefaultContract: readonly Clause[] = [];

/**
 * `installedPlugin` — a `settings.json` `enabledPlugins` registration member: a
 * fields-only kind (no body slot), its members discovered off the `.claude/settings.json`
 * manifest at the `enabledPlugins.*` collection address, keyed by plugin identity;
 * registers on the `enablement` channel — the entry's own presence is the registration
 * (code.claude.com/docs/en/plugins-reference, retrieved 2026-07-16). The third manifest
 * kind temper ships, and the first whose entries are scalars.
 */
export const installedPlugin: KindDefinition<InstalledPlugin> = kind<InstalledPlugin>({
  name: "installed-plugin",
  locus: { kind: "at", root: ".claude", glob: SETTINGS_MANIFEST },
  unitShape: "file",
  registration: [{ via: "enablement", field: "enabled" }],
  shape: "fields",
  collectionAddress: { keyPath: "enabledPlugins.*", entryShape: "scalar(enabled)" },
  // The marketplace half of the `<plugin>@<marketplace>` key is a declared edge to the
  // `known-marketplace` member it names. The half is not an authored field
  // — the engine splits it off the composite key at read (`src/kind.rs`, the read-time fold
  // that surfaces it under `marketplace`) — so the edge resolves on the reference graph like
  // any other, and an enablement naming a marketplace no registration declares dangles.
  edgeFields: [{ field: "marketplace", to: [knownMarketplace] }],
});

/**
 * The default contract for `installed-plugin` — **deliberately empty**. The format
 * documents almost no contract, so it earns an almost-empty default: the honest encoding,
 * not a gap.
 *
 * A charset clause on the `<plugin>@<marketplace>` key has nothing decidable to range
 * over: the key is the member's identity, and the two sources that describe it do not
 * settle a charset — the plugins-reference documents the identity as
 * `formatter@my-marketplace` and schemastore's `claude-code-settings.json` constrains its
 * `enabledPlugins` keys with no `propertyNames` pattern at all (both retrieved
 * 2026-07-16), so a clause against either spelling would forge findings on valid harnesses.
 * The marketplace half of the key is not un-typed, though: it is a declared edge to the
 * `known-marketplace` member it names, resolved on the reference graph rather than by a
 * contract clause — an enablement naming a marketplace no registration declares is a
 * dangling-edge finding, never a convention.
 *
 * `enabled` needs no `required` clause: the type already holds it, and a member that
 * omits it projects the `true` Claude Code itself writes.
 */
export const installedPluginDefaultContract: readonly Clause[] = [];


/**
 * A Claude Code plugin manifest — `.claude-plugin/plugin.json`, the pack's identity and
 * the metadata a marketplace lists it by. The manifest itself is optional (Claude Code
 * auto-discovers components in their default locations and derives the name from the
 * directory); once written, `name` is the only field it must carry
 * (code.claude.com/docs/en/plugins-reference, retrieved 2026-07-16).
 *
 * Every other field is optional and typed. The component path fields do not describe the
 * plugin — they *relocate* its components, adding to or replacing the default scan, so a
 * wrong type on one is a load error rather than bad metadata (same source).
 */
export interface PluginManifest {
  /**
   * The pack's unique identifier — kebab-case, no spaces — and the namespace its
   * components surface under (`plugin-dev:agent-creator`). When a marketplace entry lists
   * the plugin under a different name, the marketplace entry's name is what `enabledPlugins`
   * keys and `/plugin` shows.
   */
  readonly name: string;
  /** JSON Schema URL for editor autocomplete; Claude Code ignores it at load time. */
  readonly $schema?: string;
  /**
   * Human-readable name for the `/plugin` picker, falling back to `name`. May carry spaces
   * and any casing; never used for namespacing or lookup. Requires Claude Code v2.1.143+.
   */
  readonly displayName?: string;
  /**
   * Semantic version. Setting it pins the plugin to that string, so users see an update
   * only when it is bumped; omitting it falls back to the git commit SHA, making every
   * commit a new version. Set in both places, `plugin.json` wins over the marketplace entry.
   */
  readonly version?: string;
  /** Brief explanation of the plugin's purpose. */
  readonly description?: string;
  readonly author?: Readonly<{ name?: string; email?: string; url?: string }>;
  /** Documentation URL. */
  readonly homepage?: string;
  /** Source code URL. */
  readonly repository?: string;
  /** License identifier (`MIT`, `Apache-2.0`). */
  readonly license?: string;
  /** Discovery tags. */
  readonly keywords?: readonly string[];
  /** Free-form data of your own; Claude Code does not read it. */
  readonly metadata?: Readonly<Record<string, unknown>>;
  /** Anthropic directory listing fields; Claude Code does not read them. */
  readonly icon?: string;
  readonly documentationUrl?: string;
  readonly supportUrl?: string;
  readonly privacyPolicyUrl?: string;
  readonly termsOfServiceUrl?: string;
  /**
   * Supported Claude Code versions, a semver range under `claude-code`. Requires v2.1.323+;
   * v2.0.15 through v2.1.75 reject a manifest carrying it.
   */
  readonly engines?: Readonly<{ "claude-code"?: string }>;
  /** Hosts the plugin reaches, reported by `claude plugin validate`; allows and blocks nothing. */
  readonly network?: Readonly<{ hosts?: readonly string[] }>;
  /** A `.d.ts` file declaring a mod's `$.state` values and `$` nouns. */
  readonly types?: string;
  /**
   * Whether the plugin starts enabled when the user has not set a state; defaults to
   * `true`. A `enabledPlugins` entry at any settings scope and a dependency requirement
   * each take precedence over it, as does the marketplace entry's own copy of the field.
   * Requires Claude Code v2.1.154+.
   */
  readonly defaultEnabled?: boolean;
  /** Custom skill directories holding `<name>/SKILL.md`; adds to the default `skills/` scan. */
  readonly skills?: readonly string[] | string;
  /** Custom flat `.md` skill files or directories; replaces the default `commands/` scan. */
  readonly commands?: readonly string[] | string;
  /** Custom agent files; replaces the default `agents/` scan. */
  readonly agents?: readonly string[] | string;
  /** Hook config paths, or the hook config inline. */
  readonly hooks?: readonly string[] | string | Readonly<Record<string, unknown>>;
  /** MCP config paths, or the server config inline. */
  readonly mcpServers?: readonly string[] | string | Readonly<Record<string, unknown>>;
  /** Custom output style files/directories; replaces the default `output-styles/` scan. */
  readonly outputStyles?: readonly string[] | string;
  /** Language Server Protocol configs powering code intelligence. */
  readonly lspServers?: readonly string[] | string | Readonly<Record<string, unknown>>;
  /** Workflow `.js` files or directories; replaces the default `workflows/` scan. */
  readonly workflows?: readonly string[] | string;
  /**
   * The components whose manifest schema may still change between releases. Declaring
   * `themes`/`monitors` at the top level instead still works today, but `claude plugin
   * validate` warns and a future release will require them here.
   */
  readonly experimental?: Readonly<{
    themes?: readonly string[] | string;
    monitors?: readonly string[] | string;
    /** The eval-case directory when it is not the default `evals/`. */
    evals?: readonly string[] | string;
  }>;
  /** User-configurable values Claude Code prompts for when the plugin is enabled. */
  readonly userConfig?: Readonly<Record<string, unknown>>;
  /** Channel declarations for message injection. */
  readonly channels?: readonly unknown[];
  /** Other plugins this one requires, optionally with semver constraints. */
  readonly dependencies?: readonly (string | Readonly<{ name: string; version?: string }>)[];
}

/**
 * `plugin-manifest` — `.claude-plugin/plugin.json`, a whole-file JSON document (never
 * frontmatter) whose top-level keys are its fields; identity is read from `name`, the
 * named-field mode, because the file's stem is `plugin` for every manifest ever written.
 * It owns its file, so it carries no collection address, and it is channel-less: a
 * manifest carries distribution metadata rather than session content, so it reaches the
 * model on no channel of its own — what it reaches is the installer
 * (code.claude.com/docs/en/plugins-reference, retrieved 2026-07-16). The locus is the
 * documented one: "Save the manifest at `.claude-plugin/plugin.json` under the plugin
 * root" (code.claude.com/docs/en/plugins-reference, "Manifest file", retrieved 2026-11-24).
 */
export const pluginManifest: KindDefinition<PluginManifest> = kind<PluginManifest>({
  name: "plugin-manifest",
  locus: { kind: "at", root: ".claude-plugin", glob: "plugin.json" },
  format: "json-document",
  unitShape: "named-field",
  registration: [],
  identityField: "name",
  guidance:
    "leave `version` unset while iterating, so the commit SHA drives updates and users are not stranded on a stale pin; set it once the plugin has a release cycle, and bump it every time — pushing commits without bumping is a no-op. Reach for `defaultEnabled: false` when the plugin costs money or scope on load.",
});

/**
 * The default contract for `plugin-manifest` — the documented profile of `claude plugin
 * validate --strict`, which is the portable bar: Claude Code's own runtime is deliberately
 * forgiving of unrecognized fields, `--strict` is the CI bar that catches them, and where
 * the two diverge each clause's guidance says so (all facts
 * code.claude.com/docs/en/plugins-reference, retrieved 2026-07-16).
 *
 * The whole profile ships: every documented rule the vocabulary can decide is a clause
 * below, and nothing decidable is held.
 *
 * **Unrecognized top-level fields** — the substance of `--strict` — are the `closedKeys()`
 * clause at the end, over the `required`/`optional` rows above it: Claude Code ignores a
 * key it does not recognize so a manifest doubling as a `package.json` still loads, and
 * `claude plugin validate` warns rather than fails, but `--strict` turns those warnings
 * into the CI errors this contract is the profile of. The declared key set is the union of
 * the two documented sources — the reference's own field tables and the published schema
 * — because a key *either* one recognizes is a key no clause may indict.
 *
 * The component-path fields are gated below rather than held: `type` declares a *set* of
 * lattice kinds, so a field documented `string|array` is checked as the union it is. Each
 * clause declares the widest union its documentation states — a narrower set would reject
 * a documented form, which is a false positive no clause may produce, and the strictest
 * *documented* profile of a union-typed field is the union.
 *
 * Deliberately absent as undecidable: whether the `description` reads well, whether
 * `keywords` aid discovery, whether `name` names the pack aptly.
 */
export const pluginManifestDefaultContract: readonly Clause[] = [
  clause(required("name"), {
    severity: "required",
    guidance:
      "A manifest declares a `name` — the pack's identity and the namespace its components surface under (`plugin-dev:agent-creator`). Omitting the manifest entirely is supported and Claude Code then derives the name from the directory; a manifest that exists and has no `name` is the one case the loader rejects outright: `name: Invalid input: expected string, received undefined`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#name (retrieved 2026-11-26)",
  }),
  clause(minLen("name", 1), {
    severity: "required",
    guidance:
      "A present-but-empty name cannot namespace a component or key an install. Drop the field to let Claude Code derive the name from the directory, or give it a real one.",
    cite: "https://code.claude.com/docs/en/plugins-reference#name (retrieved 2026-11-26)",
  }),
  clause(allowedChars("name", { ranges: ["a-z", "0-9"], chars: "-" }), {
    severity: "required",
    guidance:
      "Kebab-case, no spaces — lowercase letters, digits, and hyphens. The name is a namespace prefix and an install key, so a space or a capital makes it unquotable in the places it is typed. Use `displayName` for the human-readable label: it may carry spaces and any casing, and is never used for lookup.",
    cite: "https://code.claude.com/docs/en/plugins-reference#name (retrieved 2026-11-26)",
  }),
  clause(forbiddenKeys(["themes", "monitors"]), {
    severity: "required",
    guidance:
      "`themes` and `monitors` are experimental components and belong under the `experimental` key. Declaring them at the top level still loads today and `claude plugin validate` only warns — but `--strict` fails it, and a future release will require `experimental.*`, so a top-level spelling is a migration already scheduled against you.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(type("keywords", ["list"]), {
    severity: "required",
    guidance:
      "`keywords` is an array of discovery tags, and a bare string is not a shorter spelling of a one-tag list: a type mismatch fails `claude plugin validate` outright, not merely under `--strict`, and Claude Code reports the same problem when it loads the plugin. Write `[\"deployment\"]` for a single tag.",
    cite: "https://code.claude.com/docs/en/plugins-reference#validate-the-manifest (retrieved 2026-11-26)",
  }),
  clause(type("skills", ["string", "list"]), {
    severity: "required",
    guidance:
      "`skills` names custom skill directories — each holding a `<name>/SKILL.md` — as one `\"./custom/skills/\"` path or a list of them; `\".\"` names the plugin root. Unlike its neighbours it *adds* to the default `skills/` scan rather than replacing it, so listing `\"./skills/\"` alongside your extra path is redundant, not required.",
    cite: "https://code.claude.com/docs/en/plugins-reference#component-path-forms (retrieved 2026-11-26)",
  }),
  clause(type("commands", ["string", "list", "map"]), {
    severity: "required",
    guidance:
      "`commands` names flat `.md` skill files or directories, as one path, a list of them, or an object keyed by command name (each entry setting exactly one of `source` or inline `content`). Setting it *replaces* the default `commands/` scan — to keep the default and add to it, list it explicitly: `[\"./commands/\", \"./extras/\"]`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#component-path-forms (retrieved 2026-11-26)",
  }),
  clause(type("agents", ["string", "list"]), {
    severity: "required",
    guidance:
      "`agents` names custom agent `.md` files as one path or a list of them — directories are not accepted — and *replaces* the default `agents/` scan — a manifest that sets it and expects `agents/` to still be read ships a plugin missing every agent in that folder. Claude Code v2.1.140 and later warns about the ignored folder in `claude plugin list`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#component-path-forms (retrieved 2026-11-26)",
  }),
  clause(type("hooks", ["string", "list", "map"]), {
    severity: "required",
    guidance:
      "`hooks` is a path to a hook config JSON file, the config inline as an object keyed by event name, or a list of either; it loads together with `hooks/hooks.json`. The inline object is the whole `hooks.json` body, not a fragment of it — the same shape `hooks/hooks.json` carries.",
    cite: "https://code.claude.com/docs/en/plugins-reference#component-path-forms (retrieved 2026-11-26)",
  }),
  clause(type("mcpServers", ["string", "list", "map"]), {
    severity: "required",
    guidance:
      "`mcpServers` is a path to an MCP config JSON file or an `.mcpb`/`.dxt` bundle, the config inline as an object keyed by server name — the same shape `.mcp.json` carries — or a list of either. A `channels` entry's `server` must match a key here, so the inline object is the form to reach for when the two are authored together.",
    cite: "https://code.claude.com/docs/en/plugins-reference#component-path-forms (retrieved 2026-11-26)",
  }),
  clause(type("lspServers", ["string", "list", "map"]), {
    severity: "required",
    guidance:
      "`lspServers` is a path to an LSP config JSON file, the config inline as an object keyed by server name — the same shape `.lsp.json` carries — or a list of either. These drive code intelligence (go to definition, find references), so a wrong-typed value costs the capability silently rather than loudly.",
    cite: "https://code.claude.com/docs/en/plugins-reference#component-path-forms (retrieved 2026-11-26)",
  }),
  clause(type("outputStyles", ["string", "list"]), {
    severity: "required",
    guidance:
      "`outputStyles` names output-style files or directories as one path or a list of them. Setting it *replaces* the default `output-styles/` scan — to keep the default and add to it, list it explicitly: `[\"./output-styles/\", \"./styles/\"]`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#component-path-forms (retrieved 2026-11-26)",
  }),
  clause(type("workflows", ["string", "list"]), {
    severity: "required",
    guidance:
      "`workflows` names workflow `.js` files or directories as one path or a list of them. Setting it *replaces* the default `workflows/` scan — to keep the default and add to it, list it explicitly: `[\"./workflows/\", \"./extras/\"]`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#component-path-forms (retrieved 2026-11-26)",
  }),
  clause(type("experimental", ["map"]), {
    severity: "required",
    guidance:
      "`experimental` is an object whose keys are the experimental components — `themes`, `monitors`, `evals` — each carrying its own path form: `{ \"themes\": \"./themes/\" }`, never a bare path or a list.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),

  // Every documented top-level key the manifest recognizes, `name` (required, above)
  // aside — the allow-list `closedKeys()` reads, declared here once and consumed there
  // rather than restated as a second list that could disagree with this one. The clauses
  // above refine some of these keys' values; a refinement never declares its key, so a key
  // absent from this block is one `closedKeys()` indicts.
  clause(optional("$schema"), {
    severity: "required",
    guidance:
      "`$schema` is a JSON Schema URL for editor autocomplete; Claude Code ignores it at load time, so it costs nothing at runtime.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("displayName"), {
    severity: "required",
    guidance:
      "`displayName` is the name the UI shows in place of `name` — it may carry spaces and any casing and is never used for lookup. A marketplace entry's own `displayName` takes precedence over this one.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("version"), {
    severity: "required",
    guidance:
      "`version` is not checked as semver, and setting it pins users to that version until you change it — so bump it with every release, or leave it out.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("description"), {
    severity: "required",
    guidance:
      "`description` is a short explanation of what the plugin provides, shown wherever the plugin is listed.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("author"), {
    severity: "required",
    guidance:
      "`author` is an object: `name` is required, `email` and `url` optional.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("homepage"), {
    severity: "required",
    guidance:
      "`homepage` is the plugin's documentation URL, and it must parse as a URL.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("repository"), {
    severity: "required",
    guidance:
      "`repository` is the source repository URL; Claude Code does not validate it.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("license"), {
    severity: "required",
    guidance:
      "`license` is an SPDX identifier such as `MIT`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("keywords"), {
    severity: "required",
    guidance:
      "`keywords` is an array of discovery tags.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("metadata"), {
    severity: "required",
    guidance:
      "`metadata` is a free-form object for your own data, such as catalog or entitlement fields. Claude Code does not read it.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("icon"), {
    severity: "required",
    guidance:
      "`icon` is the plugin's icon in Anthropic's directory listing. Claude Code does not read it, and `claude plugin validate` before v2.1.281 reports it as unknown, so a `--strict` run on those versions fails.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("documentationUrl"), {
    severity: "required",
    guidance:
      "`documentationUrl` is the documentation link in Anthropic's directory listing. Claude Code does not read it, and `claude plugin validate` before v2.1.281 reports it as unknown, so a `--strict` run on those versions fails.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("supportUrl"), {
    severity: "required",
    guidance:
      "`supportUrl` is the support link in Anthropic's directory listing. Claude Code does not read it, and `claude plugin validate` before v2.1.281 reports it as unknown, so a `--strict` run on those versions fails.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("privacyPolicyUrl"), {
    severity: "required",
    guidance:
      "`privacyPolicyUrl` is the privacy policy link in Anthropic's directory listing. Claude Code does not read it, and `claude plugin validate` before v2.1.281 reports it as unknown, so a `--strict` run on those versions fails.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("termsOfServiceUrl"), {
    severity: "required",
    guidance:
      "`termsOfServiceUrl` is the terms of service link in Anthropic's directory listing. Claude Code does not read it, and `claude plugin validate` before v2.1.281 reports it as unknown, so a `--strict` run on those versions fails.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("engines"), {
    severity: "required",
    guidance:
      "`engines` declares the Claude Code versions the plugin works on, as a semver range under `claude-code` (`{ \"claude-code\": \">=2.1.400\" }`); it needs v2.1.323 or later. Versions v2.0.15 through v2.1.75 reject a manifest carrying it with `Unrecognized key`, so omit it to keep those working.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("network"), {
    severity: "required",
    guidance:
      "`network` lists the hosts the plugin reaches (`{ \"hosts\": [\"api.example.com\"] }`, in `sandbox.network.allowedDomains` syntax) for `claude plugin validate` to report; it allows and blocks nothing. Requires v2.1.328 or later.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("types"), {
    severity: "required",
    guidance:
      "`types` is a path to a `.d.ts` file declaring a mod's `$.state` values and `$` nouns.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("defaultEnabled"), {
    severity: "required",
    guidance:
      "`defaultEnabled` (a boolean, default `true`) sets whether the plugin starts enabled when the user has no `enabledPlugins` entry for it. Once that entry is written, later changes to this field no longer reach that user.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("skills"), {
    severity: "required",
    guidance:
      "`skills` names extra directories scanned for `<name>/SKILL.md` skills. It adds to the default `skills/` scan rather than replacing it.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("commands"), {
    severity: "required",
    guidance:
      "`commands` names flat `.md` files or directories, or maps command names to entries. Setting it replaces the default `commands/` scan; list `./commands/` explicitly to keep it.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("agents"), {
    severity: "required",
    guidance:
      "`agents` names agent `.md` files; directories are not accepted. Setting it replaces the default `agents/` scan; list `./agents/` explicitly to keep it.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("hooks"), {
    severity: "required",
    guidance:
      "`hooks` is a hook config `.json` path, an inline hooks object, or a list of either. It merges with `hooks/hooks.json` rather than replacing it.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("mcpServers"), {
    severity: "required",
    guidance:
      "`mcpServers` is an MCP config path or `.mcpb`/`.dxt` bundle, an inline server map, or a list of either. It merges with `.mcp.json`, and a server name declared later replaces an earlier one.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("outputStyles"), {
    severity: "required",
    guidance:
      "`outputStyles` names output-style files or directories. Setting it replaces the default `output-styles/` scan; list `./output-styles/` explicitly to keep it.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("lspServers"), {
    severity: "required",
    guidance:
      "`lspServers` is an LSP config `.json` path, an inline server map, or a list of either. It merges with `.lsp.json`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("workflows"), {
    severity: "required",
    guidance:
      "`workflows` names workflow `.js` files or directories. Setting it replaces the default `workflows/` scan; list `./workflows/` explicitly to keep it.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("experimental"), {
    severity: "required",
    guidance:
      "`experimental` is the container for components whose manifest shape may still change: `themes`, `monitors`, and `evals` (the eval-case directory when it is not the default `evals/`). Declare `themes` and `monitors` under it, not at the top level.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("userConfig"), {
    severity: "required",
    guidance:
      "`userConfig` declares the values Claude Code prompts for when the plugin is enabled. Each option carries a `type`, `title` and `description`. A `sensitive` option's value goes to the secure credential store rather than to settings.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("channels"), {
    severity: "required",
    guidance:
      "`channels` lists the message channels the plugin provides. Each entry's `server` must be the key of one of the plugin's `mcpServers`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("dependencies"), {
    severity: "required",
    guidance:
      "`dependencies` lists plugins that must be enabled for this one to work, each as `\"name\"`, `\"name@marketplace\"`, or a `{ name, marketplace, version }` object.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  // Recognized at the top level, and separately denied there by the `forbiddenKeys` clause
  // above: the migration is where they are declared, not whether the key is known. Leaving
  // them out of the allow-list would have `closedKeys()` call them unrecognized — false of
  // the format, and a second finding for one mistake.
  clause(optional("themes"), {
    severity: "required",
    guidance:
      "`themes` is recognized here only so the `forbidden-keys` clause can name the move: theme files belong under `experimental.themes`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  clause(optional("monitors"), {
    severity: "required",
    guidance:
      "`monitors` is recognized here only so the `forbidden-keys` clause can name the move: monitors belong under `experimental.monitors`.",
    cite: "https://code.claude.com/docs/en/plugins-reference#fields (retrieved 2026-11-26)",
  }),
  // The published schema's own property, absent from the reference's field tables. The
  // allow-list spans both sources: this contract already treats the schema as documentation
  // (the `commands` object form is cited to it), so indicting a key it declares would be a
  // false positive.
  clause(optional("settings"), {
    severity: "required",
    guidance:
      "`settings` is a property of the published manifest schema, though the reference's field tables omit it. It is admitted here so a schema-valid manifest never draws a `closed-keys` finding.",
    cite: "https://json.schemastore.org/claude-code-plugin-manifest.json (retrieved 2026-07-16)",
  }),

  clause(closedKeys(), {
    severity: "required",
    guidance:
      "This key is not one the manifest format documents. Claude Code ignores an unrecognized top-level field, so the plugin still loads — that is deliberate, and it is what lets one `plugin.json` double as a VS Code or Cursor extension manifest, an npm `package.json`, or an MCPB/DXT bundle manifest. `claude plugin validate` reports it as a warning; `--strict` fails it, which is the CI bar this contract holds, so the usual cause is a typo or a field left over from another tool. If the key is deliberate foreign metadata, this clause is the one to drop from your adopted contract.",
    cite: "https://code.claude.com/docs/en/plugins-reference#unrecognized-fields (retrieved 2026-07-17)",
  }),
];

/**
 * Where a marketplace fetches one listed plugin from — the documented `source` union
 * (code.claude.com/docs/en/plugin-marketplaces, "Plugin sources", retrieved 2026-07-16).
 *
 * A relative-path string is the local form: it must start with `./` and resolves against
 * the *marketplace root* — the directory containing `.claude-plugin/` — never against
 * `.claude-plugin/` itself. The object forms carry a `source` discriminator naming the
 * fetch mechanism.
 *
 * On the three git-based forms (`github`, `url`, `git-subdir`), `ref` names a branch or
 * tag and `sha` an exact commit; when both are set the `sha` is the effective pin.
 */
export type MarketplaceSource =
  | string
  | Readonly<{ source: "github"; repo: string; ref?: string; sha?: string }>
  | Readonly<{ source: "url"; url: string; ref?: string; sha?: string }>
  | Readonly<{ source: "git-subdir"; url: string; path: string; ref?: string; sha?: string }>
  | Readonly<{ source: "npm"; package: string; version?: string; registry?: string }>;

/**
 * One entry in a marketplace's `plugins` array: `name` and `source` are required, and
 * every field of the plugin manifest schema may be restated here alongside the
 * marketplace-specific `source`, `category`, `tags`, `strict`, and `relevance`
 * (code.claude.com/docs/en/plugin-marketplaces, "Plugin entries", retrieved 2026-07-16).
 */
export interface MarketplacePlugin extends Omit<PluginManifest, "name"> {
  /** The public-facing plugin identifier users type: `/plugin install <name>@<market>`. */
  readonly name: string;
  /** Where to fetch this plugin from. */
  readonly source: MarketplaceSource;
  /** Category for organization in the picker. */
  readonly category?: string;
  /** Tags for searchability. */
  readonly tags?: readonly string[];
  /**
   * Whether `plugin.json` is the authority for component definitions (default `true`).
   */
  readonly strict?: boolean;
  /**
   * Signals telling Claude Code when to suggest this plugin. Takes effect only for
   * marketplaces an administrator allowlists in managed settings. Requires v2.1.152+.
   */
  readonly relevance?: Readonly<Record<string, unknown>>;
}

/**
 * `.claude-plugin/marketplace.json` — the distribution catalog
 * (code.claude.com/docs/en/plugin-marketplaces, "Marketplace schema", retrieved
 * 2026-07-16).
 */
export interface Marketplace {
  /**
   * The marketplace identifier (kebab-case, no spaces), public-facing: users see it when
   * installing (`/plugin install my-tool@your-marketplace`). Each user registers only one
   * marketplace per name — adding a second under the same name replaces the first — and
   * the name is checked against a reserved deny list.
   */
  readonly name: string;
  /** The maintainer: `name` required, `email` optional. */
  readonly owner: Readonly<{ name: string; email?: string }>;
  /** The catalog itself — every plugin this marketplace distributes. */
  readonly plugins: readonly MarketplacePlugin[];
  /** JSON Schema URL for editor autocomplete. Claude Code ignores it at load time. */
  readonly $schema?: string;
  /** Brief marketplace description. */
  readonly description?: string;
  /** Marketplace manifest version. */
  readonly version?: string;
  /**
   * `pluginRoot` is a base directory prepended to relative plugin source paths, so
   * `"source": "formatter"` resolves under it. `description`/`version` are also accepted
   * here for backward compatibility.
   */
  readonly metadata?: Readonly<{ pluginRoot?: string; description?: string; version?: string }>;
  /**
   * Other marketplaces whose plugins this marketplace's plugins may depend on. A
   * dependency on a marketplace absent from this list is blocked at install.
   */
  readonly allowCrossMarketplaceDependenciesOn?: readonly string[];
  /**
   * Map from a former plugin `name` to its current name, or to `null` if it was removed —
   * how existing users migrate across a rename. Requires Claude Code v2.1.193 or later.
   */
  readonly renames?: Readonly<Record<string, string | null>>;
}

/**
 * `marketplace` — `.claude-plugin/marketplace.json`, a whole-file JSON document whose
 * top-level keys are its fields; identity from `name`, the named-field mode, because the
 * stem is `marketplace` for every catalog ever written. Like its `plugin-manifest`
 * sibling it owns its file (no collection address) and is channel-less: a catalog is read
 * by the installer, never surfaced to the model
 * (code.claude.com/docs/en/plugin-marketplaces, retrieved 2026-07-16). The locus is the
 * documented one: a marketplace is "a directory or repository with a
 * `.claude-plugin/marketplace.json` file" (code.claude.com/docs/en/plugin-marketplaces,
 * "Create a marketplace", retrieved 2026-11-24).
 */
export const marketplace: KindDefinition<Marketplace> = kind<Marketplace>({
  name: "marketplace",
  locus: { kind: "at", root: ".claude-plugin", glob: "marketplace.json" },
  format: "json-document",
  unitShape: "named-field",
  registration: [],
  identityField: "name",
  guidance:
    "a relative-path `source` resolves against a *local copy* of the marketplace, so it silently fails to resolve for users who added the marketplace by direct URL to `marketplace.json` — only that one file is downloaded. Reach for `github`, `url`, or `npm` when the catalog is distributed by URL. Where a git source pins both `ref` and `sha`, the `sha` is the effective pin. A marketplace entry's `defaultEnabled` beats the same field in the plugin's own `plugin.json`, while `version` runs the other way — `plugin.json` wins.",
});

/**
 * The reserved marketplace names — reserved for official Anthropic use and refused to a
 * third-party marketplace, re-read from the docs at encode time rather than trusted from
 * memory (code.claude.com/docs/en/plugin-marketplaces, "Marketplace schema", retrieved
 * 2026-07-16). The list grows: before v2.1.205 `first-party-plugins` and `healthcare`
 * were not reserved, so the update ritual is to walk this array against the page, never
 * to re-derive it.
 */
const RESERVED_MARKETPLACE_NAMES: readonly string[] = [
  "claude-code-marketplace",
  "claude-code-plugins",
  "claude-plugins-official",
  "claude-plugins-community",
  "claude-community",
  "anthropic-marketplace",
  "anthropic-plugins",
  "agent-skills",
  "anthropic-agent-skills",
  "knowledge-work-plugins",
  "life-sciences",
  "claude-for-legal",
  "claude-for-financial-services",
  "financial-services-plugins",
  "first-party-plugins",
  "healthcare",
];

/**
 * The default contract for `marketplace` — the strictest documented profile of the catalog
 * format (all facts code.claude.com/docs/en/plugin-marketplaces, retrieved 2026-07-16).
 *
 * The reserved-names clause is the load-bearing one, and it gates a *loud* failure: Claude
 * Code re-checks reserved names on every load, not only on `/plugin marketplace add`, so a
 * catalog published under a name that later becomes reserved stops loading for every user
 * who already added it. That is the one clause here worth more than a lint.
 *
 * The `source` union's per-form required fields gate as `when` clauses at
 * `plugins[*].source`: the string form needs `leading-dot-slash` shape, and each object
 * form (`github`, `url`, `git-subdir`, `npm`) needs its own required fields.
 *
 * Deliberately absent as undecidable, and never a clause (`specs/intent.md`, invariant 2):
 * the docs *also* block names that "impersonate official marketplaces" (`official-claude-plugins`,
 * `anthropic-plugins-v2` are the page's own examples). Impersonation is semantic judgment —
 * there is no predicate that decides it, and a clause that guessed would fire on true
 * negatives. The enumerated deny list is the decidable subset; the impersonation rule rides
 * as guidance below.
 */
export const marketplaceDefaultContract: readonly Clause[] = [
  clause(required("name"), {
    severity: "required",
    guidance:
      "A marketplace declares a `name` — the identity users type when installing from it (`/plugin install my-tool@your-marketplace`) and the key each user registers it under. There is no directory fallback the way `plugin.json` has one.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#required-fields (retrieved 2026-07-16)",
  }),
  clause(minLen("name", 1), {
    severity: "required",
    guidance:
      "A present-but-empty name cannot key an install or qualify a plugin reference. Give it a real one.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#required-fields (retrieved 2026-07-16)",
  }),
  clause(allowedChars("name", { ranges: ["a-z", "0-9"], chars: "-" }), {
    severity: "required",
    guidance:
      "Kebab-case, no spaces — lowercase letters, digits, and hyphens. The name is typed after an `@` to qualify every plugin installed from the marketplace, so a space or a capital makes it unquotable exactly where users type it.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#required-fields (retrieved 2026-07-16)",
  }),
  clause(deny("name", RESERVED_MARKETPLACE_NAMES), {
    severity: "required",
    guidance:
      "This name is reserved for official Anthropic use and a third-party marketplace cannot load under it. Claude Code re-checks the reserved list on every load, not only when the marketplace is added — so publishing under one of these names strands every user who already added you: the marketplace stops loading and reports that it is registered from an untrusted source, and they must remove and re-add it. The list also grows (before v2.1.205, `first-party-plugins` and `healthcare` were not on it). Names that merely *impersonate* an official marketplace — `official-claude-plugins`, `anthropic-plugins-v2` — are blocked too, but impersonation is a judgment no clause can decide: this clause holds the enumerated list, and steering clear of the lookalikes is yours.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#required-fields (retrieved 2026-07-16)",
  }),
  clause(required("owner"), {
    severity: "required",
    guidance:
      "A marketplace names its maintainer. This clause decides the `owner` object's presence; the clause below decides that its `name` is filled.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#owner-fields (retrieved 2026-07-17)",
  }),
  clause(required("owner.name"), {
    severity: "required",
    guidance:
      "`owner.name` is the maintainer or team behind the catalog, and it is required — an `owner` object carrying only `email` does not satisfy the schema. `owner.email` beside it is optional.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#owner-fields (retrieved 2026-07-17)",
  }),
  clause(required("plugins"), {
    severity: "required",
    guidance:
      "The `plugins` array is the catalog — a marketplace without it lists nothing. An empty array is a valid, if empty, catalog.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#required-fields (retrieved 2026-07-17)",
  }),
  clause(required("plugins[*].name"), {
    severity: "required",
    guidance:
      "Every catalog entry declares a `name` — the plugin identifier users type when installing (`/plugin install my-plugin@marketplace`), kebab-case and without spaces. An entry with no name cannot be installed, and this clause names the entry that omitted it by its own index.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-entries (retrieved 2026-07-17)",
  }),
  clause(required("plugins[*].source"), {
    severity: "required",
    guidance:
      "Every catalog entry declares a `source` — where the plugin is fetched from. A listed plugin with no source resolves to nothing. Note that a relative-path source resolves against a *local copy* of the marketplace, so it fails to resolve for users who added the marketplace by direct URL to `marketplace.json`.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-entries (retrieved 2026-07-17)",
  }),
  when(type("plugins[*].source", ["string"]), [
    clause(shape("plugins[*].source", "leading-dot-slash"), {
      severity: "required",
      guidance:
        "A relative-path source must start with `./` to resolve correctly against the marketplace root. A path without `./` is treated as a URL or package name, which is not the intent for local files.",
      cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
    }),
  ], {
    severity: "required",
    guidance:
      "Where a catalog entry's `source` is a string, it is a relative path, resolved from the marketplace root — so the body below holds it to the path form.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
  }),
  when(enumOf("plugins[*].source.source", ["github"]), [
    clause(required("source.repo"), {
      severity: "required",
      guidance:
        "A `github` source entry must specify the `repo` field — the repository in `owner/repo` format — so the plugin can be fetched from GitHub.",
      cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
    }),
  ], {
    severity: "required",
    guidance:
      "Where a catalog entry's source object is a `github` source, the body below holds the field that source type requires: the `owner/repo` repository.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
  }),
  when(enumOf("plugins[*].source.source", ["url"]), [
    clause(required("source.url"), {
      severity: "required",
      guidance:
        "A `url` source entry must specify the `url` field — the HTTPS URL to a git repository — so the plugin can be cloned from that location.",
      cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
    }),
  ], {
    severity: "required",
    guidance:
      "Where a catalog entry's source object is a `url` source, the body below holds the field that source type requires: the git URL to clone.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
  }),
  when(enumOf("plugins[*].source.source", ["git-subdir"]), [
    clause(required("source.url"), {
      severity: "required",
      guidance:
        "A `git-subdir` source entry must specify the `url` field — the HTTPS URL to the git repository containing the plugin.",
      cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
    }),
    clause(required("source.path"), {
      severity: "required",
      guidance:
        "A `git-subdir` source entry must specify the `path` field — the path within the repository to the plugin's root directory.",
      cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
    }),
  ], {
    severity: "required",
    guidance:
      "Where a catalog entry's source object is a `git-subdir` source, the body below holds the fields that source type requires: the repository URL and the subdirectory holding the plugin.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
  }),
  when(enumOf("plugins[*].source.source", ["npm"]), [
    clause(required("source.package"), {
      severity: "required",
      guidance:
        "An `npm` source entry must specify the `package` field — the npm package name (e.g., `@scope/package`) — so the plugin can be installed from the npm registry.",
      cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
    }),
  ], {
    severity: "required",
    guidance:
      "Where a catalog entry's source object is an `npm` source, the body below holds the field that source type requires: the package name.",
    cite: "https://code.claude.com/docs/en/plugin-marketplaces#plugin-sources (retrieved 2026-07-16)",
  }),
];

/**
 * A Claude Code local settings overlay — `.claude/settings.local.json`, the machine's own
 * per-project settings at the **local** scope: personal overrides not checked in. Claude
 * Code gitignores the file when it creates it, and one written by hand belongs in
 * `.gitignore` too (code.claude.com/docs/en/settings, "Settings files", retrieved
 * 2026-07-16).
 *
 * Only the documented top-level keys a local overlay commonly carries are typed here; the
 * settings schema is large and version-evolving, and every key not named below survives as
 * opaque residue named as such — the partial-governance posture. This is
 * *fields*, not members: a hook registered under `hooks` or a plugin enablement under
 * `enabledPlugins` here stays part of that field's opaque value, never a modeled `hook`/
 * `installed-plugin` member of its own (those kinds read the committed `settings.json`,
 * not this uncommitted overlay).
 */
export interface SettingsLocal {
  /** JSON Schema URL for editor autocomplete; Claude Code ignores it at load time. */
  readonly $schema?: string;
  /** Tool-permission rules: `{ allow, ask, deny }`, each an array of rule strings. */
  readonly permissions?: Readonly<Record<string, unknown>>;
  /** Environment variables applied to every session, a map of string to string. */
  readonly env?: Readonly<Record<string, string>>;
  /** Event hook handlers, keyed by lifecycle event — the hooks-configuration object. */
  readonly hooks?: Readonly<Record<string, unknown>>;
  /** The model this project runs as. */
  readonly model?: string;
  /** Whether project MCP servers from `.mcp.json` are auto-approved. */
  readonly enableAllProjectMcpServers?: boolean;
  /** MCP servers from `.mcp.json` to approve. */
  readonly enabledMcpjsonServers?: readonly string[];
  /** MCP servers from `.mcp.json` to reject. */
  readonly disabledMcpjsonServers?: readonly string[];
  /** Whether to add a Claude co-author trailer to git commits. */
  readonly includeCoAuthoredBy?: boolean;
  /** The {@link outputStyle} member, or built-in style, this file selects — by its exact, case-sensitive name; an edge ({@link BUILTIN_OUTPUT_STYLES}). */
  readonly outputStyle?: string;
  /** Whether to enable auto-memory for this project (code.claude.com/docs/en/memory, retrieved 2026-07-26). */
  readonly autoMemoryEnabled?: boolean;
  /** Absolute or `~/`-prefixed path for auto-memory storage, honored at any settings scope (code.claude.com/docs/en/memory, retrieved 2026-07-26). */
  readonly autoMemoryDirectory?: string;
  /**
   * The opaque residue — every documented-but-untyped top-level key this overlay carries,
   * projected flat and key-sorted after the typed fields above. The settings schema is
   * large and version-evolving, so the unschematized remainder stays opaque and
   * *named*: this bag is the name. The two halves partition the file's key space, which
   * the bag's type holds: a key typed above belongs above and is unspellable here
   * (code.claude.com/docs/en/settings, retrieved 2026-07-16).
   */
  readonly residue?: Residue<SettingsLocal>;
}

/**
 * `settings-local` — `.claude/settings.local.json`, a whole-file JSON document at the
 * **local** commitment class: read in place at check and gated, never an `emit` input or
 * target, its rows derived at read time and no row of it ever landing in the lock. Its
 * top-level keys are its fields; identity is the fixed singleton stem `settings.local` (the
 * `file` unit shape — every machine's overlay is the one file at this path, so no declared
 * key names it). The keys it does not type ride {@link SettingsLocal.residue}, the opaque
 * channel partial governance needs. Channel-less: machine configuration read by the
 * harness, never surfaced to the model (code.claude.com/docs/en/settings, retrieved
 * 2026-07-16). The locus is the "Project local" row,
 * `.claude/settings.local.json`, which "Claude Code keeps … out of git"
 * (code.claude.com/docs/en/settings, "Settings files and who they affect", retrieved 2026-11-24).
 */
export const settingsLocal: KindDefinition<SettingsLocal> = kind<SettingsLocal>({
  name: "settings-local",
  locus: { kind: "at", root: ".claude", glob: "settings.local.json", commitment: "local" },
  format: "json-document",
  unitShape: "file",
  registration: [],
  edgeFields: [OUTPUT_STYLE_EDGE],
});

/**
 * The default contract for `settings-local` — deliberately near-empty. The settings format
 * documents a large, version-evolving key set (many keys managed-scope-only, most of them
 * scalar preferences), so a `closedKeys()` allow-list would strand every valid local
 * overlay the moment upstream adds a key: the residue is *opaque*, not indicted.
 * What stays decidable is the shape of the few structural container keys a local overlay
 * carries — `permissions`, `env`, and `hooks` are each a documented JSON *object*, and a
 * value that is not one cannot be applied — so each is gated as a `map` and everything else
 * rides opaque. (All facts code.claude.com/docs/en/settings, retrieved 2026-07-16.)
 *
 * Deliberately absent as undecidable: whether a permission rule reads correctly, whether an
 * env var is one this machine needs, whether the chosen `model` exists — semantic judgment,
 * never a gate clause.
 */
export const settingsLocalDefaultContract: readonly Clause[] = [
  clause(type("permissions", ["map"]), {
    severity: "required",
    guidance:
      "`permissions` is the tool-permission object — `{ allow, ask, deny }`, each an array of rule strings. A value that is not an object carries no rules Claude Code can read, so the permission overlay this file exists to hold silently applies nothing.",
    cite: "https://code.claude.com/docs/en/settings#permission-settings (retrieved 2026-07-16)",
  }),
  clause(type("env", ["map"]), {
    severity: "required",
    guidance:
      "`env` is a map of environment variables — string keys to string values — applied to every session. A non-object value is not a shorter spelling of one variable; it is a shape the loader cannot expand, so none of the variables take effect.",
    cite: "https://code.claude.com/docs/en/settings#available-settings (retrieved 2026-07-16)",
  }),
  clause(type("hooks", ["map"]), {
    severity: "required",
    guidance:
      "`hooks` is the hooks-configuration object, keyed by lifecycle event. A locally-registered hook lives inside this object as opaque residue — it is not modeled as a `hook` member of its own, since that kind reads the committed `settings.json`. A value that is not an object registers no hooks at all.",
    cite: "https://code.claude.com/docs/en/settings#available-settings (retrieved 2026-07-16)",
  }),
];

/**
 * Claude Code's committed project settings — `.claude/settings.json`, the file a team
 * checks in so everyone who clones the repository gets the same permissions, hooks,
 * plugins and environment (code.claude.com/docs/en/settings, "Settings files and who they
 * affect", retrieved 2026-09-22).
 *
 * Only the documented top-level keys a committed team file carries are typed here; the
 * settings schema is large and version-evolving, and every key not named below survives as
 * opaque residue named as such — the partial-governance posture `settings-local` already
 * holds. What is deliberately absent is not residue but *ownership*: `hooks`,
 * `enabledPlugins` and `extraKnownMarketplaces` are the collection addresses of the
 * {@link hook}, {@link installedPlugin} and {@link knownMarketplace} kinds, so a member
 * registers there and this container never types the key. Declaring one here would author
 * the same segment twice.
 */
/**
 * The `statusLine` settings key — the command Claude Code runs to render the status line.
 * Its documented fields, each quoted from the docs' "Manually configure a status line"
 * (code.claude.com/docs/en/statusline, retrieved 2026-11-25), plus temper's own
 * {@link RUNS_FIELD} edge.
 */
export interface StatusLine {
  /** Set to `"command"` — "run this shell command". */
  readonly type: "command";
  /** "a script path or an inline shell command"; it "runs in a shell". */
  readonly command: string;
  /** Extra horizontal spacing, in characters, beside the built-in spacing; defaults to `0`. */
  readonly padding?: number;
  /** Re-runs the command every N seconds beside the event-driven updates; the minimum is `1`. */
  readonly refreshInterval?: number;
  /** Suppresses the built-in `-- INSERT --` text, for a script that renders `vim.mode` itself. */
  readonly hideVimModeIndicator?: boolean;
  /**
   * The {@link tool} the command runs — a `{ file }` tool for a committed script.
   * temper's own edge, never projected: `settings.json` keeps the documented fields alone,
   * and the edge rides the lock from the settings member to the tool. Declared rather than
   * read off `command`, because parsing a command string for its path is mining (intent
   * invariant 1).
   */
  readonly runs?: Member;
}

export interface Settings {
  /** JSON Schema URL for editor autocomplete; Claude Code ignores it at load time. */
  readonly $schema?: string;
  /** Tool-permission rules: `{ allow, ask, deny }`, each an array of rule strings, plus `defaultMode`. */
  readonly permissions?: Readonly<Record<string, unknown>>;
  /** Environment variables applied to every session and its subprocesses, a map of string to string. */
  readonly env?: Readonly<Record<string, string>>;
  /** The model this project runs as. */
  readonly model?: string;
  /** Attribution Claude Code adds to commits and pull requests: `{ commit, pr, sessionUrl }`. */
  readonly attribution?: Readonly<Record<string, unknown>>;
  /**
   * Whether to add a Claude co-author trailer to git commits.
   *
   * @deprecated Claude Code documents `attribution` as this key's replacement
   * (code.claude.com/docs/en/settings-reference#attribution, retrieved 2026-09-22).
   */
  readonly includeCoAuthoredBy?: boolean;
  /** Whether project MCP servers from `.mcp.json` are auto-approved. */
  readonly enableAllProjectMcpServers?: boolean;
  /** MCP servers from `.mcp.json` to approve. */
  readonly enabledMcpjsonServers?: readonly string[];
  /** MCP servers from `.mcp.json` to reject. */
  readonly disabledMcpjsonServers?: readonly string[];
  /** The {@link outputStyle} member, or built-in style, this file selects — by its exact, case-sensitive name; an edge ({@link BUILTIN_OUTPUT_STYLES}). */
  readonly outputStyle?: string;
  /** Whether to enable auto-memory for this project. */
  readonly autoMemoryEnabled?: boolean;
  /** Absolute or `~/`-prefixed path for auto-memory storage, honored at any settings scope. */
  readonly autoMemoryDirectory?: string;
  /** The status line command, and the {@link tool} it runs (code.claude.com/docs/en/statusline, retrieved 2026-11-25). */
  readonly statusLine?: StatusLine;
  /**
   * The opaque residue — every documented-but-untyped top-level key the committed file
   * carries, projected flat and key-sorted after the typed fields above. The settings
   * reference documents several hundred keys and gains more, so the remainder is opaque
   * and *named* rather than indicted; this bag is the name. The two halves partition the
   * file's key space, which the bag's type holds: a key typed above belongs above and is
   * unspellable here. Nor is it an escape hatch for the three collection addresses:
   * `hooks`, `enabledPlugins` and `extraKnownMarketplaces` are their kinds' to author, so
   * a key of those names does not belong here either
   * (code.claude.com/docs/en/settings-reference, retrieved 2026-09-22).
   */
  readonly residue?: Residue<Settings>;
}

/**
 * `settings` — `.claude/settings.json`, a whole-file JSON document at the **committed**
 * commitment class: the program authors every key, `emit` renders the file whole, and the
 * member's byte fingerprint makes a hand edit to any part of it drift under the root
 * `fresh` clause. Its top-level keys are its fields; identity is the fixed singleton stem
 * `settings` (the `file` unit shape — a project's committed settings are the one file at
 * this documented path, so no declared key names it). Channel-less: configuration the
 * harness reads, never surfaced to the model.
 *
 * It is the **container** of three registration collection addresses — `hooks`,
 * `enabledPlugins`, `extraKnownMarketplaces` — which keep their own kinds
 * ({@link hook}, {@link installedPlugin}, {@link knownMarketplace}). Those segments and
 * this member's opaque residue are one file: emit renders the declared segments in
 * address order, then the residue — which the member itself authors through
 * {@link Settings.residue}, flat and key-sorted behind its typed fields
 * (code.claude.com/docs/en/settings, retrieved 2026-09-22).
 *
 * The locus is the "Shared project" row, `.claude/settings.json` — "In a git repository,
 * commit it so teammates get it" (code.claude.com/docs/en/settings, "Settings files and
 * who they affect", retrieved 2026-11-24).
 */
export const settings: KindDefinition<Settings> = kind<Settings>({
  name: "settings",
  locus: { kind: "at", root: ".claude", glob: "settings.json" },
  format: "json-document",
  unitShape: "file",
  registration: [],
  // The tool its `statusLine` command runs: carried on the lock, never in the file.
  edgeFields: [{ field: RUNS_FIELD, to: [tool] }, OUTPUT_STYLE_EDGE],
});

/**
 * The default contract for `settings` — the structural container keys typed, everything
 * else opaque. The settings reference documents several hundred keys, most of them scalar
 * preferences and many of them managed-scope-only, so a `closedKeys()` allow-list would
 * strand a valid committed file the moment upstream adds a key: the residue is opaque, not
 * indicted. What stays decidable is the shape of the documented object-valued keys a
 * committed team file carries — `permissions`, `env` and `attribution` are each a JSON
 * *object*, and a value that is not one cannot be applied — so each is gated as a `map`.
 *
 * `hooks` is **not** gated here, and its absence is ownership rather than an opaque
 * residue key: the committed file's `hooks` object is the {@link hook} kind's collection
 * address, so its shape is that kind's contract to hold, member by member. This is the one
 * place `settingsLocalDefaultContract`'s guidance does not transfer — a hook in the local
 * overlay is opaque residue precisely because no kind reads it there.
 *
 * Deliberately absent as undecidable: whether a permission rule reads correctly, whether
 * an env var is one this project needs, whether the chosen `model` exists — semantic
 * judgment, never a gate clause.
 */
export const settingsDefaultContract: readonly Clause[] = [
  clause(type("permissions", ["map"]), {
    severity: "required",
    guidance:
      "`permissions` is the tool-permission object — `allow`, `ask` and `deny` rule arrays plus `defaultMode`. A value that is not an object carries no rules Claude Code can read, so the rules a whole team relies on silently apply nothing.",
    cite: "https://code.claude.com/docs/en/settings-reference#permissions (retrieved 2026-09-22)",
  }),
  clause(type("env", ["map"]), {
    severity: "required",
    guidance:
      "`env` is a map of environment variables — string keys to string values — applied to every session and its subprocesses. A non-object value is not a shorter spelling of one variable; it is a shape the loader cannot expand, so none of the variables take effect.",
    cite: "https://code.claude.com/docs/en/settings-reference#env (retrieved 2026-09-22)",
  }),
  clause(type("attribution", ["map"]), {
    severity: "required",
    guidance:
      "`attribution` is the commit/PR attribution object — `commit`, `pr` and `sessionUrl`. A non-object value configures none of them, so Claude Code falls back to its default trailer with no error, which is exactly the outcome a project setting this key was avoiding.",
    cite: "https://code.claude.com/docs/en/settings-reference#attribution (retrieved 2026-09-22)",
  }),
];

/**
 * Claude Code's committed MCP manifest — `.mcp.json`, the file a team checks in so
 * everyone who clones the repository reaches the same MCP servers
 * (code.claude.com/docs/en/mcp, retrieved 2026-09-29).
 *
 * The surface types **no** top-level key, and the emptiness is the format's rather than an
 * omission: the docs document exactly one — `mcpServers` — and that key is the
 * {@link mcpServer} kind's collection address, so a server registers there and this
 * container never types it. Declaring it here would author the same segment twice, the
 * ownership {@link Settings} gives `hooks`. Every other key a `.mcp.json` carries is
 * unschematized residue, opaque and *named* through {@link Mcp.residue} — the
 * partial-governance posture the settings pair already holds, with the typed half empty.
 */
export interface Mcp {
  /**
   * The opaque residue — every top-level key of the committed manifest that is not
   * `mcpServers`, projected flat and key-sorted. `mcpServers` is not merely absent from the
   * typed half above: it is a collection address, so it belongs in neither half, and a
   * `.mcp.json` key of that name does not belong here either
   * (code.claude.com/docs/en/mcp, retrieved 2026-09-29).
   */
  readonly residue?: Residue<Mcp>;
}

/**
 * `mcp` — `.mcp.json`, a whole-file JSON document at the **committed** commitment class:
 * the program authors every key, `emit` renders the file whole, and the member's byte
 * fingerprint makes a hand edit to any part of it drift under the root `fresh` clause.
 * Identity is the fixed singleton stem `.mcp` (the `file` unit shape — a
 * project's committed MCP manifest is the one file at the repository root, so no declared
 * key names it). Channel-less: configuration the harness reads, never surfaced to the
 * model — the connections it carries reach the world as {@link mcpServer} members.
 *
 * It is the **container** of one registration collection address, `mcpServers`, which keeps
 * its own kind ({@link mcpServer}). That segment and this member's opaque residue are one
 * file: emit renders the declared segment first, then the residue — which the member itself
 * authors through {@link Mcp.residue}, flat and key-sorted
 * (code.claude.com/docs/en/mcp, retrieved 2026-09-29). The locus is the project root:
 * "add the entry under `mcpServers` in `.mcp.json` at your project root and commit it"
 * (code.claude.com/docs/en/mcp, "Add a server from an `mcpServers` JSON block", retrieved 2026-11-24).
 */
export const mcp: KindDefinition<Mcp> = kind<Mcp>({
  name: "mcp",
  locus: { kind: "at", root: ".", glob: ".mcp.json" },
  format: "json-document",
  unitShape: "file",
  registration: [],
});

/**
 * The default contract for `mcp` — **deliberately empty**, and empty *by construction*
 * rather than by omission. `.mcp.json` documents exactly one top-level key, `mcpServers`
 * (code.claude.com/docs/en/mcp, retrieved 2026-09-29), and that key is
 * {@link mcpServer}'s collection address: its shape is that kind's contract to hold,
 * server by server, so gating it here would contract the same segment twice. Nothing else
 * is left to range over — a format that documents almost no contract earns an almost-empty
 * default contract, the honest encoding rather than a gap.
 *
 * No `closedKeys()` either: the remainder rides {@link Mcp.residue} opaque and named, so a
 * key upstream adds is unmodeled rather than indicted, and a valid committed manifest is
 * never stranded by temper's release cadence.
 */
export const mcpDefaultContract: readonly Clause[] = [];

/**
 * The cite behind {@link pathsGateGuidance} — one doc page and two dated probes: the
 * gating hard-error, and which shell reads open a path gate (a simple single-file read)
 * and which open none (a pipeline, a search). Dated facts go stale together, so they live in one place: a re-probe
 * re-dates this const and every clause reading it moves with it.
 */
const PATHS_GATE_CITE =
  "https://code.claude.com/docs/en/skills (retrieved 2026-07-16; gating hard-error verified against 2.1.211; a simple single-file shell read (`cat <path>`, `sed -n <range> <path>`) opens a path gate while a pipeline (`cat <path> | head`) and a search (`grep`) open none, probed on Claude Code 2.1.333, 2026-12-01, one probe per form)";

/**
 * The `mentionReachable("paths", "paths")` clause's guidance, for a member kind that
 * carries a `paths` gate and can mention another that does. The reachability argument is
 * a property of the gate mechanic, not of either kind, so the two default contracts that
 * bind this clause — `skill` and `rule` — differ in exactly one word: the noun naming the
 * mentioning member.
 */
function pathsGateGuidance(member: "skill" | "rule"): string {
  return (
    "A mention of a gated member is actionable only where that member can be invoked. A `paths` gate removes its member from every invocation channel until a matching path is read, and invoking a gated member from outside its gate hard-errors (`Unknown skill`) — the harness then tells the user it doesn't exist. " +
    `So a ${member} that loads where its target cannot be invoked hands Claude an obligation it cannot act on. Two remedies: scope this ${member}'s \`paths\` to the target's gate, or ungate the target. ` +
    "Advisory because containment is judged over sample paths each glob here matches, not decided, so a verdict can be wrong; retune or drop this clause in your own contract when it is. The judgment is over the gates, not over how they open. A file tool (read, edit, write) opens a path gate, and so does a simple shell read of one matching file (`cat <path>`, `sed -n <range> <path>`); a pipeline (`cat <path> | head`) and a search (`grep … <path>`) open none. Those shell forms were each probed once, so where the line between them falls is unknown, and this judgment cannot see reads made any other way: a session that reaches the gate's files only through such reads may load neither member."
  );
}

/**
 * The default contract for `skill` — Anthropic's documented skill contract: the Agent
 * Skills open standard (agentskills.io), Anthropic's platform upload
 * validation, and Claude Code's own docs.
 * All sources retrieved 2026-07-15.
 *
 * Checks the strictest documented profile: the spec and upload validation are
 * hard, Claude Code's runtime is deliberately forgiving ("All fields are
 * optional") — a skill that passes here loads everywhere the format is
 * honored, not merely on the machine it was written on; where the runtime
 * diverges, the clause's own guidance says so.
 *
 * Deliberately absent — undecidable, so never gate clauses: whether the
 * description actually triggers well or reads third-person (semantic);
 * vagueness/no-op detection (semantic); gerund naming (judgment). Nothing
 * decidable is held: the name's hyphen placement and the platform's "no XML
 * tags in the description" are the two `shape` clauses below.
 */
export const skillDefaultContract: readonly Clause[] = [
  clause(required("name"), {
    severity: "required",
    guidance:
      "Every skill declares a `name` — the slug the harness binds to. Claude Code alone would default it from the directory name, but a nameless skill is not portable: the spec and Anthropic's upload validation both require it.",
    cite: "https://agentskills.io/specification#frontmatter (retrieved 2026-07-15)",
  }),
  clause(minLen("name", 1), {
    severity: "required",
    guidance: "A present-but-empty name fails the spec's 1-64 character bound.",
    cite: "https://agentskills.io/specification#name-field (retrieved 2026-07-15)",
  }),
  clause(allowedChars("name", { ranges: ["a-z", "0-9"], chars: "-" }), {
    severity: "required",
    guidance:
      "Lowercase letters, digits, and hyphens only — `PDF-Processing` is the spec's own counter-example. The charset also keeps XML out of the name, which Anthropic's upload validation separately forbids.",
    cite: "https://agentskills.io/specification#name-field (retrieved 2026-07-15)",
  }),
  clause(maxLen("name", 64), {
    severity: "required",
    guidance: "Keep the name short and slug-like; it becomes a directory and an id.",
    cite: "https://agentskills.io/specification#name-field (retrieved 2026-07-15)",
  }),
  clause(shape("name", "hyphen-placement"), {
    severity: "required",
    guidance:
      "A hyphen separates segments, so it may not lead, trail, or double — `-pdf`, `pdf-`, and `pdf--processing` are the spec's own counter-examples. The charset clause above admits the hyphen; this places it.",
    cite: "https://agentskills.io/specification#name-field (retrieved 2026-07-17)",
  }),
  clause(deny("name", ["anthropic", "claude"]), {
    severity: "required",
    guidance:
      "Reserved words, enforced by Anthropic's platform upload validation (not by the open spec, and not by Claude Code's runtime — which itself ships a `claude-api` skill). Keep them out if the skill will ever travel through the API or claude.ai.",
    cite: "https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview#skill-structure (retrieved 2026-07-15)",
  }),
  clause(nameMatchesDir(), {
    severity: "required",
    guidance:
      "The spec requires the name to match its parent directory. Claude Code decouples the two (the frontmatter name is a display label; the directory names the slash command, except for a plugin-root SKILL.md) — but a mismatch is a portability trap and a reader trap even where it loads.",
    cite: "https://agentskills.io/specification#name-field (retrieved 2026-07-15)",
  }),
  clause(required("description"), {
    severity: "required",
    guidance:
      "The description is how the model chooses this skill from potentially 100+ available — it is the skill's API. Claude Code would fall back to the body's first paragraph; the spec and upload validation require it declared.",
    cite: "https://agentskills.io/specification#frontmatter (retrieved 2026-07-15)",
  }),
  clause(minLen("description", 1), {
    severity: "required",
    guidance:
      "Say both what the skill does and when to use it, with the keywords a user would naturally say. Write in third person — the text is injected into the system prompt, and inconsistent point-of-view causes discovery problems.",
    cite: "https://agentskills.io/specification#description-field (retrieved 2026-07-15)",
  }),
  clause(maxLen("description", 1024), {
    severity: "required",
    guidance:
      "The spec's cap. Claude Code additionally truncates the skill listing at 1,536 combined characters (description + when_to_use) — truncation, not rejection, but text past the fold cannot help the model choose.",
    cite: "https://agentskills.io/specification#description-field (retrieved 2026-07-15)",
  }),
  clause(shape("description", "no-xml-tags"), {
    severity: "required",
    guidance:
      "Anthropic's platform upload validation rejects a description carrying an XML tag — the description is injected into the system prompt, where a tag is markup rather than text. Neither the open spec nor Claude Code's runtime enforces it, so this is the clause that keeps a skill portable through the API and claude.ai. Prose spelling a comparison (`use when x < y`) is not a tag and does not fire.",
    cite: "https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview#skill-structure (retrieved 2026-07-17)",
  }),
  clause(maxLen("compatibility", 500), {
    severity: "required",
    guidance: "Optional field; when present the spec caps it at 500 characters. Most skills do not need it.",
    cite: "https://agentskills.io/specification#frontmatter (retrieved 2026-07-15)",
  }),
  clause(extent("lines", 500), {
    severity: "advisory",
    guidance:
      "Progressive disclosure: keep SKILL.md under 500 rendered lines and move detailed reference material to separate files, one level deep. Measured render-side — the lines the projected artifact contributes to context, not the source body before any include resolves. Once a skill loads, its body stays in context across turns — every line is a recurring token cost. The context window is a public good.",
    cite: "https://agentskills.io/specification#progressive-disclosure (retrieved 2026-07-15)",
  }),
  clause(forbiddenKeys(["globs", "alwaysApply"]), {
    severity: "required",
    guidance:
      "Cursor `.mdc` keys. Nothing in the Agent Skills spec or Claude Code's documented frontmatter accepts them — a skill authored with them is carrying dead configuration that another tool's semantics silently fail to apply.",
    cite: "https://agentskills.io/specification#frontmatter (retrieved 2026-07-15)",
  }),
  clause(globValid("paths"), {
    severity: "required",
    guidance:
      "The optional `paths` scope gates every invocation channel until a file tool (read, edit, write) touches a path its globs match; each entry is a glob (brace expansion supported). An unparseable pattern — an unclosed `[`, say — is invalid under globset and silently matches nothing, so the gate never opens and the skill never registers, with no error surfaced. Fix the pattern or drop the field.",
    cite: "https://code.claude.com/docs/en/memory#path-specific-rules (retrieved 2026-07-15)",
  }),
  clause(mentionReachable("paths", "paths"), {
    severity: "advisory",
    guidance: pathsGateGuidance("skill"),
    cite: PATHS_GATE_CITE,
  }),
];

/**
 * The default contract for `supporting-doc` — one clause, because the format documents
 * exactly one thing about a supporting file that is decidable, and it is not a fact
 * about the file's own contents: a supporting file is prose Claude reads when the
 * skill's body points at it, so an unreferenced one is never read at all
 * (code.claude.com/docs/en/skills, "Add supporting files", retrieved 2026-07-16). The
 * format carries no frontmatter schema, no required field and no cap of its own, so
 * nothing else joins it — an almost-empty format gets an almost-empty contract, and
 * manufacturing a second clause would fake a check the format does not carry.
 *
 * The reach bound is a property of the file's *place in the graph*, not its bytes, and
 * the fact holds of every supporting document — so it is spelled as the by-kind
 * universal binding at the `each` grain (`model/contract.md`, "selection"), never as a
 * requirement: a requirement is the opt-in selector, and routing a vendor fact through
 * one would make the harness's own truth a consumer's ceremony.
 */
export const supportingDocDefaultContract: readonly Clause[] = [
  clause(degree({ incoming: { min: 1 } }), {
    severity: "advisory",
    guidance:
      "No typed reference reaches this file: no resolved edge from the host skill points at it. A supporting file the skill's body never points at is invisible: Claude has no way to learn what it holds or when to load it, and it ships as dead weight in the bundle. Reference it from `SKILL.md` with `mentionOf(doc)`, or its path mention (`mentionOf`'s `path` form) where the body links the file; a hand-typed link in prose is no edge. What the edge cannot decide is whether the reference tells Claude *when* to follow it, and that sentence is the point of writing one.",
    cite: "https://code.claude.com/docs/en/skills (retrieved 2026-07-16)",
  }),
];

/**
 * The default contract for `command` — deliberately empty. A command is a lone
 * markdown file whose frontmatter is entirely optional, matching the Claude Code
 * runtime's documented flexibility. Where a skill requires `name` and
 * `description` by the Agent Skills open standard, a command file may carry any,
 * all, or none of them — identity comes from the filename stem, not a field
 * (code.claude.com/docs/en/slash-commands, retrieved 2026-07-22).
 *
 * A command that passes here holds no contract constraint and loads everywhere
 * the format is honored. The strictness stays with the skill kind, which enforces
 * the portable profile for skill directories.
 */
export const commandDefaultContract: readonly Clause[] = [];

/**
 * The default contract for `output-style` — one advisory `unshadowed` clause. Every
 * output-style field is optional, a misspelled one is ignored without an error, and a style
 * whose YAML does not parse still loads under its file name, so the format documents no
 * field requirement to gate. Styles load from every `.claude/output-styles/` folder and the
 * one nearest the working directory wins a shared name (code.claude.com/docs/en/output-styles,
 * retrieved 2026-11-25), so a nested style named like a shallower one is legal and loads —
 * the clause says which sessions it takes over, never refuses it.
 */
export const outputStyleDefaultContract: readonly Clause[] = [
  clause(unshadowed(), {
    severity: "advisory",
    guidance:
      "A bare `outputStyle` name resolves to the style nearest the directory a session starts in, so a nested style sharing a shallower style's name replaces it for every session started at or below the nested folder. Rename one of them if both should stay selectable there; keep the shared name if the override is the point.",
    cite: "https://code.claude.com/docs/en/output-styles (retrieved 2026-11-25)",
  }),
];

/**
 * The default contract for `tool` — one advisory `degree` clause, incoming at least one: a
 * tool no runner reaches is a command nothing runs.
 */
export const toolDefaultContract: readonly Clause[] = [
  clause(degree({ incoming: { min: 1 } }), {
    severity: "advisory",
    guidance:
      "Nothing runs this tool: no gate hook, tap, typecheck or script verifier reaches it by an edge. A tool is the one home of a command the harness runs, so one nothing points at is a declaration that governs nothing — a reader takes it for a live dependency, and its package, file or system claim is checked for no runner. Point the runner that executes this command at the tool, or delete the tool. Advisory because a tool declared ahead of its runner is ordinary work in progress; dial this label to `required` once every declared tool should be run.",
    cite: "https://github.com/duct-tape-and-markdown/temper/blob/main/specs/builtins.md#tool (retrieved 2026-11-26)",
  }),
];

/**
 * The default contract for `agent` — Anthropic's documented subagent contract
 * (code.claude.com/docs/en/sub-agents, retrieved 2026-11-25): `name` and
 * `description` are the only required fields; `name` is a "unique identifier of
 * at most 256 characters" with no documented charset (`reviewer-v2` is the docs'
 * own example, and a project agent named `Explore` overrides the built-in); and
 * "keep `name` values unique across subfolders" — a same-directory collision
 * loads only one definition.
 *
 * Deliberately narrow, like `ruleDefaultContract`: undecidable properties (whether the
 * description triggers well, model/permissionMode's semi-open vocabularies) stay
 * out of the gate — the format documents little else that is decidable.
 */
export const agentDefaultContract: readonly Clause[] = [
  clause(required("name"), {
    severity: "required",
    guidance:
      "Every subagent declares a `name` — its unique identifier. Claude Code binds identity to this field alone, never the filename, so a nameless subagent cannot be delegated to.",
    cite: "https://code.claude.com/docs/en/sub-agents (retrieved 2026-11-25)",
  }),
  clause(maxLen("name", 256), {
    severity: "required",
    guidance:
      "A name longer than 256 characters is skipped at load — Claude Code writes an error to the debug log and the subagent never exists. Any case and digits are fine (`reviewer-v2`, `Explore` to override the built-in). Hooks receive this value as `agent_type`.",
    cite: "https://code.claude.com/docs/en/sub-agents (retrieved 2026-11-25)",
  }),
  clause(allowedChars("name", { chars: ":", negated: true }), {
    severity: "required",
    guidance:
      "A name containing `:` is skipped at load — the colon is reserved for plugin-scoped ids like `my-plugin:reviewer`, so the subagent never exists. Use a hyphen instead (`my-reviewer`).",
    cite: "https://code.claude.com/docs/en/sub-agents (retrieved 2026-11-25)",
  }),
  clause(allowedChars("name", { chars: "-", negated: true, position: "leading" }), {
    severity: "required",
    guidance:
      "A name starting with `-` is skipped at load, so the subagent never exists. Start with a letter or digit; a hyphen anywhere after the first character is fine (`reviewer-v2`).",
    cite: "https://code.claude.com/docs/en/sub-agents (retrieved 2026-11-25)",
  }),
  clause(uniqueName(), {
    severity: "required",
    guidance:
      "Keep `name` values unique across the whole tree — when two files in one scope declare the same name, Claude Code loads only one of them, silently shadowing the other.",
    cite: "https://code.claude.com/docs/en/sub-agents (retrieved 2026-11-25)",
  }),
  clause(required("description"), {
    severity: "required",
    guidance:
      "The description is how Claude decides when to delegate to this subagent — write it so the trigger is unambiguous.",
    cite: "https://code.claude.com/docs/en/sub-agents (retrieved 2026-11-25)",
  }),
];

/**
 * The per-file character limit an on-demand rules or memory file is truncated past, at the
 * smallest documented context window: "**200K context window**: 40,000 characters"; "**1M
 * context window**: 200,000 characters on Claude Opus 4.6 and Claude Sonnet 4.6, and
 * 150,000 characters on later models" — and "Before v2.1.309, Claude Code didn't apply
 * this limit to files that load on demand." Judging the smallest window keeps a passing
 * file whole on every one. The limit covers a subdirectory's `CLAUDE.md` and the rules it
 * loads on demand, so each clause over it is guarded on the load moment: a launch-loaded
 * file arrives whole up to 4 MiB.
 */
const ON_DEMAND_CHARACTER_LIMIT = 40_000;

/** The memory docs' section stating the on-demand per-file size limit. */
const ON_DEMAND_SIZE_LIMIT_CITE =
  "https://code.claude.com/docs/en/memory#claude-ignores-the-end-of-my-subdirectory-claude-md (retrieved 2026-11-26)";

/**
 * The default contract for `rule` — Anthropic's documented contract for a Claude Code
 * rules file, sourced from the memory docs (`.claude/rules/` landed in
 * v2.0.64). All sources retrieved 2026-07-15.
 *
 * `paths` is the one documented frontmatter key for rules: glob patterns
 * (brace expansion supported) that scope the rule to matching paths. Rules
 * without it load at launch with the same priority as CLAUDE.md; path-scoped
 * rules load when a file tool (read, edit, write) touches a matching path, or
 * a simple single-file shell read of it does (`cat <path>`, `sed -n <range>
 * <path>`), while a pipeline or a search read opens nothing (probed on Claude
 * Code 2.1.333, 2026-12-01). Note skills now take a
 * `paths` key too — the two schemas are separate. (Guidance only: an
 * optional field asserts nothing decidable, so it carries no clause of its
 * own: `required` is the one
 * presence predicate, and its absence is not itself a predicate.)
 * https://code.claude.com/docs/en/memory#path-specific-rules (retrieved 2026-07-15)
 */
export const ruleDefaultContract: readonly Clause[] = [
  clause(forbiddenKeys(["description", "globs", "alwaysApply"]), {
    severity: "required",
    guidance:
      "Cursor `.mdc` keys. Claude Code's documented rules schema is `paths`-only; a rule authored with Cursor frontmatter is configuration another tool's semantics silently fail to honor — the rule loads, the scoping you meant does not. (That Claude Code ignores unknown keys is observed behavior, not documented contract — the documented schema is the citation.)",
    cite: "https://code.claude.com/docs/en/memory#path-specific-rules (retrieved 2026-07-15)",
  }),
  clause(globValid("paths"), {
    severity: "required",
    guidance:
      "`paths` is the one documented rules key: globs (brace expansion supported) that load the rule when a file tool (read, edit, write) touches a matching path. An unparseable pattern — an unclosed `[`, say — is invalid under globset and silently matches nothing, so the rule never loads where you meant it to, with no error surfaced. Fix the pattern or drop it.",
    cite: "https://code.claude.com/docs/en/memory#path-specific-rules (retrieved 2026-07-15)",
  }),
  when(
    loads("launch"),
    [
      clause(extent("lines", 200), {
        severity: "advisory",
        guidance:
          "Unconditional rules are always-on context, paid every session: the docs' size target is under 200 rendered lines per memory file — 'longer files consume more context and reduce adherence.' Measured render-side, off the projected artifact rather than the source body. (Distinct from the hard 200-line/25KB cutoff, which applies only to auto-memory MEMORY.md. A rule that loads at launch arrives whole up to 4 MiB; a path-scoped rule is cut at a per-file character limit, which the clause below judges.) For each line ask: would removing it cause Claude to make mistakes? If not, cut it.",
        cite: "https://code.claude.com/docs/en/memory#write-effective-instructions (retrieved 2026-07-15)",
      }),
    ],
    {
      severity: "advisory",
      guidance:
        "A root rule without `paths` loads at launch, so it rides every session and is judged against the docs' 200-line size target. A rule that carries `paths`, or sits under a subdirectory's own `.claude/rules/`, loads on demand, is paid only where it registers, and is judged by the per-file character limit instead.",
      cite: "https://code.claude.com/docs/en/memory#write-effective-instructions (retrieved 2026-07-15)",
    },
  ),
  when(
    loads("on-demand"),
    [
      clause(extent("characters", ON_DEMAND_CHARACTER_LIMIT), {
        severity: "advisory",
        guidance:
          "A rule with `paths`, or one under a subdirectory's own `.claude/rules/`, loads on demand, and an on-demand rules file past the per-file size limit reaches Claude truncated: only its start, ending in a note to read the rest with the Read tool, and until Claude does, the later instructions are not in its context. The limit scales with the context window — 40,000 characters at 200K, 150,000 to 200,000 at 1M — and this clause judges the smallest documented, so a rule that passes is whole on every window. Measured render-side, as `wc -m` counts the projected file. Trim the rule, or split it into several rules files, each of which counts against the limit on its own. A root rule without `paths` loads at launch and is not cut this way, so this clause binds only where the rule loads on demand.",
        cite: ON_DEMAND_SIZE_LIMIT_CITE,
      }),
    ],
    {
      severity: "advisory",
      guidance:
        "A rule that carries `paths`, or sits under a subdirectory's own `.claude/rules/`, loads on demand, so it is judged against the per-file limit an on-demand file is truncated past: 40,000 rendered characters, the smallest documented window's. A root rule without `paths` loads at launch, arrives whole, and is not judged by this clause.",
      cite: ON_DEMAND_SIZE_LIMIT_CITE,
    },
  ),
  clause(mentionReachable("paths", "paths"), {
    severity: "advisory",
    guidance: pathsGateGuidance("rule"),
    cite: PATHS_GATE_CITE,
  }),
  clause(triggerAgrees("paths", "paths"), {
    severity: "advisory",
    guidance:
      "A path-scoped rule that mentions a path-scoped skill gives one area two triggers: the rule loads when a file tool touches a path its `paths` match, the skill becomes invocable when one touches a path the skill's `paths` match. Where the skill's gate reaches past this rule's scope, the skill can be invoked there without the rule that frames it ever loading, and the two triggers drift apart as either is edited. Keep them one set: widen this rule's `paths` to the skill's gate, or narrow the gate. Advisory because containment is judged over sample paths each glob matches, not decided, so a verdict can be wrong; retune or drop this clause in your own contract when it is.",
    cite: PATHS_GATE_CITE,
  }),
];

/**
 * The default contract for the qualified `claude-code.memory` kind — Anthropic's
 * documented contract for a project `CLAUDE.md`. Retrieved 2026-07-15.
 *
 * Deliberately near-empty, because the format is: `CLAUDE.md` is plain
 * markdown with no documented frontmatter and no required fields
 * (code.claude.com/docs/en/memory, retrieved 2026-07-15), so there is no
 * schema to gate — manufacturing a required field or a forbidden-key list
 * would fake a check the format does not carry. The clauses are context-cost budgets —
 * the size target, and the per-file limit a subdirectory's `CLAUDE.md`, loaded on demand,
 * is truncated past; everything else the contract could say is guidance.
 */
export const memoryDefaultContract: readonly Clause[] = [
  clause(extent("lines", 200), {
    severity: "advisory",
    guidance:
      "CLAUDE.md is always-on context, paid every session. The memory docs' size target is under 200 rendered lines per memory file — 'longer files consume more context and reduce adherence.' Measured render-side, off the projected artifact rather than the source body. For each line ask: would removing it cause Claude to make mistakes? If not, cut it. (Advisory: Claude Code loads the file in full regardless of length; this is a context-cost budget, not a hard cutoff.)",
    cite: "https://code.claude.com/docs/en/memory#write-effective-instructions (retrieved 2026-07-15)",
  }),
  when(
    loads("on-demand"),
    [
      clause(extent("characters", ON_DEMAND_CHARACTER_LIMIT), {
        severity: "advisory",
        guidance:
          "A subdirectory's CLAUDE.md loads on demand, the first time Claude reads a file beneath its directory, and an on-demand memory file past the per-file size limit reaches Claude truncated: only its start, ending in a note to read the rest with the Read tool, and until Claude does, the later instructions are not in its context. The limit scales with the context window — 40,000 characters at 200K, 150,000 to 200,000 at 1M — and this clause judges the smallest documented, so a file that passes is whole on every window. Measured render-side, as `wc -m` counts the projected file. Trim it, or move detail into rules under that subdirectory's `.claude/rules/`, each of which counts against the limit on its own. The root CLAUDE.md loads at launch and is not cut this way, so this clause binds only below the root.",
        cite: ON_DEMAND_SIZE_LIMIT_CITE,
      }),
    ],
    {
      severity: "advisory",
      guidance:
        "A CLAUDE.md below the harness root loads on demand, so it is judged against the per-file limit an on-demand file is truncated past: 40,000 rendered characters, the smallest documented window's. The root's loads at launch, arrives whole, and is not judged by this clause.",
      cite: ON_DEMAND_SIZE_LIMIT_CITE,
    },
  ),
];

/**
 * The default contract for `memory-local` — the memory size target, which the docs state
 * per memory file, and a `CLAUDE.local.md` is loaded the same way a `CLAUDE.md` is; and
 * the per-file limit a subdirectory's `CLAUDE.local.md`, loaded on demand beside its
 * `CLAUDE.md`, is truncated past.
 */
export const memoryLocalDefaultContract: readonly Clause[] = [
  clause(extent("lines", 200), {
    severity: "advisory",
    guidance:
      "CLAUDE.local.md loads beside the CLAUDE.md of its directory and is paid the same way, every session that loads it. The memory docs' size target is under 200 lines per memory file — 'longer files consume more context and reduce adherence.' It is personal and uncommitted, so trim it yourself: for each line ask whether removing it would cause Claude to make mistakes. (Advisory: Claude Code loads the file in full regardless of length.)",
    cite: "https://code.claude.com/docs/en/memory#write-effective-instructions (retrieved 2026-11-27)",
  }),
  when(
    loads("on-demand"),
    [
      clause(extent("characters", ON_DEMAND_CHARACTER_LIMIT), {
        severity: "advisory",
        guidance:
          "A subdirectory's CLAUDE.local.md loads on demand with that subdirectory's CLAUDE.md, the first time Claude reads a file beneath its directory, and an on-demand memory file past the per-file size limit reaches Claude truncated: only its start, ending in a note to read the rest with the Read tool, and until Claude does, the later instructions are not in its context. The limit scales with the context window — 40,000 characters at 200K, 150,000 to 200,000 at 1M — and this clause judges the smallest documented, so a file that passes is whole on every window. Measured as `wc -m` counts the file. Trim it, or split detail into files it imports, each of which counts against the limit on its own. The root CLAUDE.local.md loads at launch and is not cut this way, so this clause binds only below the root.",
        cite: ON_DEMAND_SIZE_LIMIT_CITE,
      }),
    ],
    {
      severity: "advisory",
      guidance:
        "A CLAUDE.local.md below the harness root loads on demand, so it is judged against the per-file limit an on-demand file is truncated past: 40,000 characters, the smallest documented window's. The root's loads at launch, arrives whole, and is not judged by this clause.",
      cite: ON_DEMAND_SIZE_LIMIT_CITE,
    },
  ),
];

/**
 * The root's size clause over every import target no kind claims: such a file has no
 * kind contract to size it, so it is judged at the root, through the reference graph,
 * against the per-file limit when the memory that imports it loads on demand. A file a
 * launch-loaded member reaches arrives whole and is not judged.
 */
export const unclaimedImportSizeClause: Clause = when(
  loads("on-demand"),
  [
    clause(extent("characters", ON_DEMAND_CHARACTER_LIMIT), {
      severity: "advisory",
      guidance:
        "This file no kind claims is imported by memory that loads on demand — a subdirectory's CLAUDE.md or CLAUDE.local.md, read the first time Claude reads a file beneath its directory — and an on-demand file past the per-file size limit reaches Claude truncated: only its start, ending in a note to read the rest with the Read tool, and until Claude does, the later instructions are not in its context. The limit scales with the context window — 40,000 characters at 200K, 150,000 to 200,000 at 1M — and this clause judges the smallest documented, so a file that passes is whole on every window. Measured as `wc -m` counts the file. Trim it, or split it into several imported files, each of which counts against the limit on its own. A file a launch-loaded member imports arrives whole and is not judged.",
      cite: ON_DEMAND_SIZE_LIMIT_CITE,
    }),
  ],
  {
    severity: "advisory",
    guidance:
      "An import target no kind claims has no kind contract of its own, so the root sizes it: where every member importing it loads on demand, it is judged against the per-file limit an on-demand file is truncated past, 40,000 characters, the smallest documented window's.",
    cite: ON_DEMAND_SIZE_LIMIT_CITE,
  },
);

/**
 * Every documented Claude Code hook lifecycle event — the closed set a `hooks.<Event>`
 * key is drawn from (code.claude.com/docs/en/hooks, "Hook events", retrieved 2026-09-25).
 * The allowlist the `hook` default contract's one decidable clause ranges over; the
 * update ritual when the docs add an event is to re-fetch and extend this set, never to
 * re-derive from memory.
 */
const DOCUMENTED_HOOK_EVENTS = [
  "SessionStart",
  "Setup",
  "UserPromptSubmit",
  "UserPromptExpansion",
  "PreToolUse",
  "PermissionRequest",
  "PermissionDenied",
  "PostToolUse",
  "PostToolUseFailure",
  "PostToolBatch",
  "Notification",
  "MessageDisplay",
  "SubagentStart",
  "SubagentStop",
  "TaskCreated",
  "TaskCompleted",
  "Stop",
  "StopFailure",
  "TeammateIdle",
  "InstructionsLoaded",
  "ConfigChange",
  "CwdChanged",
  "DirectoryAdded",
  "FileChanged",
  "WorktreeCreate",
  "WorktreeRemove",
  "PreCompact",
  "PostCompact",
  "PreModelSwitch",
  "PostModelSwitch",
  "Elicitation",
  "ElicitationResult",
  "SessionEnd",
] as const;

/**
 * Every documented Claude Code hook handler kind — the closed set a handler's `type` is
 * drawn from (code.claude.com/docs/en/hooks, "Hook handler fields", retrieved 2026-09-25).
 * The allowlist {@link handlerDefaultContract}'s enum ranges over, and the guard values
 * its per-kind `when` clauses partition; the update ritual when the docs add a handler
 * kind is to re-fetch, extend this set, widen {@link Handler}'s `type` — its one home,
 * since a group authors its handlers rather than one handler's keys — and give the new
 * kind its own guarded clause, never to re-derive from memory.
 */
const DOCUMENTED_HOOK_HANDLER_TYPES = ["command", "http", "mcp_tool", "prompt", "agent"] as const;

/**
 * The default contract for `handler` — the handler-level half of Anthropic's documented
 * hooks contract (code.claude.com/docs/en/hooks, retrieved 2026-09-25), and the only home
 * and the only binding those six clauses have.
 *
 * The clauses address by bare name because a handler is a member: the group-array read
 * gives each entry of a group's `hooks` array its own member at
 * `<hook-address>/handler/<position>`, carrying that entry's own keys
 * (`hook_group_members`, `src/json_manifest.rs`), so `type`, `command`, `url`, `server`,
 * `tool` and `prompt` are its fields — no path into the handler array is ever spelled, and
 * none needs to be. The documented per-kind requirements therefore gate as `when` clauses
 * in the shape {@link mcpServerDefaultContract} already holds: a guard over `type`, a body
 * carrying that kind's required fields. `prompt` and `agent` share one guard because the
 * docs give them one table and one required field.
 *
 * The enum settles which values are legal, never that a value is present, and an absent
 * `type` enters no guard — so presence is its own clause beside the enum. The docs'
 * common-fields table marks `type` required and gives it no default, so a handler naming
 * none is dead configuration rather than a defaulted one.
 */
export const handlerDefaultContract: readonly Clause[] = [
  clause(required("type"), {
    severity: "required",
    guidance:
      "A handler names how it fires, and the documented common-fields table gives `type` no default — so a handler carrying none is dead configuration: nothing to run, and no per-kind requirement for temper to hold it to either. Name one of the documented five (`command`, `http`, `mcp_tool`, `prompt`, `agent`).",
    cite: "https://code.claude.com/docs/en/hooks#common-fields (retrieved 2026-09-25)",
  }),
  clause(enumOf("type", DOCUMENTED_HOOK_HANDLER_TYPES), {
    severity: "required",
    guidance:
      "A handler's `type` names how the hook fires; a value outside the documented five (`command`, `http`, `mcp_tool`, `prompt`, `agent`) is a handler Claude Code cannot run. If this is a newly-documented handler kind, re-fetch code.claude.com/docs/en/hooks and extend temper's cited set rather than working around the finding.",
    cite: "https://code.claude.com/docs/en/hooks#common-fields (retrieved 2026-09-25)",
  }),
  when(
    enumOf("type", ["command"]),
    [
      clause(required("command"), {
        severity: "required",
        guidance:
          "A `command` handler runs a shell command, so it must carry one — the command line to execute, or, beside `args`, the executable to spawn directly. Without it the handler registers and does nothing.",
        cite: "https://code.claude.com/docs/en/hooks#command-hook-fields (retrieved 2026-09-25)",
      }),
    ],
    {
      severity: "required",
      guidance:
        "Where a handler's `type` is `command`, the body below holds the field that type requires: the command to run.",
      cite: "https://code.claude.com/docs/en/hooks#command-hook-fields (retrieved 2026-09-25)",
    },
  ),
  when(
    enumOf("type", ["http"]),
    [
      clause(required("url"), {
        severity: "required",
        guidance:
          "An `http` handler POSTs the event's JSON input to a URL, so it must carry one. Without it there is no endpoint to call.",
        cite: "https://code.claude.com/docs/en/hooks#http-hook-fields (retrieved 2026-09-25)",
      }),
    ],
    {
      severity: "required",
      guidance:
        "Where a handler's `type` is `http`, the body below holds the field that type requires: the endpoint the event's JSON input is POSTed to.",
      cite: "https://code.claude.com/docs/en/hooks#http-hook-fields (retrieved 2026-09-25)",
    },
  ),
  when(
    enumOf("type", ["mcp_tool"]),
    [
      clause(required("server"), {
        severity: "required",
        guidance:
          "An `mcp_tool` handler names the already-connected MCP server it calls. For a plugin-bundled server that is the scoped `plugin:<plugin-name>:<server-name>` name, not the bare server key.",
        cite: "https://code.claude.com/docs/en/hooks#mcp-tool-hook-fields (retrieved 2026-09-25)",
      }),
      clause(required("tool"), {
        severity: "required",
        guidance:
          "An `mcp_tool` handler names the tool it calls on its server; the server alone does not say what to invoke.",
        cite: "https://code.claude.com/docs/en/hooks#mcp-tool-hook-fields (retrieved 2026-09-25)",
      }),
    ],
    {
      severity: "required",
      guidance:
        "Where a handler's `type` is `mcp_tool`, the body below holds the fields that type requires: the connected server and the tool to call on it.",
      cite: "https://code.claude.com/docs/en/hooks#mcp-tool-hook-fields (retrieved 2026-09-25)",
    },
  ),
  when(
    enumOf("type", ["prompt", "agent"]),
    [
      clause(required("prompt"), {
        severity: "required",
        guidance:
          "A `prompt` or `agent` handler sends prompt text to a model, so it must carry one; `$ARGUMENTS` stands for the hook input JSON. The two kinds share this requirement — the docs give them one field table.",
        cite: "https://code.claude.com/docs/en/hooks#prompt-and-agent-hook-fields (retrieved 2026-09-25)",
      }),
    ],
    {
      severity: "required",
      guidance:
        "Where a handler's `type` is `prompt` or `agent`, the body below holds the field both types require: the prompt text sent to the model.",
      cite: "https://code.claude.com/docs/en/hooks#prompt-and-agent-hook-fields (retrieved 2026-09-25)",
    },
  ),
];

/**
 * The default contract for `hook` — Anthropic's documented hooks contract
 * (code.claude.com/docs/en/hooks, retrieved 2026-09-25).
 *
 * A hook surfaces at `hooks.<Event>`, so the lifecycle event is a member field, its name
 * carried off the collection key. That event is the first decidable, cited property: a key
 * outside the documented set is dead configuration — Claude Code silently never fires a
 * hook under an unrecognized event, so the strictest documented profile is that the event
 * is one temper's cited docs name.
 *
 * The event clause is the whole of it. The handler-level clauses are
 * {@link handlerDefaultContract}'s and bind under `handler` alone: a hook member is its
 * whole matcher group, and each entry of the group's `hooks` array is a `handler` member
 * keyed by its position there — so `type`, `command` and `url` are fields of a member this
 * contract does not range over. The transitional double binding is retired with this: the
 * six clauses have one binding, under the kind whose members carry the fields they judge.
 */
export const hookDefaultContract: readonly Clause[] = [
  clause(enumOf("event", DOCUMENTED_HOOK_EVENTS), {
    severity: "required",
    guidance:
      "A hook keys under its lifecycle event; an event outside the documented set is dead configuration — Claude Code silently never fires a hook under an unrecognized event. If this is a newly-documented event, re-fetch code.claude.com/docs/en/hooks and extend temper's cited set rather than working around the finding.",
    cite: "https://code.claude.com/docs/en/hooks (retrieved 2026-09-25)",
  }),
];

/**
 * The `settings.json` lifecycle event and matcher one documented telemetry event-name
 * projects its tap hook at. The event-name is the author-facing token a telemetry
 * verifier names (`contract.ts`'s `telemetry`, the `roster.rs` admissibility set); the
 * `event` is the `hooks.<Event>` key the tap registers under, and the `matcher` scopes
 * the fire to the telemetry-relevant subset — a load reason, a command name, a tool name,
 * each an external fact (code.claude.com/docs/en/hooks, retrieved 2026-08-26).
 *
 * The pairing's one home is the engine's own `TAP_HOOK_BINDINGS` table
 * (`src/builtin_kind.rs`), which states and cites each event's own matcher and resolves the
 * table through an exhaustive match over the `TapEvent` it already classifies hook payloads
 * into — and which `check` reads for the admissibility set too, so the names a telemetry
 * verifier may declare and the names a tap hook is synthesized for are one enumeration. The
 * binding read here is machine-written across the `generated/` seam from that table and held
 * byte-equal by the seam gate (`tests/it/seam_bindings_current.rs`).
 *
 * The widened annotation stays: `tapHookRows` looks up an author-supplied event name, which
 * the generated literal's own narrow key type would refuse.
 */
export const TELEMETRY_EVENT_HOOKS: Readonly<Record<string, { readonly event: string; readonly matcher: string }>> =
  TAP_EVENT_HOOKS;

/**
 * Every documented `.mcp.json` server transport — the closed set a server entry's `type`
 * is drawn from (code.claude.com/docs/en/mcp, retrieved 2026-07-15). `stdio` is the
 * default when `type` is absent; `streamable-http` is the MCP spec's own name for `http`,
 * accepted as an alias so configurations copied from server docs work unchanged; `sse` is
 * documented but deprecated; `ws` is the WebSocket transport. The update ritual when the
 * docs add a transport is to re-fetch and extend this set, never to re-derive from memory.
 */
const DOCUMENTED_MCP_TRANSPORTS = ["stdio", "http", "streamable-http", "sse", "ws"] as const;

/**
 * The default contract for `mcpServer` — Anthropic's documented `.mcp.json` contract
 * (code.claude.com/docs/en/mcp, retrieved 2026-07-15). A server surfaces at `mcpServers.*`,
 * keyed by name, its transport-specific fields folded into the member. The one decidable,
 * cited property that holds across every transport is `type`: a value outside the
 * documented set is a transport Claude Code cannot honor, so the strictest documented
 * profile is that a present `type` names one temper's cited docs carry. An absent `type`
 * passes that clause.
 *
 * The per-transport requirements gate as `when` clauses: a `stdio` server needs a
 * `command`, and a remote server (`http`, `streamable-http`, `sse`, or `ws`) needs a
 * `url`. The guards read `type` as Claude Code does — absent is `stdio`, the documented
 * default {@link McpServer.type} cites, a built-in fact of the `mcp-server` kind's format
 * (`src/builtin_kind.rs`) — so an entry with no `type` is judged a stdio server, and one
 * carrying only a `url` draws the stdio `command` finding rather than passing as remote.
 */
export const mcpServerDefaultContract: readonly Clause[] = [
  clause(enumOf("type", DOCUMENTED_MCP_TRANSPORTS), {
    severity: "required",
    guidance:
      "A server's `type` names its transport; a value outside the documented set is one Claude Code cannot honor. Absent reads as `stdio`, the documented default. If this is a newly-documented transport, re-fetch code.claude.com/docs/en/mcp and extend temper's cited set rather than working around the finding.",
    cite: "https://code.claude.com/docs/en/mcp (retrieved 2026-07-15)",
  }),
  when(enumOf("type", ["stdio"]), [
    clause(required("command"), {
      severity: "required",
      guidance:
        "A stdio server must specify a `command` — the executable path and arguments to run the server process. Without it, Claude Code cannot start the server. An entry with no `type` is a stdio server, as Claude Code reads it, so this fires there too: a server reached at a `url` needs its remote `type` (`http`, `sse`, or `ws`) declared.",
      cite: "https://code.claude.com/docs/en/mcp#transport-options (retrieved 2026-07-15)",
    }),
  ], {
    severity: "required",
    guidance:
      "Where a server's transport is `stdio` — the default an entry with no `type` reads as — the body below holds the field a local process requires: the command that starts it.",
    cite: "https://code.claude.com/docs/en/mcp#transport-options (retrieved 2026-07-15)",
  }),
  when(enumOf("type", ["http", "streamable-http", "sse", "ws"]), [
    clause(required("url"), {
      severity: "required",
      guidance:
        "A remote server (http, streamable-http, sse, or ws transport) must specify a `url` — the endpoint to connect to. Without it, Claude Code cannot establish the connection.",
      cite: "https://code.claude.com/docs/en/mcp#transport-options (retrieved 2026-07-15)",
    }),
  ], {
    severity: "required",
    guidance:
      "Where a server's transport is remote (`http`, `streamable-http`, `sse` or `ws`), the body below holds the field every remote transport requires: the endpoint URL.",
    cite: "https://code.claude.com/docs/en/mcp#transport-options (retrieved 2026-07-15)",
  }),
];
