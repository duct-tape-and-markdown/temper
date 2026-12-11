# Intent

`temper` makes a project's back pressure explicit, lean and contracted. Back
pressure is the set of checks that refuse an agent's bad change and tell it
what to do instead: a failing test, a lint, a refused commit, a blocked
command. temper declares each such gate once (the rule it holds, the change it
judges, where in the agent's loop it runs, and the remedy it gives) and
compiles the declarations into the hooks and gates the agent actually hits. It
proves each gate is wired where it is placed, and it records each refusal.
Prose in the harness is a map to the gates: a rule names the gate that holds
it, and a rule with no gate says so.

This file is the why and the cross-cutting invariants; the model is `model/`
— eight nouns in three files; history lives in git, commit bodies and tags.

## Who it serves

In order:

1. An agent changing a project, which meets the gates, including an
   unattended loop that cannot regenerate the harness.
2. The operator who turns a failure the agent made into a gate.
3. The projects that use temper: temper itself, cascade and dotclaude.

A ruling names which of these it serves and how that user works. A case from
a consumer that no longer exists, or from a shape one project is trying out,
is a probe, not a user.

A ruling rests on how the host runs, and a ruling that contradicts it says
why. The runtime's mechanics are cited facts in their own homes: a path rule
loads on a read, never a search or a shell command, and a skill's body only
when invoked (`builtins.md`); a hook after the tool refuses nothing
(`distribution.md`). Practice is observed, and moves with the approach:
agents rarely invoke a skill from a pointer, and a build loop does not
regenerate the harness, so anything that goes stale on routine edits fires
on every pass.

## Good enough

- A failure seen once becomes a declared, placed gate in one short change.
- Every declared gate is proven wired at its placement.
- Every refusal tells the agent what to do next.
- temper's own surface is no larger than these four need.

Work that moves none of these is not worth doing here.

## The problem

A harness steers an agent mostly with prose, and prose is not reliably
followed. A path rule never loads for a shell command, a skill's description
does not make the agent invoke it, and a rule can state facts the code has
since contradicted with nothing noticing (observed). What changes an agent's
next move is a check that refuses the change and says why. Projects have such
checks (tests, linters, hooks), but they are spread across tools, wired by
hand, never proven to fire, and their refusals go unrecorded, so a failure
seen once recurs because nothing made it a check. temper gives those checks
one declaration, proves their wiring, and counts what they refuse; it checks
the gates against what their author declared, never against the tool's taste.

## The spine rule

**The engine ships no baked judgment.** Every opinion — every check whose
severity anyone could want to dial — is a clause in an overridable default
contract, adopted by import and overridden by composition. The only fixed
checks are well-formedness: the preconditions of checking at all
(`model/contract.md`). The rule binds the engine's own checks first.

## Invariants

1. **Declared, never mined.** An entity or relationship exists because an
   author declared it on a typed surface — a field, an edge, a mention, a
   syntax the target format itself executes. A declaration types a
   position — a heading, a slot, a fence — never a pattern within prose:
   matching is mining, and a check may read authored content but never
   derive model structure from it. The bound runs both ways: declaration
   is opt-in at every grain, and no check may demand declaration density.
   A shape may require the slots of the one piece of information its type
   represents (an invariant's holder, which may be an explicit none; a
   fact's source); that is the type, not density. A check demanding an
   edge beyond that information (every instruction tracing an intent,
   every member reached) demands density: it may ship for an author to
   bind, and no default binds it.
2. **Decidable only.** A check enters temper iff it is expressible in the
   closed predicate vocabulary. What cannot be decided is behavior, and
   behavior is delegated to a wired verifier, never guessed. A gate that
   guesses produces false positives, and a gate that cries wolf gets disabled.
3. **Verbatim prose; deterministic compile.** temper never rewords,
   synthesizes, or drops authored words. `emit` is byte-reproducible and
   mechanically double-checked; nondeterminism is detected, never trusted.
4. **Structure, never intent.** temper checks that the harness fills the
   declared contract. It never decides the harness is missing something
   nobody declared. Surface gaps; do not fill them.
5. **Gate, don't lint.** Where blocking is cheap — CI, the author's
   terminal — a failing contract hard-fails. At session start, where blocking
   a live session would be hostile, the verdict is surfaced for approval,
   never silently passed. Enforcement mode is author-declared per placement,
   and a shipped coverage clause enters advisory — escalation is the
   corpus's declared act, never the default's.
6. **Loud or nothing.** A failure temper can detect is an error message at
   author-time — no path silently degrades, deletes, reconciles, or emits
   over an unresolved input, and no read or lowering represents less than
   it was given: every authored span and every declared fact reaches a row,
   a projection, or a finding. The per-surface refusal clauses are
   instances of this rule; a surface without one is a gap, not a license.
7. **Read or written, never both.** Every governed path is exactly one of: a
   source temper reads, or a projection temper writes. No projection is read
   back for meaning; no source is regenerated; no file is part-authored,
   part-emitted.
8. **Guidance is delivered; judgment is the author's.** Beside the gate, a
   kind carries **guidance** for its members — the intent behind its shape,
   advisory and never a check — and temper delivers it where the author
   works, counsel rather than verdict. A primarily AI author receives it
   through what its environment runs: context the runtime loads (a
   path-scoped rule on first touch) and the output of the verbs it runs
   (`check`, `emit`, the compiler's own errors). Hover and `explain` serve
   the human reading over its shoulder; exposed is not delivered.
   What no predicate can decide (invariant 2) temper does not fake with a
   proxy (invariant 5); the quality judgment is the author's. A temper
   harness is primarily AI-authored, so the author renders that judgment
   continuously, as a byproduct of building and maintaining the surface —
   the verifier invariant 2 delegates behavior to is, first, the author
   itself. The gate holds the decidable floor; guidance carries the intent;
   the author verifies above it.

## Positioning

The product is the gate declaration, made on the SDK's typed surface, and the
proof that each declared gate is wired. A rule the harness states earns its
tokens only when something holds it; temper makes the holder explicit, places
it, and shows a rule that has none. Agents follow handed prose unreliably and
answer a refusal that names its remedy (observed), so temper invests in the
refusal. The human sets the gates; the agent works under them; temper holds
the line between them.

`rulesync` makes a harness portable; marketplaces distribute artifacts;
temper makes it push back — downstream of both.

## Mechanism and default

temper is a **mechanism** for contracting and checking intent across a
harness, in three layers, each built on the last: a harness's members
declare contracts with each other, so intent is organized; the contracts are
checked as a typed program, so an agent's change stays in line with what is
already there; and the typed program is the source of truth the harness is
generated from. The mechanism's claim holds by construction: a change
passes the check or it does not.

temper also ships a **default harness**, its opinion of how a harness is
shaped. The default is a hypothesis about agent performance, judged by
measurement, never by argument. The aim beneath both is harness
performance: the quality of the work, and token efficiency, time to
delivery and ease of use beside it. temper is public work that represents
its author, and its repository and docs are held to that.

## The bar for change

- The mechanism changes only for a contract it cannot express, shown by a
  real harness that needs it.
- The default changes only on evidence that agents behave differently under
  the change.
- An alarm stays quiet on routine work. A finding that fires on edits a
  user is meant to make is a defect, however loud it is meant to be.
- A break is taken when it is worth it, saying why and what to do by hand.
  temper is never held to maintaining what is already in place.
- No evidence, no landing: a ruling with no current user's case behind it
  is parked, whoever holds the delegation to rule.

## The honest bound

"Good harness" is not provable, and temper never pretends it is. What is
provable is conformance to a declared contract, so that is all temper
asserts. The undecidable remainder — does this skill trigger well, does this
tool work — is delegated: a requirement's prose carries the intent, its
verifier names the test; execution (CI, evals) judges it, never temper.

## Self-hosting

temper is built by an agentic pipeline, and it gates the harness that builds
it. The bound is two greens on temper's own harness: conformance to the
contract its assembly attaches, and that contract's admissibility. The plugin
a stranger installs is the one that gates this repo; no separate finish line.

## The corpus

Evergreen with a stable center: continuously reconciled against code, the
kernel nouns (`model/`) its stable core — a kernel change is a deliberate
ceremony, one ruling per `specs:` commit, never an incidental edit.
Structure, budgets, ceremony: `process/spec-system.md`.
