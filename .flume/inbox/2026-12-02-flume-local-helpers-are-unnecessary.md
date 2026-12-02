# flume's local vocabulary helpers become unnecessary

flume #36 keeps three local helpers in `.temper/playbooks/engineering.ts` (origin/main 4132be2c), each commented with its temper gap: `say`/`note` pass `{ serves }` to `direct`/`orient` on every node (temper#87), and `invariant` wraps `invariantOf` only to keep `title` beside the node for the summary line `**<title>.** <rule>` (temper#86). Its typed playbook's pointer reports `directive.degree.serves` under a bound intent trace (temper#83).

Under the `specs/distribution.md` rulings "a node without serves takes its enclosing member's intent" and "a node carries the fields a summary reads", the same content needs no helper.

Acceptance, a demonstration in `tests/it/vocabulary_consumers.rs` over flume's engineering playbook content, with `intentTrace` bound and no local helper:
- **new:** `direct`/`orient` with no `serves` inside a playbook satisfying `engineering-posture` carry `serves` to it on their lock rows, and the pointer directive does too, so check reports no `directive.degree.serves`;
- **new:** the summary maps invariant nodes to `**<title>.** <rule>` from the node's own `title`;
- **new:** a node with an explicit `serves` keeps its own.
