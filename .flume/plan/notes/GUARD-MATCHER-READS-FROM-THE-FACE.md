# GUARD-MATCHER-READS-FROM-THE-FACE

Shipped as written. `builtin_kind::FILE_WRITE_TOOL_MATCHER` carries the
cited literal; install's `GUARD_MATCHER` is now a crate-visible alias of it (the
`BASH_MATCHER` shape at install.rs:505), and admissibility reads the face
constant directly, importing nothing from install. No snapshot moved.
