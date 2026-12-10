# EMIT-RUNS-THE-REFERENCE-PASS-THROUGH-A-KERNEL-MARK

Shipped. The pass mark lives in sdk/src/kind.ts (markHarnessPass / harnessPassOf, a
WeakMap beside PRODUCT_TEXT, not exported from index.ts or any subpath). withFields now
carries the pass mark across copies as it carries product text. reference.ts's
DECLARED_RULES WeakSet folded into the mark: the pass finds its rules by the pass they
carry, so the pattern keeps one identity set, not two. emit runs each distinct carried
pass once, in member order. The dogfood dry-run emit is byte-unchanged (22 unchanged).

The specifier scan (sdk/test/import_direction.test.ts) counts every module outside
patterns/playbook/reference as kernel, the face (builtins, claude-code) and index.ts
included; none imports a pattern today. If a face module ever needs a pattern, the
test's set is where that ruling would land.
