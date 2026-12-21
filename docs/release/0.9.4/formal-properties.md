# Row F-21: the proved properties, per property

Each property the formal work proves of the kernel, with the theorems
beside it, the premises they take and what they leave out; then each
assumption the proofs rest on, with the row that answers it. Nothing here
is "passed": a row passes only with booted evidence. Every entry names a
landed proof or an existing row.

## The properties

| Property | Proved | Row |
|---|---|---|
| Functional correctness | the capability core: `run_refines` (every successful `life::run` is one step of the specification, a refused call changes nothing), with create, thread join and leave, close and the class mask change refined (`formal/proof-targets.md`, E4 to E8); `runs_reachable` keeps every run of these entries but create inside the reachable states. Beyond it, Ed25519 signature verification (next row); not the rest of the kernel; the full abstract specification is row F-5, open | F-6 partial |
| Signature verification, of the Rust | over the extracted Ed25519 code: for any challenge k, `verify_equation` accepts exactly when S < L, the key and R are the canonical encodings of curve points A and R of order not dividing 8, and [S]B = R + [k]A in the curve group (`verify_equation_spec`), with the field modulus prime, the curve points an abelian group under the complete addition law, and both scalar ladders computing [k]P. The SHA-512 challenge and ML-DSA-65 are not proved of the Rust | F-11 partial |
| Integrity | over the refined core: a call that changes a capability slot was made possible by an acting holder of a capability to it (`run_slot_integrity`); notification words, thread levels and memory objects change only on authority over them (`run_obj_integrity`); the same over create, join, leave, close and the class mask change; holdings stay inside a transfer-closed policy (`run_confined` and the rest) | F-7 partial |
| Confidentiality | over the specification: `noninterference` ([`formal/Formal/Cap/Noninterference.lean`](../../../formal/Formal/Cap/Noninterference.lean)), from local respect and step consistency, for a separated set `D` under the premises `Sep`, `MapSep` and `Owned`; over the code, every successful `life::run`, every object create, and every thread join and leave that does not close, is a step of those runs (`run_paired_both`, `create_paired_both`, `join_paired_both`, `leave_paired_both` and the outsider forms), and a class mask change, a close or a last leave of a process outside `D` extends one run (`mask_paired_left`, `close_paired_left`, `leave_last_paired_left` and the right forms). IPC calls name their labels (`SendAs`, `RecvAs`, `.reply`, `.signal`, `.wait`), and one by a thread acting outside `D` extends one run (`send_paired_left`, `receive_paired_left`, `reply_paired_left`, `signal_paired_left`, `wait_paired_left` and the right forms). A root made by `core::make` of a process outside `D` extends one run (`root_paired_left`, `root_paired_right`). The same reply, signal or wait by a member extends both runs (`reply_paired_both`, `signal_paired_both`, `wait_paired_both`). Open: the same send, receive, mask change, close or last leave in both runs is not stated; the allocation channel is outside the statement; timing is row F-13, open | F-7 partial |
| AI state and agent rules, of the Rust | over the extracted userland and kernel code: a thought write is isolated to its own sequence (`write_isolated_rust`), and fork, append and release are the model steps (`fork_refines`, `append_refines`, `release_refines`), F-14; the grant check, narrow and recall filter are the model functions, so the grant theorems of the model hold of them (`check_refines`, `narrow_refines`, `recall_refines`, F-15); a write the box check allows is under a folder the box names and under one of the run own folders (`rust_write_own`, F-16); a kept release roots list is only replaced by a newer one within a boot (`kept_never_older`). Each takes the library calls Aeneas has no model of as named hypotheses; box `folder` and `parse`, `Pool::new` and the receipt chain are not proved of the Rust | F-14, F-15, F-16 partial |

The extraction tier proves its theorems of the Aeneas translation of the
modules it holds, where a panic or an overflow is an error result the
theorem has to rule out, and of nothing outside them. No claim is made
for the kernel as a whole.

## The assumptions under the proofs

| Assumption | Where it stands | Row |
|---|---|---|
| inline assembly, model-specific registers, raw pointers and linker symbols | 18 extraction holes, each trusted and stated (`verification/extraction/holes.md`) | F-1 open |
| the hardware works as documented | platform facts are named hypotheses, never axioms; library and platform models are stated externals (`verification/extraction/ASSUMPTIONS.md`) | F-2 built |
| cache and TLB management | not modelled | none |
| the boot chain | a bounded slice of the boot chain and capsule admission, as a model, not of the Rust | F-9 partial |
| devices reach memory only through their grants | a model of the broker DMA grants over every reachable state, not of the Rust | F-10 partial |
| timing channels | not covered | F-13 open |
| the compiler computes what the model computes | stated per theorem (`formal/assumptions.json`) | F-12 partial |
| one processor | on n cores only the capability core lock is proved: one holder, and the calls in a serial order | F-8 partial |
| library calls Aeneas has no model of (`binary_search`, `sort_unstable`, `dedup`, `starts_with`, slice `any`) | named hypotheses of each theorem that uses them (`verification/extraction/ASSUMPTIONS.md`) | none |
