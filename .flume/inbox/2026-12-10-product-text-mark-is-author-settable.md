# The admission exemption is an author-settable Member field (ship review)

Observed on main at bbcfccb8, reading the ship of
SDK-DECLARATIONS-READS-PATTERN-FACTS-OFF-THE-MEMBER (its build commit).

`specs/model/representation.md` ("nesting", the admission paragraph):
"a block type's admission is a check an untyped span cannot step around.
Text the product writes in full ... is not the corpus's prose and takes no
admission check."

Before the ship, the product's mark was the `PRODUCT_PROSE` WeakSet,
private to the SDK, so no author program could put a member in it. The
ship moves the mark onto the public `Member` type as
`readonly productText?: true` (sdk/src/kind.ts:672, exported from the
package root). declarations.ts:1455 exempts any member carrying it.
`readonly` doesn't stop an author from spreading
`{ ...rule(...), productText: true }` into `harness({ members })`, and that
untyped span then steps around admission. A mark no author could forge
became one any author can set: the same check, held lower.

The ship's own aim holds: the kernel (declarations.ts) must not import the
reference pattern to find the product's text. The spec is silent on where
the mark lives. It requires only that the author cannot set it. One shape
satisfies both: the kernel owns an unforgeable mark (a module-private
WeakSet in a kernel module, or an equivalent brand), exported to the
patterns but never from a public entry point, and the patterns mark their
members through it. Patterns depending on the kernel is the allowed
direction.

`Member.area` (kind.ts:670) went public in the same ship. Setting it by
hand only guards the author's own files, so it bypasses nothing, but it is
new public surface with no author case. Plan judges whether it follows
the same shape.

Pin owed: an author-built member spreading `productText: true` into a host
that declares admission, with an untyped body, still refuses at emit.
Kind: new behavior. The case is accepted on main today, so the test fails
at the base and is a tests[] line.

Who it serves: adopters relying on admission as a gate (cascade,
dotclaude, flume and temper type their bodies), for whom "untyped prose
refuses at emit" is the guarantee.
