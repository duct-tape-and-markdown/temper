<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# A seam gate reads what the real writer wrote

A seam gate reads what the real writer wrote.

A gate whose claim is "the two sides of a seam agree" proves nothing when both
sides come from the same hand: a writer's bytes compared against its own prior
bytes pin self-agreement, and a reader driven over hand-authored rows re-authors
the writer's vocabulary by the tester's hand. A shipped release paid for this
when a wire label serialized in one spelling and read in another passed both.

**Tell:** an agreement test fed hand-authored rows.

**Held by:** real-writer seam tests (`builtin_lock_frozen.rs` is the shape).

**An agreement gate drives the real writer's output through the real reader**:
the actual producer runs and the actual consumer decodes what it wrote, however
much cheaper the hermetic fixture would be (`tests/it/builtin_lock_frozen.rs` is
the shape: a live SDK emit, decoded by the engine reader).

**The scope is agreement claims, only.** Refusal and shape tests keep their
hand-authored input: a real writer cannot produce the malformed row a reader's
refusal is tested on. A hand fixture is the tool for "the reader refuses X", never
for "writer and reader agree".
