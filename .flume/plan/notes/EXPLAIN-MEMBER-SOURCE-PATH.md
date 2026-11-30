# EXPLAIN-MEMBER-SOURCE-PATH shipped; how the SDK learns the declaring module

No authoring API change. `kind.ts`'s one member constructor records
`Member.declaredIn`: the `file:` URL of the first stack frame outside the
SDK's own module directory, read off V8 structured call sites. A member
built through a pattern or built-in constructor is attributed to the
authored module that called it (gate hooks -> `harness.ts`). A member made
by an author's own helper module is attributed to the helper, not to the
module that calls it: "declaring" here means the module whose code ran the
constructor.

Lock: `[[declaration.member_source]]` (member address, source_path).
Absolute in the payload, made harness-relative at emit like the typecheck
project. Rows come from the program's own members only. The SDK-synthesized
guidance rules are excluded because no authored module declares them.

`explain` adds a source strand in `explain_target` beside the prose and
load strands, not inside `explain()`, so `explain()`'s 18-arg signature did
not grow. The strand is absent when the lock has no row (a lock emitted
before this change). Bare, `member:` and `kind:name` spellings all resolve.

Fallout: builtin lock unchanged (the fixture tool's row is stripped by
`without_fixture_typecheck_rows`). The example lock and the gauntlet
snapshot were re-emitted. The pipe test now compares seams with
member_sources normalized, since its program and the test declare from
different modules.

Human half: `.temper/lock.toml` gains member_source rows on the next
`temper emit .temper`. The dry-run reports 1 emitted.
