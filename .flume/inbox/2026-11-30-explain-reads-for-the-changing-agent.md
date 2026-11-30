# explain's overview and member narration bury what the changing agent needs first

Read on the dogfood after EXPLAIN-OVERVIEW (8acfdb99) and EXPLAIN-MEMBER-SOURCE-PATH (21132317). 0125 makes `explain` the harness's representation for the agent about to change it (`contract.md`, "Read verbs"). Two orderings work against that reader:

- **The overview lists every kind, member or not.** 12 of the dogfood's 21 kinds have 0 members and fill more than half the list, ahead of the requirements and patterns that say what this harness actually contracts.
- **A member's source path comes late.** `explain rule:collaboration` names `.temper/rules/collaboration.ts` at line 45, after the contract and edge narration. Where to edit is the first thing the changing agent acts on.

Acceptance:
- **new:** the overview lists kinds with members first. Kinds with none collapse into one line naming them, each still reachable by `explain kind:<k>`;
- **new:** a member's narration opens with its authored source path, before its contracts;
- **kept:** every overview line still names the `explain` target that narrates it.
