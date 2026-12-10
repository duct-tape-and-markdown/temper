# Do temper's own kinds (requirement, tool, dial) belong to the provider face or to the kernel?

engineering.md "Dependencies run one way" makes `builtins` and `claude-code` the
SDK's provider face, which the kernel reads "only through its tables". But
sdk/src/builtins.ts also defines temper's own kinds, which are not Claude Code
facts: `requirement`, `tool` and `dial`. So kernel modules import those kinds
from the face by name: emit.ts:47 and :1099 (`requirement`), declarations.ts
(`requirement`, `requirementOf`, `requirementSource`, `tool`), vocabulary.ts
(`requirement`, `tool`) and assembly.ts (`isRequirement`, `requirementOf`). Rust
splits the same way, with dial's KIND in src/dial.rs and not in builtin_kind,
TOOL_KIND in src/tool.rs:38, and `requirement` spelled twice: compose.rs:142
REQUIREMENT_KIND and a private second spelling at graph.rs:2149. `tool` is
spelled again at admissibility.rs:56 ROOT_HOSTED_KINDS (`["tool",
compose::REQUIREMENT_KIND]`), and the Rust face itself names temper's dial kind
at builtin_kind.rs:336 (`crate::dial::KIND` in declared_field_keys). Kernel
judges branch on them too: gate.rs:828 and :1193 (`dial::KIND`), gate.rs:1473,
:1580 and :1785 (`compose::REQUIREMENT_KIND`), drift.rs:1455, :2458 and :4362
(`tool::TOOL_KIND`), and graph.rs:2261 (`tool::TOOL_KIND`).

Fork: (a) temper's own kinds move out of builtins.ts into a kernel module, so the
face holds Claude Code data only and these imports become kernel-internal; (b)
they stay in the face as shipped data, and the kernel reaches them through its
tables like any other kind.

Recommended: (a). "A second provider is a new data set" needs requirement, tool
and dial to survive a face swap, which they cannot do if they live in the face.
Rejected: (b), because a second provider would have to re-ship temper's own
kinds. The ruling is a sentence in "Dependencies run one way" naming where
temper's own kinds live.
