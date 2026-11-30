<!-- temper: managed projection — a direct edit here is drift; edit the owning .temper/ module or document and re-run temper emit, never this generated file. -->

# The `corpus` playbook

## Shape

- Its rule loads on a read of `docs/**`, `src/**`, `TODO.md`; its skill is listed always.
- Both the model and the user may invoke its skill.

## Members

- `rule:corpus`: the rule — the area's standing facts — its kind in [kind-rule.md](kind-rule.md).
- `skill:corpus`: the skill — the router to its procedures — its kind in [kind-skill.md](kind-skill.md).
- `skill:corpus/supporting-doc/verify-summary`: the procedure for when a change under `src/` or `TODO.md` needs confirming — its kind in [kind-supporting-doc.md](kind-supporting-doc.md).
- `skill:corpus/supporting-doc/supersede-a-decision`: the procedure for when a standing ruling under `docs/decisions/` is replaced — its kind in [kind-supporting-doc.md](kind-supporting-doc.md).

## Requirements

- `operations` — read [requirement-operations.md](requirement-operations.md).
- `standards` — read [requirement-standards.md](requirement-standards.md).
