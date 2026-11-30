# EXPLAIN-PATTERNS: pattern rows reach the lock; explain narrates pattern:<id>

Shipped: `[[declaration.pattern]]` (id, title, area lines, members as
`[[declaration.pattern.members]]` with member address + surface), written by
the SDK's `patternRows` off `pattern-origin.ts`'s `patternUnits` (now the one
grouping home; reference.ts consumes it, `patternOf` retired). `explain
pattern:<id>` resolves only by the qualified spelling; a bare pattern id is
NotFound. EXPLAIN-OVERVIEW can list `declarations.patterns` directly.

Ruling taken (no spec text names it): a pattern's "area" is its declared
axes, the lines the map's "Shape" section showed. gate-hooks declares none
and narrates "no area". If the spec means the guarded globs (AreaRow.paths),
that is a spec edit.

Seam: `explain()`/`resolve()` gained a `patterns` parameter (18 args now);
the sibling explain entries editing read.rs will conflict on these call sites.

Human half: `.temper/lock.toml` (dogfood) gains pattern rows on the next
`temper emit .temper`; the dry-run gate reports it as 1 emitted.
examples/base-harness lock was re-emitted in this commit.
