# Where does a nested skill's `paths` match from?

**Section that should say:** `specs/builtins.md`, "The shipped kinds", the
skill bullet.

The rule bullet states that a nested rule's `paths` match against the
directory holding its `.claude/`, never the project root. The skill bullet
says a skill's `paths` gate its listing and that a nested skill loads once
Claude works in its subdirectory, but says nothing on where a nested skill's
`paths` match from. The skill docs (code.claude.com/docs/en/skills) are not
cited on it.

**What the code does now (ea3f7ad2):** `gate::read_beneath_homes` populates a
home only for kinds registering on-read-beneath (rules, memory), so
`graph::dead_registration` and the explain/provider-face judges match a nested
skill's `paths` from the project root.

**Two answers that both fit the corpus:** from the skill's subdirectory (the
rule's class, "a built-in reads as the runtime reads") or from the project
root. Which one the runtime does is an external fact: it needs a probe
(headless Claude Code, a nested skill whose `paths` name a file under its own
subdirectory, read that file, check the listing) or a doc cite.

**Recommendation:** probe, then land the answer in the skill bullet. If the
runtime matches from the subdirectory, the skill kind registers its home the
way rules do and the three judges follow with no new matcher.
