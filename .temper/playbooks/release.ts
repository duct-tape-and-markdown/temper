import { direct, doc, orient, playbook, procedure, sectionOf } from "@dtmd/temper/patterns";

/**
 * Cutting a temper version. The rule loads on the version homes and the changelog and
 * carries what binds every cut; the cut itself is a procedure topic, since a rule holds no
 * procedure.
 */
export const playbook_release = playbook({
  name: "release",
  description:
    "Invoke this skill first when you are about to cut a temper release: bump the version in Cargo.toml or sdk/package.json, curate CHANGELOG.md for a version, or tag and publish. It holds the cut step by step, from the changelog to the npm lock sync. Not for any other change, including edits to CHANGELOG.md's Unreleased section.",
  trigger: {
    paths: [
      "Cargo.toml",
      "sdk/package.json",
      "sdk/package-lock.json",
      ".temper/package-lock.json",
      ".github/workflows/release.yml",
      "CHANGELOG.md",
      "docs/MIGRATING-*.md",
    ],
  },
  facts: doc(
    sectionOf(
      "Release — cutting a temper version",
      orient(
        "about",
        `A release is interactive, never a build tick. The versioning policy is
\`specs/distribution.md\`, "Versioning"; the release skill holds the cut. The tag is
the trigger and the published pair is the gate, not the local tree.`,
      ),
      sectionOf("Why the npm locks trail the tag", direct("locks", `The new platform packages do not exist on the registry until the release
publishes them, so \`npm install\` cannot resolve them before the cut's last step syncs them.
\`release.yml\` publishes with \`npm install\`, regenerating the lock on the
runner, so a lagging committed lock never blocks a release; the main gate
uses \`npm --prefix sdk ci\`, which fails \`EUSAGE\` on the mismatch. \`main\` is
red between the tag push and that sync, which is expected — a red \`main\` never blocks the
release, and a green release never proves \`main\`; reconcile both. **Never
hand-edit \`sdk/package-lock.json\`'s version fields** — a hand-bumped field
leaves the resolved pins stale. The same lag is why the bump is the
branch's last commit, after any loop run: the hooks' engine reaches
\`.temper\` through the SDK's own install, which refuses on a bumped tree,
while \`npm -C .temper ci\` still exits 0, so a tick worktree has no engine
and its guard hook refuses every write.`)),
      sectionOf("Standing constraints", direct("constraints", `- **\`0.1.0\` is the launch tag's to stake.** Interim cuts stay on \`0.0.x\`;
  the launch waits on \`specs/distribution.md\`'s launch gate.
- **The publish holds no registry secret.** Each package trusts
  \`release.yml\` on this repo as its publisher, and the job authenticates by
  OIDC (\`id-token: write\`). A new package needs its trusted publisher set on
  npmjs.com before its first tag; an E404 on \`PUT\` means that link is
  missing or names another workflow.`)),
    ),
  ),
  topics: [
    {
      name: "cut",
      when: "cutting a release, from the changelog draft to the synced npm locks",
      prose: procedure({
        title: "The cut, in order",
        outcome: "the published pair installs from the registry and round-trips, and both npm locks name the new engines.",
        steps: [
          `**Mine the draft.** \`pnpm changelog\` prints an \`[Unreleased]\` draft from
   the \`build:\` commits since the last recorded version, breaks first. It is
   raw material, never pasted as is.`,
          `**Curate.** Fold it into \`CHANGELOG.md\` as \`## [X.Y.Z] — <date>\` in the
   \`public-prose\` register: \`### Upgrading\` and \`### Breaking\` lead, then
   Added / Changed / Fixed. Drop internal refactors and test work. A break
   the draft missed (a body with no \`BREAKING:\` line) is still a break —
   read the bodies of anything touching the CLI, the SDK surface, the lock
   or addresses.`,
          `**Migration note.** If the entry has \`### Breaking\`, write
   \`docs/MIGRATING-X.Y.Z.md\`: each break before and after, opening with a
   link to the note before it.`,
          `**Bump the version in every home together** — a partial bump fails the
   gate:
   - \`Cargo.toml\`, the version \`temper --version\` reports;
   - \`sdk/package.json\`, its own \`version\` **and** the
     \`optionalDependencies\` engine pins (\`@dtmd/temper-<platform>\`).`,
          `**Re-emit every committed lock.** Each lock records the engine version
   that wrote it, so the bump moves them: \`cargo run -- emit\` for this
   repo's \`.temper/\`, and the shipped example with the recipe its
   byte-compare test prints on failure. CI's \`emit --frozen\` plus
   \`git diff --exit-code\` fails any lock left behind.`,
          `**Gates green**: \`cargo test\`, \`cargo clippy --all-targets -- -D
   warnings\`, \`cargo fmt --all --check\`, \`pnpm --dir sdk test\`,
   \`cargo run -- check\`.`,
          `**Commit \`chore(release): cut X.Y.Z\`**, with the cut's net code
   growth in its body (\`git diff --shortstat vPREV -- src sdk/src\`), so
   growth no feature explains shows at every cut. Tag \`vX.Y.Z\` and push
   \`main\` and the tag. The tag push publishes (\`release.yml\`).`,
          `**Watch the release run.** The cut is shipped only when its smoke job —
   installing the published pair from the registry and round-tripping
   \`install\` → \`emit\` → \`check\` — is green. Green build jobs and provenance
   do not prove the pair works together.`,
          `**Sync both npm locks** once the engines are live: \`npm --prefix sdk
   install\` and \`npm --prefix .temper install\` (\`.temper/\` links \`../sdk\`,
   so its lock records the same engine pins), commit \`chore(release): sync
   the npm locks to X.Y.Z\`. Live means \`npm view\` returns X.Y.Z for each
   engine: an install against a lagging registry writes an engine entry
   with no \`version\`, which passes over an existing \`node_modules\` and
   fails every fresh \`npm ci\`.`,
        ],
        check: "the release run's registry smoke job is green and `npm view` returns X.Y.Z for each engine.",
      }),
    },
  ],
});
