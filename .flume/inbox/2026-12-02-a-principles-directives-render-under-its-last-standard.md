# A principle's entailed directives render under its last standard's heading

`.claude/skills/engineering/fix-ships-its-test.md` (dogfood re-emit, 5e56945b): the principle is held through one standard, and its topic is `standard({ invariants: [inv], after: [...] })`. The page renders the principle, then `## <standard>`, then the two `after` directives. Those directives are the principle's (distribution.md: `after` places the directives an invariant entails beneath it), but they follow the standard's `##` heading, so a reader takes them as the standard's. Markdown can't return to the parent level without a heading, so a standard composed a heading beneath its principle has to come last.

Acceptance:
- **new:** in a standard topic, a principle's standards render after the directives `after` places beneath it;
- **kept:** a principle with no standards renders byte for byte as before;
- **kept:** a standard is still composed once, a heading beneath its principle.
