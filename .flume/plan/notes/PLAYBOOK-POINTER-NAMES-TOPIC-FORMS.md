# Playbook pointer names its topics' forms; invariant leaves split

Shipped both halves of temper#93. `PointerView` gains `forms` (each of
procedure, standard, prose once, in that order; `TopicForm` exported from
patterns), and `defaultPointer` names them. Wording chosen here, since the
spec fixes the nouns but not the sentence: "For a procedure or standard in
this area, use the `x` skill: it routes to one topic per procedure or
standard."; a plain-prose topic present makes the noun "other topic" (or
"topic" alone) and the tail "one file per topic". The user-only line keeps
"run" for procedures only and says "load" otherwise.

Observed, not fixed (scope):
- `playbook()`'s pattern-surface labels still say "the router to its
  procedures" and "the procedure for when ..." for every topic, standards
  included (sdk/src/playbook.ts, the `surfaces` list). Same defect class as
  the pointer; `explain` may print them.
- The `topics.length === 0` refusal says "declare its procedures".
- The shipped example's corpus topics are plain prose, so its rule now says
  "For a topic in this area" (re-emitted in this commit). The dogfood
  (`.temper`) re-emit moves 18 members and is the session's.
