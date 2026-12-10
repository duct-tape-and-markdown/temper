# The dependency direction's import half is decidable, and a sweep read past a live edge

Observed on main at abcdca7a.

The engineering rule's "Dependencies run one way" is held by nothing, so
plan-sweep holds it by reading modules. This run, plan-sweep took 5 ticks
for $24.71, against $18.44 for 20 build ticks. The costliest sweep ticks read
whole modules: single reads over 60k characters (declarations.ts, emit.ts,
kind.ts, kind.rs, read.rs), with about 145k tokens of context carried on
each of 99 turns.

The rule has two halves, and they differ:

- **Imports, in the SDK.** The rule names the layers by module: face
  `builtins` and `claude-code`, patterns `patterns`, `playbook` and
  `reference`, and `generated/` as the boundary. "Does a kernel module
  import a pattern module" is a question over import specifiers, so it is
  decidable. The narration section's ladder ("every check lives at the most
  deterministic layer that can express it") puts that half on a test. The
  Rust tree has no pattern modules, so the import half is SDK-only.
- **Provider literals.** It is not decidable at usable precision. A probe
  matched the face's string constants and lock kind names exactly against
  the Rust kernel's code literals and found 46 sites. Most of them are
  temper's own words that collide with a provider name: `"tool"`,
  `"type"`, `"path"`, `"requirement"`, and `"block"` as a dial mode. A pin
  would need an allowlist, and an allowlist is the judgment again.

Live import edges today (`rg 'from "\./(patterns|playbook|reference)' sdk/src`):

- `sdk/src/emit.ts:46` imports `withReference` from `reference.js`, and
  `emit()` (:1281) applies it to every program. The kernel reaches the
  reference pattern. The sweep's rotation lists emit.ts as covered, and no
  entry or note names this edge.
- `sdk/src/index.ts:130-132` re-exports `reference`, `ReferenceInit` and
  `Playbook` from the root. SDK-ROOT-DROPS-THE-REFERENCE-PATTERN carries
  this one, parked on the dogfood's import.

A test over the import specifiers would hold the import half once both
edges move. It would also have caught the emit.ts edge without reading the
module.
