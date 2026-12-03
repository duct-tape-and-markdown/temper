# A directory word delivers a rule whose glob names only files inside it

Observed 2026-12-03, temper 0.0.34, primary checkout, live session.

A Bash call whose words included `sdk` (from `cd sdk && …`) delivered
`.claude/rules/release.md` (paths include `sdk/package.json`,
`sdk/package-lock.json`) and `.claude/rules/public-prose.md` (paths include
`sdk/README.md`), as well as `sdk.md` (`sdk/**/*.ts`).

distribution.md, "Per shell touch": a directory word touches a rule when it
names "a directory inside a glob's literal base", and "a search over a
directory wider than a rule's base … touches no rule". For a wildcard-free
glob such as `sdk/package.json`, the base is the file itself, and `sdk` is
wider than it. So release.md and public-prose.md should not have attached;
sdk.md should have (its base is `sdk`).

Suspected cause, unverified: the literal base of a wildcard-free glob is
computed as its parent directory. Cost: extra context, once per session per
rule. No missed delivery.
