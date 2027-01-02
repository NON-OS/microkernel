# The boot aggregate

A development twin and every release kernel check one proof over every capsule manifest they carry before they start init. This page says what that proof binds, what it does not, how it is made and what comes next.

## What is checked

The kernel feature `nonos-boot-aggregate`, which `nonos-dev-twin` and every release profile turn on, links in the manifest of every capsule in the trust set, sorted by name (`build_boot_aggregate.rs`), and the aggregate beside it. Before init the kernel measures each manifest with the width-8 Poseidon of the attestation AIR, asks the aggregate verifier of this tree ([`aggregate_verify.rs`](../../stark-attest/crates/stark-core/src/air/aggregate_verify.rs)), under the NOX profile, for the table the proof attests under the root built in, and compares the two ([`src/security/boot_aggregate/rule.rs`](../../src/security/boot_aggregate/rule.rs "judge")):

- the proof holds, and every entry is the manifest the kernel measured at that place: passed;
- the blob is malformed, the root is not a field digest, or the proof does not hold: the boot stops with `Boot aggregate refused` and the reason on the screen;
- the table counts another number of manifests, or one entry differs: refused the same way, with the place of the first entry that differs in the record;
- the kernel was built with the feature and carries no aggregate: refused the same way. A build that names `NONOS_BOOT_AGGREGATE_DIR` stops when the aggregate or the root there is absent or malformed, so such a kernel is one built without that directory;
- a kernel built without the feature: unproven, never reported as passed. It starts as before and writes no boot line about it; the spawn gates check each capsule as they always do. A capsule-blobs kernel is unproven too and says so at boot: its capsule pieces are linked after the compile, so no proof over them can be built into it.

The verdict, the profile of the proof (8, the NOX profile; not the format 8 of an attestation trailer, which `nox_verify` checks), the conjectured bits and the two timings are kept for the read-only syscall `MkBootAggregate` (`MBAG`), a 20-byte versioned record ([`src/security/boot_aggregate/record.rs`](../../src/security/boot_aggregate/record.rs "encode")). It needs a valid token and nothing else: nothing in it identifies the machine.

## What it binds, and what it does not

