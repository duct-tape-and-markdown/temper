<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# The `marketplace` kind

Counsel (built-in):

a relative-path `source` resolves against a *local copy* of the marketplace, so it silently fails to resolve for users who added the marketplace by direct URL to `marketplace.json` — only that one file is downloaded. Reach for `github`, `url`, or `npm` when the catalog is distributed by URL. Where a git source pins both `ref` and `sha`, the `sha` is the effective pin. A marketplace entry's `defaultEnabled` beats the same field in the plugin's own `plugin.json`, while `version` runs the other way — `plugin.json` wins.

## Locus

Each member is its own document, at:

- `.claude-plugin/marketplace.json`

## Clauses

- `required` on `name` (required, built-in)
- `min-len` on `name` (required, built-in)
- `allowed-chars` on `name` (required, built-in)
- `deny` on `name` (required, built-in)
- `required` on `owner` (required, built-in)
- `required` on `owner.name` (required, built-in)
- `required` on `plugins` (required, built-in)
- `required` on `plugins[*].name` (required, built-in)
- `required` on `plugins[*].source` (required, built-in)
- `when` (required, built-in)
- `when` (required, built-in)
- `when` (required, built-in)
- `when` (required, built-in)
- `when` (required, built-in)
