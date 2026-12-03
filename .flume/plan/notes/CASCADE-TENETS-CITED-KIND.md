# Cascade tenets as a cited kind: shipped, pins only

The fixture (`cascade_tenets` in tests/it/vocabulary_consumers.rs) derives
from CASCADE_STANDARDS by edits: a consumer `tenet` embedded kind composed
in a `memory` host, each invariant's `why` a `text` citing tenets by a
hand-spelled `Mentionable` (`memory:CLAUDE/tenet/tenet-N`), no tenet
requirement, and no `serves` to a tenet. All three pins held with no
engine or SDK change.

Observed: composing an embedded kind beside a heading span in `memory`
needs `prose: true` on the admission. Without it, emit refuses with "a
bare prose span sits in the composed body". The probe in 75a6e2af's body
leaves this out. Cascade will hit it when it migrates.

Observed: no SDK helper spells a Mentionable for an embedded value
(`mentionOf` takes a Member). The consumer builds the address by hand,
host/kind/key. That is a second spelling of the nested address grammar.
Watch for it if another consumer cites embedded values.
