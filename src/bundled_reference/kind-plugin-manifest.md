<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# The `plugin-manifest` kind

Counsel (built-in):

leave `version` unset while iterating, so the commit SHA drives updates and users are not stranded on a stale pin; set it once the plugin has a release cycle, and bump it every time — pushing commits without bumping is a no-op. Reach for `defaultEnabled: false` when the plugin costs money or scope on load.

## Locus

Each member is its own document, at:

- `.claude-plugin/plugin.json`

## Clauses

- `required` on `name` (required, built-in)
- `min-len` on `name` (required, built-in)
- `allowed-chars` on `name` (required, built-in)
- `forbidden-keys` (required, built-in)
- `type` on `keywords` (required, built-in)
- `type` on `skills` (required, built-in)
- `type` on `commands` (required, built-in)
- `type` on `agents` (required, built-in)
- `type` on `hooks` (required, built-in)
- `type` on `mcpServers` (required, built-in)
- `type` on `lspServers` (required, built-in)
- `type` on `outputStyles` (required, built-in)
- `type` on `workflows` (required, built-in)
- `type` on `experimental` (required, built-in)
- `optional` on `$schema` (required, built-in)
- `optional` on `displayName` (required, built-in)
- `optional` on `version` (required, built-in)
- `optional` on `description` (required, built-in)
- `optional` on `author` (required, built-in)
- `optional` on `homepage` (required, built-in)
- `optional` on `repository` (required, built-in)
- `optional` on `license` (required, built-in)
- `optional` on `keywords` (required, built-in)
- `optional` on `metadata` (required, built-in)
- `optional` on `icon` (required, built-in)
- `optional` on `documentationUrl` (required, built-in)
- `optional` on `supportUrl` (required, built-in)
- `optional` on `privacyPolicyUrl` (required, built-in)
- `optional` on `termsOfServiceUrl` (required, built-in)
- `optional` on `engines` (required, built-in)
- `optional` on `network` (required, built-in)
- `optional` on `types` (required, built-in)
- `optional` on `defaultEnabled` (required, built-in)
- `optional` on `skills` (required, built-in)
- `optional` on `commands` (required, built-in)
- `optional` on `agents` (required, built-in)
- `optional` on `hooks` (required, built-in)
- `optional` on `mcpServers` (required, built-in)
- `optional` on `outputStyles` (required, built-in)
- `optional` on `lspServers` (required, built-in)
- `optional` on `workflows` (required, built-in)
- `optional` on `experimental` (required, built-in)
- `optional` on `userConfig` (required, built-in)
- `optional` on `channels` (required, built-in)
- `optional` on `dependencies` (required, built-in)
- `optional` on `themes` (required, built-in)
- `optional` on `monitors` (required, built-in)
- `optional` on `settings` (required, built-in)
- `closed-keys` (required, built-in)
