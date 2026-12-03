<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# The tree stays flat

The tree stays flat: `src/` is a flat module list, and a split lands as a new flat module.

The evidence-backed modern practice for this size class is flat-over-nested:
"even comparatively large lists are easier to understand at a glance than even
small trees," and tree structure deteriorates where flat lists cannot (matklad,
"Large Rust Workspaces", retrieved 2026-07-17). Directories are not adopted ahead
of a genuine multi-crate need, which no part of the tree has.

**Tell:** a module directory under `src/`: a `.rs` file below its top level. An asset a module embeds (`bundled_reference/`) splits no module.

**Held by:** the flat-tree pin.
