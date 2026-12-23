# The boot aggregate

A development twin checks one proof over every capsule manifest it carries before it starts init. This page says what that proof binds, what it does not, how it is made and what comes next.

## What is checked

The kernel feature `nonos-boot-aggregate`, which `nonos-dev-twin` turns on, links in the manifest of every capsule in the trust set, sorted by name (`build_boot_aggregate.rs`), and the aggregate beside it. Before init the kernel measures each manifest with the width-8 Poseidon of the attestation AIR, asks the format 7 aggregate verifier for the table the proof attests under the root built in, and compares the two ([`src/security/boot_aggregate/rule.rs`](../../src/security/boot_aggregate/rule.rs "judge")):

- the proof holds, and every entry is the manifest the kernel measured at that place: passed;
- the blob is malformed, the root is not a field digest, or the proof does not hold: the boot stops with `Boot aggregate refused` and the reason on the screen;
- the table counts another number of manifests, or one entry differs: refused the same way, with the place of the first entry that differs in the record;
- the kernel was built with the feature and carries no aggregate: refused the same way. A build that names `NONOS_BOOT_AGGREGATE_DIR` stops when the aggregate or the root there is absent or malformed, so such a kernel is one built without that directory;
- a kernel built without the feature, as every release kernel is: unproven, never reported as passed. It starts as before and writes no boot line about it; the spawn gates check each capsule as they always do. A capsule-blobs kernel is unproven too and says so at boot: its capsule pieces are linked after the compile, so no proof over them can be built into it.

The verdict, the proof format, the conjectured bits and the two timings are kept for the read-only syscall `MkBootAggregate` (`MBAG`), a 20-byte versioned record ([`src/security/boot_aggregate/record.rs`](../../src/security/boot_aggregate/record.rs "encode")). It needs a valid token and nothing else: nothing in it identifies the machine.

## What it binds, and what it does not

- It binds the bytes of each manifest the kernel carries, and the order and number of them, to the table the proof attests. A manifest edited after the aggregate was made is refused by its place.
- Every challenge of the proof is drawn over the root and every byte of the blob before the proof: the epoch, the counts, the table and the Merkle paths ([`stark-attest/crates/stark-core/src/air/aggregate.rs`](../../stark-attest/crates/stark-core/src/air/aggregate.rs "table_context")).
- The root is built into the kernel beside the proof, so the verdict is labelled `dev root, embedded`. The check shows that the table matches the manifests in the same image; it does not show that a release key vouched for them. The image itself is covered by the loader's kernel slot, which this proof does not replace.
- The kernel's own context digest is not in the aggregate. An aggregate linked into the kernel cannot cover its own image; the loader's kernel slot does that.
- It does not prove anything about the code of a capsule, or what a manifest grants; the spawn gates still check each capsule's trailer.
- It is not zero knowledge. The table of measurements, the Merkle paths and the proof are in the blob in the clear, and anyone holding the image reads them.
- The soundness of the proof is the claim of the format 7 engine in `stark-attest`, at the parameters of every attestation prover (`stark-attest/crates/stark-core/src/attest_params.rs`): 32 queries, a FRI code rate of 2^-4, 16 bits of grinding, challenges in Fp2. Counted as `stark-attest/crates/stark-core/examples/soundness_table.rs` counts:
  - conjectured: 4 bits per query, 128 bits with grinding, capped at the challenge field;
  - provable under the Johnson bound (m = 3): 1.78 bits per query, 72.9 with grinding, capped by the commit-phase error of the proximity-gap bound at 72.3 bits over a 2^19 domain (16 manifests) and 62.3 bits over the 2^24 domain of the 167 manifests of the trust set;
  - provable under unique decoding: 45.2 bits.

## How it is made

