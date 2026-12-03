# EMBEDDED-VALUE-MENTION-SPELLS-ITS-ADDRESS-ONCE

Shipped as the interface states: `mentionOf(host, value, options?)` overloads beside
`mentionOf(member, options?)` in sdk/src/prose.ts, address
`nestedAddress(memberAddress(host), value.kind, value.key)`, display `value.key`.
No new export was needed. CHANGELOG.md not touched: the tick brief forbids a changelog
line, overriding the entry's files list.

Observed: the embedded form displays the value's key (`tenet-13`), so the Cascade
fixture still overrides `display` by spread (`{ ...mentionOf(claude, value), display:
\`tenet ${number}\` }`) to keep its rendered "tenet 13" pins. A consumer whose display
differs from the key spells the display by hand. If that recurs, the candidates are a
`display` option on MentionOptions or a kind-declared display hook (like `render`);
neither was asked for here.

mentionOf does not check that the host composes the value: that stays emit's
resolution, so the dangling-tenet fixture still refuses at emit by address.
