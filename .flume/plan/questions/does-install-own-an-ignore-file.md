# Does install own the ignore entries that keep the workspace's per-machine files out of git?

Driver: inbox 2026-11-28-install-leaves-the-tap-log-trackable (temper 0.0.27, confirmed at a6d569ea: `src/install.rs` writes no ignore file). After `install --yes`, `.temper/tap.jsonl` and 388 files under `.temper/node_modules/` are untracked and none is ignored. This repo and agent-posture both ignore them by hand.

`specs/model/pipeline.md`, "Telemetry", says the log is "per-machine, uncommitted", and `specs/model/adoption.md`, "Install", says install "installs the tool whole". Neither section says who keeps the log or the dependency tree out of git, and none of install's placements is an ignore file. PROTOCOL ("Questions are raised per class") files no entry for a product behavior the spec does not carry.

Recommendation: install owns `.temper/.gitignore`, a workspace-local file naming `tap.jsonl` and `node_modules/`. It never edits the consumer's root `.gitignore`, which install does not own (the format-preserving rule in "Install"), and a re-run leaves it byte-identical. The strongest objection: it is a placement no lock row justifies, the first file install writes outside the lock's grounding, so the section has to name it as part of "installs the tool whole" rather than as a placement.

Ruling lands in `adoption.md`, "Install" (and names the log's uncommitted status as install's to hold in "Telemetry"). The entry follows that edit.
