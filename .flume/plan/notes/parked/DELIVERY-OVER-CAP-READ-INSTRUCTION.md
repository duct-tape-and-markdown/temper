# DELIVERY-OVER-CAP-READ-INSTRUCTION: parked, superseded by the parts ruling

The entry builds the read-instruction answer to the additionalContext cap
(38669145). specs/distribution.md, "Per shell touch", What attaches, as this
tree holds it (a65e29f4), replaces that ruling: a rule over the cap splits
at its top-level headings into whole parts; a call attaches whole rules and
parts in order within the cap; what remains is owed and the next Bash or
Grep call in that context attaches the next of it, whatever it touched,
each part's line naming it ("part 2 of 3"); a native load settles the
debt. A read instruction survives only for a single section over the cap.

So two of the three tests[] encode the rejected ruling:
- "a rule that would cross the cap attaches as a read instruction naming
  its file" - under the spec it attaches as parts, or is owed.
- "a rule attached as a read instruction is held afterwards" - the spec no
  longer says a read-instructed section makes the rule held; a part-split
  rule is held only once wholly delivered or natively loaded.
The acceptance ("the cap ruling holds") points at the new ruling, so the
entry's tests and its acceptance contradict each other. Building either way
would invent intent.

Re-derive from the current clause, likely as: (1) split an over-cap body at
top-level headings into whole parts with "part N of M" lines; (2) owed debt
per session+agent in the held-set file, drained first on every Bash/Grep
call, cleared by InstructionsLoaded and PostCompact; (3) the single-section
backstop read instruction, and whether that section's rule is then held
(the spec is silent; the old "held, since that read loads it" reasoning
still applies but is no longer stated).

Current code (src/deliver.rs `attach`, ~line 99-121): stops at the first
rule that would cross reporter::ADDITIONAL_CONTEXT_CAP and leaves it unheld.
No code change this tick.
