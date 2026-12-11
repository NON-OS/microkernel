# Row F-21: the proved properties, per property

Each property the formal work proves of the kernel, with the theorems
beside it, the premises they take and what they leave out; then each
assumption the proofs rest on, with the row that answers it. Nothing here
is "passed": a row passes only with booted evidence. Every entry names a
landed proof or an existing row.

## The properties

| Property | Proved | Row |
|---|---|---|
| Functional correctness | the capability core only: `run_refines` (every successful `life::run` is one step of the specification, a refused call changes nothing), with create, thread join and leave, close and the class mask change refined (`formal/proof-targets.md`, E4 to E8); `runs_reachable` keeps every run of these entries but create inside the reachable states. Not the rest of the kernel; the full abstract specification is row F-5, open | F-6 partial |
| Integrity | over the refined core: a call that changes a capability slot was made possible by an acting holder of a capability to it (`run_slot_integrity`); notification words, thread levels and memory objects change only on authority over them (`run_obj_integrity`); the same over create, join, leave, close and the class mask change; holdings stay inside a transfer-closed policy (`run_confined` and the rest) | F-7 partial |
| Confidentiality | over the specification: `noninterference` (`formal/Formal/Cap/Noninterference.lean`), from local respect and step consistency, for a separated set `D` under the premises `Sep`, `MapSep` and `Owned`; over the code, every successful `life::run`, and every thread join and leave that does not close, is a step of those runs (`run_paired_both`, `join_paired_both`, `leave_paired_both` and the outsider forms). Open: close, the last leave and the class mask change do not name their labels, nor do IPC and create; the allocation channel is outside the statement; timing is row F-13, open | F-7 partial |

The extraction tier proves its theorems of the Aeneas translation of the
modules it holds, where a panic or an overflow is an error result the
theorem has to rule out, and of nothing outside them. No claim is made
for the kernel as a whole.

## The assumptions under the proofs

| Assumption | Where it stands | Row |
|---|---|---|
| inline assembly, model-specific registers, raw pointers and linker symbols | 18 extraction holes, each trusted and stated (`verification/extraction/holes.md`) | F-1 open |
| the hardware works as documented | platform facts are named hypotheses, never axioms; library and platform models are stated externals (`verification/extraction/ASSUMPTIONS.md`) | F-2 open |
| cache and TLB management | not modelled | none |
| the boot chain | a bounded slice of the boot chain and capsule admission, as a model, not of the Rust | F-9 partial |
| devices reach memory only through their grants | a model of the broker DMA grants over every reachable state, not of the Rust | F-10 partial |
| timing channels | not covered | F-13 open |
| the compiler computes what the model computes | stated per theorem (`formal/assumptions.json`) | F-12 partial |
| one processor | multicore is not proved | F-8 open |