The development build proves the aggregate with `nonos-stark-enroll aggregate <trust-dir> <out-dir>` ([`nonos-stark-enroll/src/aggregate.rs`](../../nonos-stark-enroll/src/aggregate.rs "run")), which writes `aggregate.bin`, `aggregate.root` and the `aggregate.key` it answers for: the parameters, every manifest and the prover, the hash of the tool's own bytes, so a change to the code that proves makes the proof again. A proof whose key has not changed is kept. The flake makes it as its own derivation from the manifests alone (`bootAggregate`, `tools/nix/image.nix`); `make` makes it under `target/boot_aggregate` for a kernel whose features name the twin (`nonos_boot_aggregate`, `mk/20-build.mk`), and rebuilds the tool when its sources, the kernel's check or stark-core change. The kernel build reads it from `NONOS_BOOT_AGGREGATE_DIR`.

## The release step

A release kernel does not carry an aggregate. To carry one, the seal would prove the aggregate over the sealed manifests and sign its root with the release key, and the kernel would check the signed root in place of the embedded one. That step is the owner's; nothing in this tree performs it.

## The next step: the verdict at each spawn

Today the check binds the manifests the image carries to one proof, and init starts after it. The design that carries the verdict to each spawn:

- after a pass the kernel keeps the table it verified, one measurement and one capability word for each slot, read-only;
- the spawn gate measures the manifest of the capsule it is about to start with the same Poseidon and looks it up (`enrolled_caps`, which both the measurement and the slot must match); a capsule whose measurement is not in the table does not start, and the capabilities it is granted are at most the word the table holds for it;
- a manifest from the store or from disk goes through the same lookup, so it starts only once a proved table names it; an installed capsule then needs a new aggregate, made where its manifest is sealed;
- the enroll tool writes each manifest's own capability word in place of zero, and the epoch from the seal in place of 1, so a table of an older set is refused against the rollback floor.

## Numbers

Measured on one 4-core host (a 2.30 GHz Xeon under a hypervisor), release build, 23 Dec 2026, over the 167 manifests of the trust set. Each prover figure is the median of three runs interleaved with the prover before the change that made it faster, on the same machine; both write the same blob at every thread count. `python3 -m tools.nonos_proving_bench --only aggregate --threads 1,2,3,4 --manifests 0` measures the prover in the tree.

| | |
|---|---|
| prove, 4 threads | 37.5 s, was 133.4 s |
| prove, 1 thread | 121.0 s, was 292.8 s |
| prove again with the same manifests | 3 ms, kept |
| blob | 747,655 bytes, of which the proof 698 KB |
| measure the manifests | 104 ms on the host |
| verify | 53 to 68 ms on the host |
| measure, verify and compare, as the kernel does | 0.14 to 0.20 s on the host |
| kernel text without an aggregate | unchanged, the check compiles out |

The booted figures are the two timings `MkBootAggregate` returns; no booted figure is given here.

## Tests

`proofs-nonos-stark-enroll` proves an aggregate over five manifests and checks it the way the kernel does: accepted as made; refused for a flipped byte anywhere in the blob, for each manifest that was not proved, for a set of another size, for another root and when none was built in; the timed check passes, times each step and refuses without an aggregate or root; the record says each verdict apart; a kept proof answers only for its own manifests and prover ([`nonos-stark-enroll/src/aggregate_tests.rs`](../../nonos-stark-enroll/src/aggregate_tests.rs "the_aggregate_as_made_passes"), [`nonos-stark-enroll/src/aggregate_timed_tests.rs`](../../nonos-stark-enroll/src/aggregate_timed_tests.rs "run_with"), [`nonos-stark-enroll/src/aggregate_record_tests.rs`](../../nonos-stark-enroll/src/aggregate_record_tests.rs "the_record_says_each_verdict_apart")). `kernel_proofs` holds the wiring: the check runs once before init is created, the build stages its table with the trust set, and the build stops on an aggregate or root that is absent or malformed ([`userland/kernel_proofs/src/boot_aggregate_wiring/mod.rs`](../../userland/kernel_proofs/src/boot_aggregate_wiring/mod.rs "named")).

`stark_proofs` flips the low and the high bit of every byte of the header, the entries and the paths, and of the proof at a stride, every byte in an ignored run; it appends a byte and checks the blob under other parameters. Each is refused ([`userland/stark_proofs/src/aggregate_bytes_bound_tests.rs`](../../userland/stark_proofs/src/aggregate_bytes_bound_tests.rs "every_header_entry_and_path_byte_is_bound")).
