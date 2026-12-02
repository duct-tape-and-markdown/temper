<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# The cut, in order

**Done means:** the published pair installs from the registry and round-trips, and both npm locks name the new engines.

1. **Mine the draft.** `pnpm changelog` prints an `[Unreleased]` draft from
   the `build:` commits since the last recorded version, breaks first. It is
   raw material, never pasted as is.
2. **Curate.** Fold it into `CHANGELOG.md` as `## [X.Y.Z] — <date>` in the
   `public-prose` register: `### Upgrading` and `### Breaking` lead, then
   Added / Changed / Fixed. Drop internal refactors and test work. A break
   the draft missed (a body with no `BREAKING:` line) is still a break —
   read the bodies of anything touching the CLI, the SDK surface, the lock
   or addresses.
3. **Migration note.** If the entry has `### Breaking`, write
   `docs/MIGRATING-X.Y.Z.md`: each break before and after, opening with a
   link to the note before it.
4. **Bump the version in every home together** — a partial bump fails the
   gate:
   - `Cargo.toml`, the version `temper --version` reports;
   - `sdk/package.json`, its own `version` **and** the
     `optionalDependencies` engine pins (`@dtmd/temper-<platform>`).
5. **Re-emit every committed lock.** Each lock records the engine version
   that wrote it, so the bump moves them: `cargo run -- emit` for this
   repo's `.temper/`, and the shipped example with the recipe its
   byte-compare test prints on failure. CI's `emit --frozen` plus
   `git diff --exit-code` fails any lock left behind.
6. **Gates green**: `cargo test`, `cargo clippy --all-targets -- -D
   warnings`, `cargo fmt --all --check`, `pnpm --dir sdk test`,
   `cargo run -- check`.
7. **Commit `chore(release): cut X.Y.Z`**, with the cut's net code
   growth in its body (`git diff --shortstat vPREV -- src sdk/src`), so
   growth no feature explains shows at every cut. Tag `vX.Y.Z` and push
   `main` and the tag. The tag push publishes (`release.yml`).
8. **Watch the release run.** The cut is shipped only when its smoke job —
   installing the published pair from the registry and round-tripping
   `install` → `emit` → `check` — is green. Green build jobs and provenance
   do not prove the pair works together.
9. **Sync both npm locks** once the engines are live: `npm --prefix sdk
   install` and `npm --prefix .temper install` (`.temper/` links `../sdk`,
   so its lock records the same engine pins), commit `chore(release): sync
   the npm locks to X.Y.Z`. Live means `npm view` returns X.Y.Z for each
   engine: an install against a lagging registry writes an engine entry
   with no `version`, which passes over an existing `node_modules` and
   fails every fresh `npm ci`.

**Check:** the release run's registry smoke job is green and `npm view` returns X.Y.Z for each engine.
