# Migrating to 0.0.29

**This note covers `0.0.28` to `0.0.29` and nothing earlier.** For the
upgrade before it, read [`MIGRATING-0.0.28.md`](MIGRATING-0.0.28.md).

## 1. `check` fails over an empty or missing path

`temper check` used to exit 0 when its path held no member, or did not
exist at all. A CI step pointed at the wrong directory passed without
checking anything. Both cases now fail:

| What the path is | 0.0.28 | 0.0.29 | Finding |
| --- | --- | --- | --- |
| A root with at least one member | as judged | as judged | none new |
| An existing root with no member | 0 | 1 | `harness.empty` |
| A path that does not exist | 0 | 66 (`EX_NOINPUT`) | `harness.missing` |

Before (0.0.28), over an empty directory:

```
$ temper check --harness empty --reporter github
::notice title=coverage.checked::harness: checked 0 members across 21 kinds: ...
$ echo $?
0
```

After (0.0.29):

```
$ temper check --harness empty --reporter github
::notice title=coverage.checked::harness: checked 0 members across 21 kinds: ...
::error title=harness.empty::empty: no member to check under `empty`: a verdict over nothing would read as a clean pass. Point `check` at the root that holds the harness (its `.claude/`, `CLAUDE.md` or `.temper/`)
$ echo $?
1

$ temper check --harness nope --reporter github
::error title=harness.missing::nope: `nope` does not exist, so there is no harness to check
$ echo $?
66
```

What to do:

- **A step that now fails with `harness.empty` or `harness.missing`** was
  checking nothing. Point it at the directory that holds the harness: the
  one with `.claude/`, `CLAUDE.md` or `.temper/`.
- **A script that branches on the exit code** reads 66 as "the path does
  not exist" and 1 as "`check` ran and failed". An existing root with no
  member is a failed check, so it exits 1, not 66.
- **The `SessionStart` hook needs no change.** `--reporter session-start`
  shows either finding to the session and still exits 0.

## 2. Re-emit

The lock records the engine that wrote it, so a 0.0.29 `check` over a
lock 0.0.28 wrote reports a `root.engine-matches` advisory naming both
versions. It is a warning, so the exit code does not change unless you
run with `--deny-advisories`.

Run `temper emit .temper` and commit the lock. The re-emit changes only
the lock's engine stamp; no projection moves.

## 3. Changed `paths` guidance

The shipped guidance on `paths` gates comes with the 0.0.29 engine, so no
re-emit is involved. It now says a simple single-file shell read
(`cat <path>`, `sed -n <range> <path>`) opens a path-gated member, while a
pipeline or a search opens none.

You see the new wording on the help line of a
`rule.mention-reachable.paths` or `skill.mention-reachable.paths` finding,
in the default terminal reporter (output from 0.0.29, condensed):

```
rule.mention-reachable.paths

  ! `style`'s `paths` glob `src/**` is not in the `paths` gate of the member it mentions, `skill:standards` (`docs/**`), so the mention can fire where that member cannot be invoked
  help: severity: advisory
        artifact: style
        A mention of a gated member is actionable only where that member can be invoked. ...
        ... A file tool (read, edit, write) opens a path gate, and so does a simple shell read of one matching file (`cat <path>`, `sed -n <range> <path>`); a pipeline (`cat <path> | head`) and a search (`grep … <path>`) open ...
```

`temper explain kind:rule` and `temper explain kind:skill` list the
clause (`rule.mention-reachable.paths`, `skill.mention-reachable.paths`)
without its guidance text.
