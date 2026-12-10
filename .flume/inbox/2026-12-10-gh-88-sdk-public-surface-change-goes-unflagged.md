# GH #88: nothing flags a change to the SDK's public surface

Routed from duct-tape-and-markdown/temper#88 (open since 2026-12-02). Read
the issue for its case: a 0.0.31 entry removed `line` from the nodes
`invariantOf` and `factOf` return, every gate passed, and flume's harness
broke on upgrade. Review caught it.

Still current on main at 5de3c4ee. The next cut's Breaking section is being
kept by hand on the working-context board. It holds three removals from
today's playbook rulings (`ba3870dd`, `cb71f656`, `8777ea9d`), and
SDK-ROOT-DROPS-THE-REFERENCE-PATTERN, now unparked, removes root exports.
The zero-consumer sweep narrowed SDK exports three times today
(`5fe963ec` among them). Each time, only the build agent's own reading said
the names were unreachable from `package.json`'s `exports`. (They were;
checked by hand.)

The wanted check, from the issue: the exported types of the package's
entry points (`.`, `./claude-code`, `./patterns`, `./pipe`), compared
against the last release. It fails when a change removes or narrows a
public member, unless the entry declares the break.
