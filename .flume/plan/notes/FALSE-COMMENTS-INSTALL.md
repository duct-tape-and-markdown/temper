# FALSE-COMMENTS-INSTALL

Shipped as written. guard's doc now names the layout binding
(`LayoutGuard::pending_finding`) as the third binding, in order, rather than giving a
count. ensure_workspace_gitignore's doc says neither caller (install, emit_program)
runs it on a dry run; both callers gate on `!dry_run`. No behavior change.
