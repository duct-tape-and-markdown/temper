# GUARDED-AREA-RIDES-A-KERNEL-MARK shipped

Re-landed the reverted change (e3d941a8) unchanged in substance; the only fix
is the test title, now the entry's tests[] line verbatim (no backticks around
`area`), which the named-lines gate missed on the prior attempt.

Observed: the dogfood dry-run emit reports 0 changed members, and
builtin_lock_frozen is green, so the AreaRow wire is untouched as predicted.
