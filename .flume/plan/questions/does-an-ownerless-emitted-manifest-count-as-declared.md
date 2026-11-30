# Is a manifest emit writes with no owning member declared at its locus?

Driver: inbox 2026-11-28-fresh-install-trips-its-own-settings-advisory (temper 0.0.27, confirmed at a6d569ea). A fresh `install --yes` with no `.claude/settings.json` emits one holding the default patterns' gate hooks, and the scaffold (`src/install.rs`, `scaffold`) declares no `settings` member. The next `check` raises `root.locus-declared` on it. Install's first output is a finding against itself, which `specs/model/adoption.md`, "Install" ("places what that lock justifies") rules out.

Two answers fit every source:

- **(a) The scaffold declares a `settings` member** whenever the program will emit `.claude/settings.json`, as the lift already does for a pre-existing file. The record asks for this, so the file is a member that re-emit maintains and guard binds.
- **(b) `locus-declared` reads the lock's provenance rows.** `specs/model/pipeline.md`, "The lock", already sanctions "each registration entry emit renders into a manifest no member owns". A manifest the lock fingerprints that way is declared, for every program and not only a scaffolded one.

Recommendation: (b), with (a) left to the author. The ownerless manifest is a state the spec names, and a check that flags emit's own sanctioned output is the defect. (a) fixes only the scaffold, so a hand-written program that composes `defaultPatterns()` and no settings member trips the same advisory. The strongest objection to (b): an ownerless manifest's non-registration keys have no author, so guard can't bind them as a member's. Drift still fingerprints the entries.

Ruling lands in `specs/model/contract.md` (locus-declared) or `adoption.md`, "Install". The entry follows once that edit lands.