- It binds the bytes of each manifest the kernel carries, and the order and number of them, to the table the proof attests. A manifest edited after the aggregate was made is refused by its place.
- Every challenge of the proof is drawn over the root and every byte of the blob before the proof: the epoch, the counts, the table and the Merkle paths ([`stark-attest/crates/stark-core/src/air/aggregate.rs`](../../stark-attest/crates/stark-core/src/air/aggregate.rs "table_context")).
- In the development twin the root is built into the kernel beside the proof, so the verdict is labelled `dev root, embedded`. The check shows that the table matches the manifests in the same image; a release kernel also checks that its trust anchor signed that root for them ([The release step](#the-release-step)). The image itself is covered by the loader's kernel slot, which this proof does not replace.
- The kernel's own context digest is not in the aggregate. An aggregate linked into the kernel cannot cover its own image; the loader's kernel slot does that.
- It does not prove anything about the code of a capsule, or what a manifest grants; the spawn gates still check each capsule's trailer.
- It is not zero knowledge, and is not meant to be. The table of measurements, the Merkle paths and the proof are in the blob in the clear. Every value the proof opens is a function of the manifests the image carries and the root built beside them, so whoever holds the image can compute them all; hiding them would hide nothing. Zero knowledge is required only of a proof whose witness the verifier cannot compute, as in device attestation ([Soundness of every proof in use](proof-soundness.md)).
- The proof is made and checked under the NOX profile ([`stark-attest/crates/stark-core/src/nox_params.rs`](../../stark-attest/crates/stark-core/src/nox_params.rs "N_QUERIES")), whose parameters [STARK transcripts: the NOX parameters](stark-transcripts-parameters.md) derives: 32 queries, a FRI code rate of 2^-6, 16 bits of grinding, challenges in Fp4, one transcript whose positions the DEEP checks and FRI share, domains up to 2^24. The composition is committed as columns of the degree of the trace ([`stark-attest/crates/stark-core/src/nox_stark/compose.rs`](../../stark-attest/crates/stark-core/src/nox_stark/compose.rs "columns")), so the DEEP quotient keeps that rate; the domain is 2^18 for 16 manifests and 2^23 for the 167 of the trust set. Counted as `nox_params::soundness` counts:
  - provable under the Johnson bound (m = 3): 2.78 bits per query, 104.9 with grinding and 88.9 without; the commit-phase error of the proximity-gap bound allows 186.3 at 2^24;
  - provable under unique decoding: 47.3 bits;
  - conjectured: 6 bits per query, 208 with grinding. It assumes correlated agreement up to capacity, which row SC-9 records as disproved, so it is a capacity heuristic, not a security level ([`docs/release/0.9.4/security.md:31`](../release/0.9.4/security.md#supply-chain "SC-9")). The record of `MkBootAggregate` carries this figure, labelled as conjectured.

  These figures are of the weakest round, the query round, which is what `nox_params::soundness` computes; no code or theorem of this tree sums the rounds of this proof, and the format 8 theorems of `formal/Formal/Stark/Soundness.lean` are not about it. The composition, out-of-domain, DEEP and fold rounds each err below 2^-180 with challenges from a field of 2^255 elements, far under the query round.

## How it is made

The development build proves the aggregate with `nonos-stark-enroll aggregate <trust-dir> <out-dir>` ([`nonos-stark-enroll/src/aggregate.rs`](../../nonos-stark-enroll/src/aggregate.rs "run")), which writes `aggregate.bin`, `aggregate.root` and the `aggregate.key` it answers for: the parameters, every manifest and the prover, the hash of the tool's own bytes, so a change to the code that proves makes the proof again. A proof whose key has not changed is kept. The flake makes it as its own derivation from the manifests alone (`bootAggregate`, `tools/nix/image.nix`); `make` makes it under `target/boot_aggregate` for a kernel whose features name the twin (`nonos_boot_aggregate`, `mk/20-build.mk`), and rebuilds the tool when its sources, the kernel's check or stark-core change. The kernel build reads it from `NONOS_BOOT_AGGREGATE_DIR`.

## The release step

A release kernel built with `nonos-boot-aggregate` passes the aggregate only when it carries a record its trust anchor signed for it ([`src/security/boot_aggregate/release.rs`](../../src/security/boot_aggregate/release.rs "judge")). The record is 136 bytes ([`src/security/boot_aggregate/signed.rs`](../../src/security/boot_aggregate/signed.rs "encode")):

| bytes | field |
|---|---|
| 0..32 | the domain, `NONOS boot aggregate root v1` |
| 32..40 | the epoch of the trust anchor policy |
| 40..72 | the BLAKE3 of the kernel ELF as built |
| 72..104 | the program set: the BLAKE3 of the measurement of each manifest the kernel carries, in order |
| 104..136 | the aggregate root built into the kernel |

The kernel holds a slot for it in its read-only data, unsigned as built. Every release profile builds its kernel with `nonos-boot-aggregate` ([`tools/nix/config.nix`](../../tools/nix/config.nix "nonos-boot-aggregate")), and a release seal refuses a profile without it. Between building the kernel and enrolling it, the seal ([`tools/nonos_seal/signed_root.py`](../../tools/nonos_seal/signed_root.py "install")):

1. writes the 136 bytes to sign with `nonos-stark-enroll aggregate-root bytes` into `aggregate-root/aggregate-root.bytes` beside the seal's work directory;
2. stops when the two signatures are not beside them, naming the command that makes them on the machine that holds the trust anchor's seeds: `nonos-stark-enroll aggregate-root sign <bytes> <ed25519.seed> <mldsa65.seed> <prefix>`;
3. once they are there, runs `aggregate-root install ... --release nonos-data/trust/keys/key-manifest.json`, which makes every field again from the same inputs and writes the record and both signatures into the kernel's slot, in the ELF file ([`nonos-stark-enroll/src/aggregate_root.rs`](../../nonos-stark-enroll/src/aggregate_root.rs "install")).

The kernel is then enrolled and signed with the slot written, and the second build of the seal compares the kernel as built, before its slot was signed. A release seal therefore never writes a kernel whose aggregate root is unsigned.

`install` refuses, writing nothing, with one sentence for each: bytes for another aggregate root, another set of manifests, another epoch or another kernel; a signature that is absent, of the wrong length, or not by a key of the trust anchor, for either algorithm; with `--release`, a trust anchor that is not the one the key manifest publishes, which is a development key; and a kernel with no unsigned slot, or with more than one.

At boot the kernel checks the proof first, then the slot: unsigned, malformed, for another root, for other manifests, for another epoch, or not signed by both keys of its trust anchor, and the boot stops with the reason on the screen. A pass is labelled `release root, signed`. `MkBootAggregate` carries each refusal apart (codes 5 to 10) and names the root as signed.

## The next step: the verdict at each spawn

Today the check binds the manifests the image carries to one proof, and init starts after it. The design that carries the verdict to each spawn:

- after a pass the kernel keeps the table it verified, one measurement and one capability word for each slot, read-only;
- the spawn gate measures the manifest of the capsule it is about to start with the same Poseidon and looks it up (`enrolled_caps`, which both the measurement and the slot must match); a capsule whose measurement is not in the table does not start, and the capabilities it is granted are at most the word the table holds for it;
- a manifest from the store or from disk goes through the same lookup, so it starts only once a proved table names it; an installed capsule then needs a new aggregate, made where its manifest is sealed;
- the enroll tool writes each manifest's own capability word in place of zero, and the epoch from the seal in place of 1, so a table of an older set is refused against the rollback floor.

## Numbers

Measured on one 4-core host (a 2.30 GHz Xeon under a hypervisor), release build, 23 Dec 2026, over the 167 manifests of the trust set. Each figure is the median of three runs interleaved with the format 7 prover this one replaced, on the same machine; both write the same blob at every thread count. `python3 -m tools.nonos_proving_bench --only aggregate --threads 1,2,3,4 --manifests 0` measures the prover in the tree.

| | NOX profile | format 7 |
|---|---|---|
| prove, 4 threads | 21.3 s | 30.7 s |
| prove, 1 thread | 72.5 s | 107.4 s |
| blob | 391,595 bytes | 747,655 bytes |
| measure, verify and compare, as the kernel does | 159 ms on the host | 138 ms |
| over the first 16 manifests: prove, 4 threads; blob | 0.63 s; 221,171 bytes | 0.98 s; 453,711 bytes |

Over the first 16 manifests, 20 runs at each thread count, interleaved, the same blob from all: 1.89 s on 1 thread, 1.05 s on 2, 0.78 s on 3 and 0.63 s on 4.

| | |
|---|---|
| prove again with the same manifests | 3 ms, kept |
| kernel text without an aggregate | unchanged, the check compiles out |
| kernel text with one | not measured again under the NOX profile; its blob is 382 KiB, the format 7 blob 730 KiB |

The booted figures are the two timings `MkBootAggregate` returns; no booted figure is given here.

## Tests

`proofs-nonos-stark-enroll` proves an aggregate over five manifests and checks it the way the kernel does: accepted as made; refused for a flipped byte anywhere in the blob, for each manifest that was not proved, for a set of another size, for another root and when none was built in; the timed check passes, times each step and refuses without an aggregate or root; the record says each verdict apart; a kept proof answers only for its own manifests and prover ([`nonos-stark-enroll/src/aggregate_tests.rs`](../../nonos-stark-enroll/src/aggregate_tests.rs "the_aggregate_as_made_passes"), [`nonos-stark-enroll/src/aggregate_timed_tests.rs`](../../nonos-stark-enroll/src/aggregate_timed_tests.rs "run_with"), [`nonos-stark-enroll/src/aggregate_record_tests.rs`](../../nonos-stark-enroll/src/aggregate_record_tests.rs "the_record_says_each_verdict_apart")). `kernel_proofs` holds the wiring: the check runs once before init is created, the build stages its table with the trust set, and the build stops on an aggregate or root that is absent or malformed ([`userland/kernel_proofs/src/boot_aggregate_wiring/mod.rs`](../../userland/kernel_proofs/src/boot_aggregate_wiring/mod.rs "named")); a release kernel judges the signed root after the proof, reads its slot as the image holds it, from a section the linker keeps.

The release step runs end to end on the host with throwaway keys made in the test: the bytes, two detached signatures, the install into a kernel ELF and the slot judged as the kernel judges it, each refusal with its own case ([`nonos-stark-enroll/src/aggregate_root_tests.rs`](../../nonos-stark-enroll/src/aggregate_root_tests.rs "the_root_signed_with_throwaway_keys_installs_and_the_kernel_passes_it")).

`stark_proofs` flips the low and the high bit of every byte of the header, the entries and the paths, and of the proof at a stride, every byte in an ignored run; it appends a byte, checks the blob under other Poseidon rounds and writes the proof back with one count or length changed or a word equal to the modulus. Each is refused ([`userland/stark_proofs/src/aggregate_bytes_bound_tests.rs`](../../userland/stark_proofs/src/aggregate_bytes_bound_tests.rs "every_header_entry_and_path_byte_is_bound")).

A prover honest at every step but one is refused at the check that step meets: FRI over a low-degree codeword that is not the DEEP quotient, composition columns other than the ones claimed at `z`, a trace that breaks a constraint, and FRI layers that do not fold into each other ([`stark-attest/crates/stark-core/src/nox_stark/tests.rs`](../../stark-attest/crates/stark-core/src/nox_stark/tests.rs "prove_cheating"), [`userland/stark_proofs/src/fri_nox_hostile_tests.rs`](../../userland/stark_proofs/src/fri_nox_hostile_tests.rs "each_fold_inconsistency_is_refused")).
