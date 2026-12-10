# How does the kernel find or finish the reference pattern's members without naming them?

engineering.md "Dependencies run one way": "the kernel never reaches a pattern",
and a fact the kernel must lower or judge for a layer above it "rides the member
as data". The reference pattern (sdk/src/reference.ts) is reached by name or
call at four sites where member data alone does not settle the shape:

- sdk/src/emit.ts:1283 calls withReference(program). That is a harness-wide pass: it resolves the routing rule's `paths` over every member and adds the command tool to settings.
- src/check.rs:356 declared_temper_skill finds the lock's skill row named bundle::REFERENCE_SKILL_NAME and prints that name in the finding pointer.
- src/install.rs:4193/:4254 refuses a lifted skill named `temper`, because the default patterns' reference will claim that name. The lift runs before any SDK member exists.
  Its refusal message (:789) spells the reference's projection `.claude/skills/temper/`.
- src/bundle.rs:57 owns REFERENCE_SKILL_NAME and ships the reference skill as the plugin's product. It also spells the plugin layout itself (`skills/<name>/SKILL.md` at :157, `hooks/hooks.json`, `SessionStart`).

Fork: (a) the kernel exposes a generic hook that a pattern's members carry as
data, such as a deferred field resolved against the harness or a lock datum
marking a member's role, and emit, check and install read the hook; (b) emit,
install and bundle are the verbs that ship the default harness, so they sit at
the pattern layer and may name it, and "Dependencies run one way" says so.

Recommended: (a) for emit and check, since both run on every adopter's program.
Hold (b) open for install and bundle, which exist only to produce or ship the
default harness. Rejected: a per-site answer, because the same name is spelled
at all four sites. The ruling is a sentence in "Dependencies run one way" (or in
specs/distribution.md for the verbs).

Once this fork is answered and SDK-ROOT-DROPS-THE-REFERENCE-PATTERN ships,
the SDK half of "Dependencies run one way" is decidable: a test over
`sdk/src` import specifiers (no kernel module imports `patterns`,
`playbook` or `reference`) holds it on the ladder's test rung instead of
the sweep's read. emit.ts:46 is the one live edge it would red on today.
The Rust tree has no pattern modules; provider literals stay the read's.

Holder weighed (probed 2026-12-10, tsc 5.9.3, scratch copy): tsc project
references (a core and a patterns composite project over the flat `src/`)
refuse a kernel import of a pattern module (TS6307/TS6059), red today at
emit.ts:46 and index.ts's root re-exports, and with those gone `dist/src/`
is unchanged. Each form still keeps the patterns list by hand; neither
separates face from kernel. References add only the compiler rung, at the
cost of `tsc -b`, two tsconfigs and an unprobed test project. Lean: the
specifier test (flume's `tests/harnessRunner.test.ts` precedent), unless a
layer rule appears that a specifier scan cannot express.
