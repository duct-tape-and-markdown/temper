import { blocks } from "@dtmd/temper";
import { direct, orient } from "@dtmd/temper/patterns";
import { skill } from "../kinds.ts";
export const skill_blindReview = skill({
  name: "blind-review",
  description:
    "Use when a design, a set of names, or a proposal needs a fresh read not anchored on this session's reasoning — before encoding something the session argued itself into, or to test how a stranger reads it. Briefs a fresh agent from primary sources and a self-written definition, withholds the session's own answer, and reads the divergence as the finding.",
  prose: blocks(
    orient("1", `# Blind review`),
    direct("2", `A blind review gets a reading of a design, a set of names, or a proposal
that is not anchored on this session's reasoning. A reviewer handed your
conclusion tends to hand it back confirmed. Use one when the session is about
to encode something it argued itself into, or when the real question is how a
stranger would read it.`),
    orient("3", `## Brief`),
    orient("4", `The brief is the reviewer's only context, so it carries the whole setup:`),
    direct("5", `1. **Primary sources, not ours.** Point the reviewer at the external facts it
   should read itself: the current Claude Code docs pages, by URL. Tell it
   not to read the repository, since its docs may be stale and the point is a
   fresh read.
2. **A fresh definition.** Write what temper is in your own words, current as
   of today, in one or two paragraphs. Never paste or link the repo's README
   or spec as the definition.
3. **The unit, never your answer.** Give the one thing under review: the base
   pattern, the bare names, the proposal. Withhold your variations, your
   ranking and your preferred names. They are what you are testing.
4. **The neighbors.** Name the existing surfaces that might already do the
   unit's job (verbs, kinds, patterns, hooks), one line each on what they
   do. Ask whether the unit duplicates any of them. A reviewer who can't
   read the repo can't see a duplicate you didn't name, and a new surface
   beside an existing one is the defect a blind read most often misses.
5. **Questions that can disagree with you.** Ask whether the unit is right,
   what varies, what to prioritize, what to call it, and where it breaks.
   Avoid any question whose only good answer is yes.
6. **Evidence rules.** Ask for a doc URL on every runtime claim, and for
   UNVERIFIED on anything the docs do not settle. Set a length cap.`),
    orient("6", `## Read the result`),
    direct("7", `- Where it agrees with you, note it as independent confirmation.
- Where it diverges, the divergence is the finding. Weigh it on its
  evidence, never on whose idea it was.
- Its UNVERIFIED marks are a list of facts to cite before anything is built
  on them.
- A result that only restates your brief means the brief leaked your answer.
  Re-brief.`),
    orient("8", `## Variants`),
    direct("9", `- **Name test.** Give bare names plus a one-paragraph definition. Ask the
  reviewer to guess each meaning and flag confusion. A guess that diverges
  from the real meaning is the rename evidence.
- **Pattern review.** Give the base unit and ask for its axes, its uses
  ranked, a name and its risks.`),
  ),
});
