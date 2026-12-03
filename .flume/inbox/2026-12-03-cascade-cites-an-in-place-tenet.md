# Cascade cites a tenet of the manifesto it reads in place

290d15be rules temper#99: a mention beneath a document read at its locus defers to the gate when every kind its address names is declared. Derive files the change from that diff. This record is the demonstration against Cascade's case (Jwcjwc12/cascade b3c1184; read-only, so demonstrate in temper's tests as vocabulary_consumers.rs does): a custom `at`-locus `manifesto` kind over `MANIFESTO.md`, with layout `[prose, collection tenet, collection tenet]`, read in place as `manifesto:MANIFESTO/tenet/<slug>`.

Acceptance:
- **new:** an invariant whose `why` cites `manifesto:MANIFESTO/tenet/5-fix-the-class-not-the-instance` emits, renders the citation's display text, records the mention in the lock, and `check` reports no finding for it.
- **new:** a citation of a tenet the document does not carry emits, and `check` reports it as a dangling mention (error).
- **new:** a citation whose address names an undeclared kind (`manifesto:MANIFESTO/tenat/x`) refuses at emit.
