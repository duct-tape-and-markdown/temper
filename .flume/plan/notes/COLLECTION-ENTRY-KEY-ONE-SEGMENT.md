# COLLECTION-ENTRY-KEY-ONE-SEGMENT

Shipped. `embeddedMemberValue` now refuses a collections entry key that is empty or carries `/` (`refuseSegmentedEntryKey` in sdk/src/kind.ts), naming kind, member key, collection and entry key. The prior refusals test that admitted `the/other.way` as an entry key was the old scope's pin; it now admits `the-other.way` instead. Dogfood dry-run emit unchanged. The Rust lock judge was not touched: whether it refuses a committed lock whose collection entry key carries `/` was not checked this tick.
