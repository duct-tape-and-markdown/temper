# The skill kind's counsel should say to front-load a description's trigger

From portfolio-c9's comparison of temper's skill counsel with external skill-writing guidance (2026-11-30), narrowed to the part a doc backs. The skills docs (code.claude.com/docs/en/skills, "Skill descriptions are cut short", retrieved 2026-11-30): the listing "drops descriptions starting with the skills you invoke least", and "put the key use case first, since each entry's combined text is capped at 1,536 characters regardless of budget". The built-in skill counsel (`sdk/src/builtins.ts`, `skill` kind `guidance`) says the description "carries the trigger" but not where in it the trigger belongs.

`specs/builtins.md`, "Context cost is decidable", already cites the cap and the drop order for the advisories. The counsel is where an author learns what to do about them.

Acceptance:
- **new:** the skill kind's counsel says to lead the description with its distinctive trigger word or phrase, because the listing caps each entry and drops the least-used descriptions first, so words late in a description may never be seen. It is cited to the page above;
- **kept:** the counsel stays guidance, with no clause on description wording. Body leading words, completion criteria and the no-op test stay with the consumer, as craft.
