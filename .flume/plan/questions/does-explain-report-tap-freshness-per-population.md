# Does the field strand state a tap population that went silent while another kept recording?

Driver: inbox 2026-11-30-a-silent-tap-goes-unnoticed. From 2026-09-23 to 2026-11-30 no linked-worktree session reached `.temper/tap.jsonl` (tick worktrees lacked `.temper/node_modules`, so each tap hook failed at `command -v`), and the main checkout's sessions kept the log growing.

`specs/model/pipeline.md`, "Telemetry", has the reader state an absence only for "no records where the lock declares tap registrations", meaning an empty log. `specs/model/contract.md`, "Read verbs", says the bare overview lists kinds, requirements and patterns and says nothing about the tap. Neither section names a population (primary checkout against linked worktrees), a record's age, or a "declared window". The window would have to be declared somewhere, and no declaration surface carries one. PROTOCOL ("Questions are raised per class") files no entry for a product behavior the spec does not carry.

Two answers fit:

- **(a) The bare overview states each population's last-record age** (primary, linked worktrees) and narrates a population silent past a window as a finding. The window is a telemetry-declaration option with a default.
- **(b) Generalize the existing absence rule.** The reader states absence per population the record distinguishes, not per log, with no window: it shows the last record's age and leaves judging the age to the reader.

Recommendation: (b). It extends the one absence rule "Telemetry" already carries instead of adding a declared knob, and the age alone would have shown the two-month gap. The strongest objection: without a threshold nothing is called a finding, so a busy narration can bury the line. Both keep the tap advisory and out of `check`'s exit code.

Ruling lands in `pipeline.md`, "Telemetry" (the absence rule), and `contract.md`, "Read verbs" (where the overview shows it). The entry follows that edit.
