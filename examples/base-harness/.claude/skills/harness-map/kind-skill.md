<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# The `skill` kind

Counsel (built-in):

a skill reaches context in two steps: its `description` is listed from session start, and its body loads only when the skill is invoked — by `/name`, or by Claude matching the description — so the description carries the trigger and the body the procedure. A `paths` list withholds even the listing until Read, Write or Edit touches a matching file, and supporting files load only when the body sends Claude to one. Set `disable-model-invocation: true` for side-effectful workflows you want to time yourself — it drops the description from context too, so only `/name` loads the skill; `user-invocable: false` for background knowledge that is not a command. Prefer gerund or noun-phrase names (`processing-pdfs`, `pdf-processing`) over vague ones (`helper`, `utils`); `metadata` is the sanctioned home for versioning — there is no top-level `version` field.

## Locus

Each member is its own document, at:

- `**/.claude/skills/*/SKILL.md`

## Clauses

- `required` on `name` (required, built-in)
- `min-len` on `name` (required, built-in)
- `allowed-chars` on `name` (required, built-in)
- `max-len` on `name` (required, built-in)
- `shape` on `name` (required, built-in)
- `deny` on `name` (required, built-in)
- `name-matches-dir` (required, built-in)
- `required` on `description` (required, built-in)
- `min-len` on `description` (required, built-in)
- `max-len` on `description` (required, built-in)
- `shape` on `description` (required, built-in)
- `max-len` on `compatibility` (required, built-in)
- `extent` (advisory, built-in)
- `forbidden-keys` (required, built-in)
- `glob-valid` on `paths` (required, built-in)
- `mention-reachable` on `paths` (advisory, built-in)

## Requirements

- `governance` (a member of this kind fills it) — read [requirement-governance.md](requirement-governance.md).
- `operations` (declared over this kind; a member of this kind fills it) — read [requirement-operations.md](requirement-operations.md).
