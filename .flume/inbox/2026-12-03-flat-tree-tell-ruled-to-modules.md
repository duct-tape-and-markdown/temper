# flat-tree's tell is ruled: module directories only

The question flat-tree-tell-vs-bundled-reference-dir is ruled the module way. The tell now reads "a module directory under `src/`: a `.rs` file below its top level", and the `bundled_reference/` asset stays where it is. The test that 2026-12-02-flat-tree-has-no-check asked for can be filed now.

Acceptance:
- **kept:** a test that fails naming the path when a `.rs` file sits below `src/`'s top level. Today's tree passes it, so it is a pin.
