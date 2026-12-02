import { mentionOf, text } from "@dtmd/temper";
import {
  doc,
  invariantOf,
  orient,
  playbook,
  procedure,
  procedureAddress,
  sectionOf,
  standard,
  summaryOf,
} from "@dtmd/temper/patterns";
import { skill_blindReview } from "../skills/blind-review.ts";

const serves = "root/requirement/design-standard";

// The disciplines a ruling holds to. Each is held by the read of the ruling; where a
// procedure restores it, its fix edge names that procedure.
const disciplines = [
  invariantOf({
    key: "neighbors-named",
    title: "A new surface names its neighbors",
    rule: "Before a new surface, name the existing surfaces that might already do its job: verbs, kinds, patterns, hooks.",
    why: "A second home for one job is the defect a design most often ships.",
    tell: "a design that adds a verb, kind, pattern, hook or skill and names nothing it extends or replaces",
    held: { review: "the read of the design" },
    fix: procedureAddress("design", "check-the-neighbors"),
    serves,
  }),
  invariantOf({
    key: "paused-thread-parked",
    title: "A paused thread is parked",
    rule: "A design that opens a deeper layer parks the paused thread in the working-context ledger, naming what it still owes, before following the new one.",
    tell: "a ruling that lands a deeper layer while the thread above it owes points no ledger entry names",
    held: { review: "the read of the ledger at session open" },
    fix: procedureAddress("design", "park-a-thread"),
    serves,
  }),
  invariantOf({
    key: "ruling-carries-every-point",
    title: "A ruling carries every point its conversation settled",
    rule: "A ruling carries every point its design conversation settled: list them and check each against the spec text before committing.",
    tell: "a point the conversation settled that the committed spec text omits",
    held: { review: "the read of the ruling against its conversation" },
    fix: procedureAddress("design", "land-a-ruling"),
    serves,
  }),
  invariantOf({
    key: "ruling-lands-where-it-governs",
    title: "A ruling lands where it governs",
    rule: "A ruling lands in the section it governs, one ruling per `specs:` commit, with its why and any rejected alternative in the commit body, and deletes its question file in the same commit.",
    tell: "a `specs:` commit carrying two rulings, a ruling outside the section it changes, or a question file that outlives its ruling",
    held: { review: "the read of the `specs:` commit" },
    fix: procedureAddress("design", "land-a-ruling"),
    serves,
  }),
  invariantOf({
    key: "runtime-claims-cited",
    title: "A runtime claim is cited",
    rule: "A claim about a tool's runtime behavior carries a doc cite or a probe with its version, never memory.",
    tell: "a claim about Claude Code, npm, git or an API with no URL, retrieval date or probe beside it",
    held: { review: "the read of the claim" },
    serves,
  }),
] as const;

/**
 * How design lands in the corpus, as one playbook. The rule carries the disciplines'
 * summary and loads when a session reads a spec, which a ruling always does before it edits
 * one; the disciplines are a standard topic, each procedure a topic the skill routes to.
 */
