---
# temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file.
paths: ["**/.claude/rules/**/*.md"]
---
## Requirements

- `design-standard`: a design landing in specs/ meets one standard naming the disciplines a ruling holds to, loaded when a spec is read
  Satisfied by `rule:design`.
- `engineering-standard`: code entering src/, tests/, benches/ or sdk/ meets one standard naming the invariants it must hold, each with its tell and its holder, loaded when that code is read
  Satisfied by `rule:engineering`.