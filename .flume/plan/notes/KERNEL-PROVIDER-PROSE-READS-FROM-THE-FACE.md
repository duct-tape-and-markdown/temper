# Kernel provider prose reads from the face

Shipped as named. `builtin_kind` now holds `RUNTIME_NAME` ("Claude Code"),
`RUNTIME_AGENT` ("Claude"), and the three cited facts that moved there:
`DEFAULT_INSTRUCTION_FILES_ASSUMPTION` (from kind.rs) and
`NON_PORTABLE_YAML_GUIDANCE` and `REJECTED_COLLECTION_GUIDANCE` (from compose.rs).
compose, drift, kind and read now interpolate those constants. Output bytes are
unchanged, and the six pins plus the full suite pass.

Observed, not taken:
- The name is still a single constant, not a per-provider table. A second provider
  would turn `RUNTIME_NAME` and `RUNTIME_AGENT` into rows of the provider's data set.
  They are spelled once now, so that move is local.
- Other kernel modules probably still spell "Claude Code" in finding prose. Only these
  four were in scope, and install.rs:5094 is a test assertion. An `rg '"[^"]*Claude'
  src/` sweep outside builtin* would list any that remain.
