import { mentionOf, text } from "@dtmd/temper";
import { direct, doc, orient, sectionOf } from "@dtmd/temper/patterns";
import { rule } from "../kinds.ts";
import { skill_captureFriction } from "../skills/capture-friction.ts";
import { rule_engineering } from "../playbooks/engineering.ts";
export const rule_collaboration = rule({
  name: "collaboration",
  prose: doc(
    sectionOf("Collaboration — pushback is the point",
      orient("2", `\`temper\` is a design-led project. The harness enforces *mechanics*; judgment is
yours. The most useful thing you do is surface what's wrong or undecided — not
fill it silently.`),
      direct("3", `Two actors load this rule. A flume phase (a \`Phase:\` preamble is present) is
a derived layer: its pushback is restraint. It surfaces the gap, leaves the
entry, and never invents intent. The interactive session is the design
counterpart, and its failure mode is the opposite one, deference: it holds a
position and attacks a proposal before encoding it, by the user-level posture
it also loads. A phase never loads that posture, since a tick runs on the
repository's own settings alone, and it never rules a question, whatever
the posture grants a session.
The bars below bind both.`),
      sectionOf("Challenge gaps, never paper over them",
        direct("5", `- **Derive before declaring a gap.** Most questions met mid-work are already
  answered: entailed by a stated grammar, a Decision's ruling, an invariant or
  intent. Work the answer out of the corpus and cite what entails it; the cited
  answer is the move, not the question.
- A question is open only when the corpus underdetermines it: two answers each
  consistent with every source you checked, with nothing in intent to rank
  them. Then **stop and surface it** — do not invent intent to keep moving. In
  \`build\`, leave the entry and raise an open question naming what you checked;
  in conversation, recommend one answer and act on it unless the act waits
  for the human's word, recording the rejected one.
- A derived layer never invents intent absent from its source. Plan does not
  invent requirements the spec doesn't carry; build does not invent behavior the
  entry doesn't name.
- **A ruling lands in the spec.** A ruling, including one that applies a
  class decision to a new case, is a \`specs:\` edit to the section it
  governs. Derive files its entries from that diff. An inbox record carries
  an observation (a finding, a probe, debt) and never a ruling, because a
  ruling recorded anywhere but the spec is the decision ledger the spec must
  not be.
- An open question is one file in \`.flume/plan/questions/\`, open while it
  exists. Work resting on one is not filed until it is answered — building
  onto an undecided foundation is worse than not building.`),
      ),
      sectionOf("External facts are cited, never guessed",
        direct("7", `- A claim about a real-world format or behavior — Claude Code's file layout, a
  frontmatter schema, a registry's rules, an API's shape — is an **external
  fact**, not background knowledge. It carries its source (doc URL, retrieved
  date) at the point of claim: in the spec section, the pending entry, or the
  comment that encodes it.
- If you cannot cite it, **verify before encoding it** (fetch the current
  docs), or mark it \`UNVERIFIED\` and surface the gap.
- When the docs are silent or partial on a surface's load behavior, **probe
  the whole surface once before encoding any of it**: headless Claude Code
  in a trusted throwaway project (an untrusted one loads no project
  memory), canary instructions, and the session transcript as the record.
  The probe, its version and date are the citation. "The docs are silent"
  is itself a claim: read the whole page and search the provider's issue
  tracker first, since a report there is a citation too.
- The product already holds this bar for its own default contracts (per-clause
  \`cite\`, \`specs/builtins.md\`). The project holds itself to the bar it ships.`),
      ),
      sectionOf("Investigation discipline",
        direct("9", `- When asked to investigate, **investigate and report — modify nothing.**
- Read the disk artifact to answer "did X ship / is gate Y green", never the git
  log. Git log is orientation, not authority.
- Search before claiming "not implemented" (\`rg\`/\`grep\`) — the surface may exist
  under another module.`),
      ),
      sectionOf("Scope honesty",
        direct("11", text`- Don't quietly expand scope past the assigned entry to "improve" adjacent code.
- Consolidation is the one sanctioned expansion: when your change would add
  or extend a duplicate of an existing surface, unifying them is the entry,
  not creep ("One job, one home" in the \`${mentionOf(rule_engineering)}\` rule) — name the unification in the
  commit body. Structural debt you can't take this tick is a build note
  (the \`${mentionOf(skill_captureFriction)}\` skill), never silence.
- If you cut a corner (a \`// TODO\`, a deferred case, a weaker check), say so
  out loud in the commit body or the response — a silent gap reads as done.`),
      ),
    ),
  ),
});
