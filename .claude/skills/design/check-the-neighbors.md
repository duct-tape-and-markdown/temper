<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# Check the neighbors

Before designing a new surface, find what already does part of its job.

1. Name the job in one sentence, in the reader's terms ("tell the agent what is
   contracted near its change"), not the mechanism ("a generated skill").

2. List the surfaces that touch that job: the CLI verbs (`temper --help`, then
   `temper explain` for what a harness declares), the built-in kinds and
   patterns (`sdk/src/patterns.ts`, `specs/builtins.md`), the hooks temper
   places, and the rulings that shaped the area (`git log -S` or
   `git log -L` on the job's nouns and sections under `specs/`).

3. For each one, say whether the new design extends it, replaces it, or does a
   different job. "Extends" is the default. A new surface beside an existing
   one needs a stated reason, recorded as the rejected alternative.

4. Brief any blind review with this list (the `blind-review` skill, "The
   neighbors"). A reviewer who can't read the repo can't see a duplicate you
   didn't name.
