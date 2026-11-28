# A fresh represented install reports its own settings.json as undeclared

Probed 2026-11-28 with temper 0.0.27. In a fresh git repo holding only a README, a `CLAUDE.md` and one skill, `temper install --yes .` exits 0. Its emit reports `emitted manifest settings.json`, and install places the guard, session-start and post-tool-use hooks there. The next `temper check .` then raises `root.locus-declared` (advisory) on `.claude/settings.json`: "sits at the `settings` kind's governed locus but the lock declares no member for it". The scaffolded program declares no `settings` member. This repo's dogfood declares one by hand (`.temper/harness.ts`, `settings_project`), which is why the dogfood doesn't show it. agent-posture hit the same advisory on its first install.

`specs/model/adoption.md`: install "places what that lock justifies", and on a represented harness "a gate hook is a member the author owns". The scaffold writes a file that the lock it just wrote doesn't own, so install's first output is a finding against itself.

Acceptance:
- **new:** a fresh `install --yes` on a tree with no `.claude/settings.json` ends with a `check` that raises no `root.locus-declared` on `.claude/settings.json`;
- **new:** the scaffolded program declares the settings member that holds the placed gate hooks, so a re-emit maintains the file and `guard` binds it;
- **kept:** a pre-existing `settings.json` keeps its keys, order and formatting through the lift.
