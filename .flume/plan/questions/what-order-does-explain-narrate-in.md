# Does the spec fix the order `explain` narrates in, for the agent about to change the harness?

Driver: inbox 2026-11-30-explain-reads-for-the-changing-agent, read on the dogfood after 8acfdb99 and 21132317. 12 of the dogfood's 21 kinds have no members and fill most of the bare overview, ahead of the requirements and patterns. `explain rule:collaboration` names its source path at line 45, after the contract and edge narration.

`specs/model/contract.md`, "Read verbs", names the reader ("the agent about to change it") and says the overview lists "the harness's kinds, requirements and patterns, each one line naming what to ask next". It also says a member is narrated "with the source path that declares it". It fixes no order. Collapsing memberless kinds into one line also cuts against "each one line": that line names several targets. The record states product behavior the section does not carry, so per PROTOCOL ("Questions are raised per class") it waits on a spec edit.

Recommendation: rule both into "Read verbs". The overview lists kinds that have members first, and the memberless ones share one line that names each `kind:<k>` target. A member's narration opens with its authored source path. This follows from the reader the section already names: what to edit comes before why it holds. The strongest objection: a collapsed line breaks the one-line-per-target shape, which keeps the overview mechanically scannable. The alternative is to keep one line per kind and only sort memberless kinds last.

Ruling lands in `contract.md`, "Read verbs". The entry follows that edit, and it shares `src/read.rs` (`overview`, `explain_target`) with any other explain entry standing then.
