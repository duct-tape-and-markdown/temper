# Cascade's tenets as a cited kind, not requirements

75a6e2af rules temper#91: a principle that nodes rest on and no member fills is a kind the consumer declares, which nodes cite by a mention in their words, not a requirement. 9df44c09 retires `fill: "edges"`; derive files that removal from the spec diff. This record is only the demonstration against Cascade's case (Jwcjwc12/cascade b7b9303, `.temper/standards/standard.ts` `standardRequirements`; read-only, so demonstrate in temper's tests as vocabulary_consumers.rs does).

Acceptance:
- **new:** Cascade's standards with each tenet as a consumer-declared `tenet` kind composed in a host, and each invariant's `why` citing its tenets by mention instead of `serves`. Emit succeeds, the topic renders the citation from the tenet, and check reports no `requirement.count` finding for any tenet.
- **new:** an invariant citing a tenet that is not composed refuses at emit, naming the dangling mention.
