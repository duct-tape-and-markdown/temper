# Does the flat-tree Tell reach `src/bundled_reference/`?

The flat-tree page gained a decidable Tell this range: "a directory under
`src/`". One exists: `src/bundled_reference/SKILL.md`, the plugin skill
`bundle.rs:71` embeds with `include_str!`. It holds an asset, not a module.
`tests/it/bundle.rs` holds it byte-equal to the SDK's reference emit.

Two readings fit the page:

- **The rule is about modules.** The page's rule is "`src/` is a flat module
  list". An embedded asset directory splits no module, so the Tell is
  over-broad and should say "a module directory under `src/`".
- **The Tell is literal.** Then the asset moves out of `src/`. Build's fence
  is `src/**`, `tests/**`, `sdk/**`. A top-level home (for example `assets/`)
  needs a fence amendment and a check that the crate's packaging includes it.
  A home under `sdk/` couples the Rust crate's sources to the npm tree.

**Needed:** a human ruling. Either edit the Tell in the `.temper/` source
for the engineering skill, or amend the fence and let plan file the move.

**Waiting on this ruling:** a test that holds flat-tree, so the invariant
stops reporting `invariant.deny.held` and the dogfood can hold it through
that test (as fix-ships-its-test is held through the judge). The module
reading makes the test "no `.rs` file below `src/`'s top level", which
today's tree passes (a pin); the literal reading makes it "no directory
under `src/`", which waits on the asset move. Plan files the test once the
Tell says which.

**Recommended:** narrow the Tell to module directories. An `include_str!`
asset beside the module that embeds it is the plainest home, and moving it
buys no flatness in the module list.
