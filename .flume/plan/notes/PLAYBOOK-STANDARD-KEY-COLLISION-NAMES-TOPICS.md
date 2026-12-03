# PLAYBOOK-STANDARD-KEY-COLLISION-NAMES-TOPICS

Shipped: `playbook()` (sdk/src/playbook.ts, `hostedKeys`) refuses at compose
the first kind+key shared between the area's typed facts and any standard,
or between two standards, naming both holders ("the area's facts and topic
`x`", "topic `a` and topic `b`"). Keys are never rewritten.

Observed, not taken:
- The pointer directive the playbook itself adds (`direct("pointer", …)`)
  shares the same key space. A fact or standard keyed `directive pointer`
  still surfaces only as emit's raw uniqueMap throw. Small follow-up if
  plan wants it named.
- A key repeated inside one standard reports "topic `x` twice", since
  `doc()` refuses only duplicate section keys, not duplicate node keys.
- flume's program (39 `direct("1", …)` calls per the entry's notes) now
  refuses at compose with both topic names instead of at emit; it needed
  distinct keys either way. Not exercised here: no such program is in tree.
