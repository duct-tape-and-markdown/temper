# A node carries its summary fields; summaryOf takes a line expression

Shipped. `InvariantNode` now carries `title` and `rule`, `FactNode` its `claim`;
the derived `line` field is gone (it was a stored copy of `rule`/`claim`).
`summaryOf(key, nodes, line?)` writes each line from the node: the default is an
invariant's rule or a fact's claim, and a consumer writes another layout in one
expression, e.g. `(i) => \`**${i.title}.** ${i.rule}\``.

Reading of "no line-shape option": the rejected option named one layout
(`lead: "title"`). The optional per-node function names none, takes the nodes
themselves (so the summary stays derived, never authored strings), and is the
"one expression" the spec commit's body describes. If plan reads the function
as the rejected option, the alternative is consumers mapping nodes before the
call, which would need summaryOf to accept strings and so admit authored lines.

Dogfood: `.temper/playbooks/engineering.ts` and `design.ts` call
`summaryOf(key, nodes)` unchanged; the dry-run emit is unchanged (39 unchanged).
The dogfood's engineering summary still renders rule-only lines; switching it to
title-led is a harness `chore(harness):` change, not this tick's path.
