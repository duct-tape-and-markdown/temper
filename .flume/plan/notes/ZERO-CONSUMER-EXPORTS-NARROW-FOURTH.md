# Two of the five named items have an outside consumer and stay pub

Landed: `kind::Primitive::key` deleted; `install::guard`, `install::LayoutGuard`
(and its `read`) narrowed to module-private.

Not narrowed, because the entry's premise doesn't match the tree:

- `drift::PathClaimRow` is the element type of `pub fn path_claims_from_doc`
  (drift.rs:5645). Integration tests (`tests/it/tool_kind.rs:183`,
  `tests/it/typed_body.rs:177,275`) call that function and read
  `.member`/`.source_path` off the rows. Narrowing the type to `pub(crate)`
  trips `private_interfaces` under `-D warnings`. The tests count as the
  consumer the section requires.
- `install::GuardedLocus` is the `loci` parameter type of
  `pub fn shell_edge_findings` (install.rs:2156), which
  `tests/it/install.rs:6519` calls. Same lint, same outcome.

The sweep's whole-word grep for a type name misses a type that a public
function's signature exposes. To find a consumer, grep for the type and for
every pub fn that takes or returns it.
