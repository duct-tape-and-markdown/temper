# Intent

`temper` is a type system for the documents that program agents. A harness —
the customization layer of a coding agent: skills, rules, memory files, hooks,
permissions, MCP servers, settings — is a codebase, and its primary author is
increasingly the agent itself. temper treats it as one: a typed model the
author composes and compiles, with a gate that checks the result against a
declared contract. The model reaches inside the documents: a kind may declare
its body's layout, so a spec's laws and invariants are typed, addressable,
contracted members — content under the gate, not prose beside it.

This file is the why and the cross-cutting invariants; the model is `model/`
— eight nouns in three files; history lives in git, commit bodies and tags.

## The problem

A malformed harness fails silently at runtime: a skill that never triggers, a
rule that fails to load, a hook command that resolves to nothing, drift nobody
noticed. The author learns of the failure from the agent's behavior, not from
an error message. temper moves that failure to author-time, the way a type
checker does, and earns soundness the same way: it checks the harness against
a contract its author declared — never against the tool's taste.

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

The product is the SDK — the typed surface the harness is composed from — and
the gate that surface earns: because the model is declared, malformed config
is caught at author-time, not discovered in the agent's output. Agents are
demonstrably poor at self-authoring harness artifacts unprompted, so the gate
catches the structural failures they most commonly commit, and each clause's
guidance channel delivers best practice at the moment of failure — to the
author who needs it most and retains it least. The human sets the contract;
the agent authors under it; temper holds the line between them.

`rulesync` makes a harness portable; marketplaces distribute artifacts;
temper makes it correct — downstream of both, checking what you installed.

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

## Who it serves

In order: an agent changing a harness, including an unattended build loop
that works behind a write fence and cannot regenerate the harness; the
author at an interactive session; the projects that use temper; and a
stranger trying it on an existing harness, or reading the repository. A
ruling names which of these it serves and how that user works. A case from
a consumer that no longer exists, or from a shape one project is trying
out, is a probe, not a user.

A ruling rests on how the host runs, and a ruling that contradicts it says
why. The runtime's mechanics are cited facts in their own homes: a path rule
loads on a read, never a search or a shell command, and a skill's body only
when invoked (`builtins.md`); a hook after the tool refuses nothing
(`distribution.md`). Practice is observed, and moves with the approach:
agents rarely invoke a skill from a pointer, and a build loop does not
regenerate the harness, so anything that goes stale on routine edits fires
on every pass.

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
