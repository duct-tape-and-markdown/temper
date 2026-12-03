---
# temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file.
paths: ["Cargo.toml","sdk/package.json","sdk/package-lock.json",".temper/package-lock.json",".github/workflows/release.yml","CHANGELOG.md","docs/MIGRATING-*.md"]
---
# Release — cutting a temper version

A release is interactive, never a build tick. The versioning policy is
`specs/distribution.md`, "Versioning"; the release skill holds the cut. The tag is
the trigger and the published pair is the gate, not the local tree.

## Why the npm locks trail the tag

The new platform packages do not exist on the registry until the release
publishes them, so `npm install` cannot resolve them before the cut's last step syncs them.
`release.yml` publishes with `npm install`, regenerating the lock on the
runner, so a lagging committed lock never blocks a release; the main gate
uses `npm --prefix sdk ci`, which fails `EUSAGE` on the mismatch. `main` is
red between the tag push and that sync, which is expected — a red `main` never blocks the
release, and a green release never proves `main`; reconcile both. **Never
hand-edit `sdk/package-lock.json`'s version fields** — a hand-bumped field
leaves the resolved pins stale. The same lag is why the bump is the
branch's last commit, after any loop run: on a bumped tree the harness's
`npm -C .temper ci` exits 0 having installed no engine, since its SDK is a
`file:` link whose engine pins its lock does not hold, so a tick worktree's
guard hook refuses every write.

## Standing constraints

- **`0.1.0` is the launch tag's to stake.** Interim cuts stay on `0.0.x`;
  the launch waits on `specs/distribution.md`'s launch gate.
- **The publish holds no registry secret.** Each package trusts
  `release.yml` on this repo as its publisher, and the job authenticates by
  OIDC (`id-token: write`). A new package needs its trusted publisher set on
  npmjs.com before its first tag; an E404 on `PUT` means that link is
  missing or names another workflow.

For a procedure in this area, use the `release` skill: it routes to one topic per procedure.
