<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# The `hook` kind

Counsel (built-in):

keep a handler's `type` among `command`/`http`/`mcp_tool`/`prompt`/`agent`; a `command` handler needs a `command`, an `http` handler a `url`; the `matcher` filters tool-scoped events and is inert on events that carry no tool (`UserPromptSubmit`, `Stop`, and their siblings).

## Locus

Each member is its own document, at:

- `.claude/settings.json`

## Clauses

The program binds no clauses over it, so the default contract temper ships for it holds its members:

- `enum` on `event` (required, built-in)
