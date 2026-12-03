---
# temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file.
name: "release"
description: "Invoke this skill first when you are about to cut a temper release: bump the version in Cargo.toml or sdk/package.json, curate CHANGELOG.md for a version, or tag and publish. It holds the cut step by step, from the changelog to the npm lock sync. Not for any other change, including edits to CHANGELOG.md's Unreleased section."
---
# release

- When cutting a release, from the changelog draft to the synced npm locks: read [cut](cut.md).
