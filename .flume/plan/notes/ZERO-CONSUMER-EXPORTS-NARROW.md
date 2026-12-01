# ZERO-CONSUMER-EXPORTS-NARROW

Narrowed as named: REFERENCE_NAME (sdk/src/reference.ts) loses export;
GuardedLayoutLocus, GuardedLayoutLoci, guarded_layout_loci (src/install.rs)
and declares_telemetry (src/read.rs) drop pub. Re-verified by grep over src/,
tests/, sdk/ and .temper/ before the edit: no outside caller. Clippy, cargo
test, SDK gate, fmt and doc are green locally. Nothing else observed.
