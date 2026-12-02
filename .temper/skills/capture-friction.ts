import { mentionOf, text } from "@dtmd/temper";
import { direct, doc, orient, sectionOf } from "@dtmd/temper/patterns";
import { skill } from "../kinds.ts";
import { topic_oneJobOneHome } from "../playbooks/engineering.ts";
export const skill_captureFriction = skill({
  name: "capture-friction",
  description:
    "Use when this tick or session hit real, disproportionately costly friction with the harness (a pitfall it could have warned about, a slow gate, missing operational knowledge), or touched structural debt it can't fix right now (a duplicate surface, a hand-roll a sanctioned crate already covers). Files one terse note to .flume/friction/ or a build note under .flume/plan/notes/ in the documented format — exceptional, never a duty; most ticks file nothing.",
  prose: doc(
    sectionOf("Capture friction or structural debt",
      direct("2", `Two channels, one skill. Check the target first — never re-file a capture
that is already there.`),
      direct("3", `**The bar: exceptional, never a duty.** Most ticks and sessions file nothing.
A capture names something you actually hit or touched this tick, with its
actual cost — never speculative, never a substitute for finishing the job.`),
      sectionOf("Friction — `.flume/friction/<phase>-<slug>.md`",
        direct("5", `A pitfall the harness could have warned about, a disproportionately slow
process, missing operational knowledge, or a gate firing on a false positive
— the test is recurrence × cost: something the next tick would likely hit
too. Three parts: \`## Symptom\`, \`## Cost this tick\`, \`## Suggested fix\`. A
fix you can ground in a named invariant may carry an apply-ready diff. The
channel is gitignored; the inbox slice routes each note.`),
      ),
      sectionOf("Structural debt — a build note, `.flume/plan/notes/<TAG>.md`",
        direct("7", text`A second implementation of one job, a hand-roll a sanctioned crate covers,
scaffolding copied once more (the engineering playbook's \`${mentionOf(topic_oneJobOneHome)}\` topic) — debt you
touched but could not fix in your entry's scope. Consolidation inside your
own entry's surface needs no note. A build tick writes only the note its own
tag names; outside a build tick, the same finding is an inbox record,
\`.flume/inbox/<YYYY-MM-DD>-<slug>.md\`.`),
      ),
    ),
  ),
  satisfies: ["friction-capture-procedure"],
});