export const playbook_design = playbook({
  name: "design",
  description:
    "How a design lands in this repository's spec corpus: deriving before declaring a gap, checking existing surfaces before adding one, parking a paused thread, and landing a ruling. Use before editing specs/, ruling an open question, or starting a design that may add a surface.",
  trigger: { paths: ["specs/**"] },
  satisfies: { rule: ["design-standard"] },
  facts: doc(
    sectionOf(
      "Design",
      orient(
        "about",
        `How a design lands in \`specs/\`. Each line is a discipline the corpus has paid
for; the design skill holds the disciplines whole and the procedure that restores each.`,
      ),
      summaryOf("disciplines", disciplines),
    ),
  ),
  // Editing a spec needs the design skill in context first: the rule above
  // arrives on a read, the skill's procedures only when invoked.
  attachments: { precondition: {} },
  topics: [
    {
      name: "disciplines",
      when: "a ruling, a new surface or a runtime claim is about to land in specs/",
      prose: standard({ title: "Design disciplines", invariants: disciplines }),
    },
    {
      name: "check-the-neighbors",
      when: "starting a design that may add a verb, kind, pattern, hook or skill",
      prose: procedure({
        title: "Check the neighbors",
        before: [orient("lead", `Before designing a new surface, find what already does part of its job.`)],
        outcome: "each surface that touches the job is named, with whether the design extends it, replaces it, or does a different job.",
        steps: [
          `Name the job in one sentence, in the reader's terms ("tell the agent what is
   contracted near its change"), not the mechanism ("a generated skill").`,
          `List the surfaces that touch that job: the CLI verbs (\`temper --help\`, then
   \`temper explain\` for what a harness declares), the built-in kinds and
   patterns (\`sdk/src/patterns.ts\`, \`specs/builtins.md\`), the hooks temper
   places, and the rulings that shaped the area (\`git log -S\` or
   \`git log -L\` on the job's nouns and sections under \`specs/\`).`,
          {
            do: `For each one, say whether the new design extends it, replaces it, or does a
   different job. "Extends" is the default.`,
            why: "a new surface beside an existing one needs a stated reason, recorded as the rejected alternative.",
          },
          {
            do: text`Brief any blind review with this list (the \`${mentionOf(skill_blindReview)}\` skill, its
   neighbors step).`,
            why: "a reviewer who can't read the repo can't see a duplicate you didn't name.",
          },
        ],
        check: "the design's rejected alternatives name every neighbor it does not extend.",
      }),
    },
    {
      name: "park-a-thread",
      when: "a design pass opens a deeper layer you are about to follow",
      prose: procedure({
        title: "Park a thread",
        before: [
          orient(
            "lead",
            `Design here runs depth-first: a closer look at one surface often exposes a
missing layer under it, and following that layer is the right move. Keep the
way back.`,
          ),
        ],
        outcome: "the paused thread has a ledger entry naming what it owes, and lands with every owed point.",
        steps: [
          `Before following the new layer, add an entry under "Parked" in
   the working-context ledger (outside this repo; \`CLAUDE.local.md\` names where): the paused thread's decision or spec section, what it
   still owes (named points, not "finish it"), and the condition that resumes
   it.`,
          `Follow the new layer.`,
          `On the way back, start from that entry: re-read the conversation or decision
   it names, and carry every owed point into the ruling (\`land-a-ruling.md\`).
   Delete the entry when the thread lands.`,
        ],
        check: "no ledger entry names a thread whose ruling has landed.",
      }),
    },
    {
      name: "land-a-ruling",
      when: "writing a ruling or decision into specs/, or deleting a question file",
      prose: procedure({
        title: "Land a ruling",
        outcome: "one `specs:` commit carries the ruling in the section it governs, with its why and rejected alternatives in the body.",
        steps: [
          `Derive first. Most questions are already answered by the spec, a past
   ruling (\`git log\` on the section), an invariant or intent: cite what settles it. A question is open
   only when two answers fit every source and nothing ranks them.`,
          `Hold a position and state the strongest real objection to it, including
   when the proposal is John's or a peer's.`,
          `List what the design conversation settled. Check each point against the text
   you are about to commit; a point the text omits never ships.`,
          `Write the ruling into the spec section it governs, in the present tense: the
   rule, the failure it prevents, and any rejected alternative that still
   binds. The story stays out of the spec. A ruling that changes a parked thread updates its ledger entry.`,
          `Delete the question file in the same commit, between plan ticks (check
   \`pnpm flume status\` and the loop log for a running plan slice).`,
          `Run \`cargo run -- check .\`, commit one ruling as \`specs: …\` with the why
   and every rejected alternative in the body, and push under the ship lock. Wake
   \`plan-derive\` so the ruling becomes entries.`,
        ],
        check: "`cargo run -- check .` is green and the commit touches one spec section's ruling.",
      }),
    },
  ],
});
