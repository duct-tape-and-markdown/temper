import { span } from "@dtmd/temper";
import { file } from "@dtmd/temper/claude-code";
import { playbook } from "@dtmd/temper/patterns";

/**
 * How design lands in the corpus, as one playbook. The rule carries the disciplines as
 * standing facts and loads when a session reads a spec, which a ruling always does before
 * it edits one; each procedure is a topic the skill routes to.
 */
const topic = (name: string, when: string) => ({
  name,
  when,
  prose: file(import.meta.url, `./design/${name}.md`),
});

export const playbook_design = playbook({
  name: "design",
  description:
    "How a design lands in this repository's spec corpus: deriving before declaring a gap, checking existing surfaces before adding one, parking a paused thread, and landing a ruling. Use before editing specs/, ruling an open question, or starting a design that may add a surface.",
  trigger: { paths: ["specs/**"] },
  facts: span(`# Design

How a design lands in \`specs/\`. Each line is a discipline the corpus has paid
for; the design skill holds its procedure.

- Before a new surface, name the existing surfaces that might already do its job
  (verbs, kinds, patterns, hooks). A second home for one job is the defect a
  design most often ships.
- A design that opens a deeper layer parks the paused thread in the working-context ledger,
  naming what it still owes, before following the new one.
- A ruling carries every point its design conversation settled: list them and
  check each against the spec text before committing.
- A ruling lands in the section it governs, one ruling per \`specs:\` commit,
  with its why and any rejected alternative in the commit body, and deletes
  its question file in the same commit.
- A claim about a tool's runtime behavior carries a doc cite or a probe with its
  version, never memory.`),
  // Editing a spec needs the design skill in context first (0124): the rule above
  // arrives on a read, the skill's procedures only when invoked.
  attachments: { precondition: {} },
  topics: [
    topic("check-the-neighbors", "starting a design that may add a verb, kind, pattern, hook or skill"),
    topic("park-a-thread", "a design pass opens a deeper layer you are about to follow"),
    topic("land-a-ruling", "writing a ruling or decision into specs/, or deleting a question file"),
  ],
});
