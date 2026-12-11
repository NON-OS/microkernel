# STARK attestation

NONOS admits a kernel, a loader or a [capsule](../overview/glossary-boot-root-record.md#capsule) only when its [attestation trailer](../overview/glossary-amnesic-boot.md#attestation-trailer) shows that its measurement, and for a capsule the capabilities it is about to get, fill a slot of a tree whose root the checker already holds.

## The statement

Every gate checks one statement: under root R, the leaf built from context C with kind K is a slot of a 256-slot tree. Every input of that statement is public, so a capsule is checked natively: the gate rebuilds the leaf at the slot its v5 trailer names, folds the eight siblings with Poseidon and compares with the root of the kernel, never one the trailer carries (`verify_against`, [`src/security/capsule_attest/path.rs:48-54`](../../src/security/capsule_attest/path.rs#L48-L54 "verify_against")). The kernel and the loader are still checked twice, by the folded path and by a [STARK proof](../overview/glossary-stark-proof.md#stark-proof) of the same slot, until their trees move to v5 as well. The STARK stays for the anonymous device proof, whose witness is private.

The gate builds the context itself from what it is about to run and grant, and never takes it from a trailer (`capsule_context`, [`nonos-attest-path/src/context.rs:23-29`](../../nonos-attest-path/src/context.rs#L23-L29 "capsule_context")):

| Context | Bytes | Layout |
|---|---|---|
| `capsule_context` | 48 | BLAKE3 of the capsule ELF (32), the capability word (8, big-endian), the policy epoch (8, big-endian) |
| `boot_context` | 40 | the measurement (32), the boot epoch (8, big-endian) |

A kernel measurement is BLAKE3 of its image; a loader is the PE Authenticode SHA-256 the firmware records in the TCG log, so the kernel can rebuild it, as `boot_context` notes ([`nonos-attest-path/src/context.rs:35-40`](../../nonos-attest-path/src/context.rs#L35-L40 "boot_context")). The [capability word](../overview/glossary-boot-root-record.md#capability-word) in a capsule context is the [manifest](../overview/glossary-linux-personality.md#manifest) `required_caps`, so a capsule enrolled with one set of required rights does not open with another ([`src/services/registry/policy.rs:88-91`](../../src/services/registry/policy.rs#L88-L91 "required_caps")). Optional capabilities are outside the proof: a capsule holds `required | (optional & granted)`, and its optional bits rest on the manifest signature and the image capability ceiling, not on the STARK. The attestation registry records the full installed word under the authority that proved the capsule (NKA-2026-024).

The kind is `Kernel` 0, `Capsule` 1, `Pad` 2 or `Bootloader` 3 (`Kind`, [`nonos-attest-path/src/leaf.rs:38-48`](../../nonos-attest-path/src/leaf.rs#L38-L48 "Bootloader")). `context_digest` is BLAKE3 over the domain `NONOS-ATTEST-PATH-LEAF-v3`, the length of the context as a little-endian `u32`, and the context ([`nonos-attest-path/src/leaf.rs:42-50`](../../nonos-attest-path/src/leaf.rs#L42-L50 "context_digest")). `leaf_of` puts the domain word `NONOSLV3` in word 0 of a width-8 Poseidon state, the four little-endian words of the digest in words 1 to 4 and the kind in word 5, permutes once and keeps the first four words; the kind has a word of its own so that a proof can pin it, and a capsule slot cannot open as a kernel ([`nonos-attest-path/src/leaf.rs:58-78`](../../nonos-attest-path/src/leaf.rs#L58-L78 "leaf_of")).

The hash is Poseidon over the Goldilocks field, whose modulus `2^64 - 2^32 + 1` the code keeps as a `u64` constant ([`nonos-attest-path/src/params.rs:20-21`](../../nonos-attest-path/src/params.rs#L20-L21 "WIDTH")). It has `WIDTH` 8, 32 full rounds, `x^7` on every word, a Cauchy MDS matrix and round constants from BLAKE3 of `NONOS-POSEIDON-GOLDILOCKS-RC` ([`nonos-attest-path/src/params.rs:20-27`](../../nonos-attest-path/src/params.rs#L20-L27 "WIDTH"), [`nonos-attest-path/src/poseidon.rs:18-54`](../../nonos-attest-path/src/poseidon.rs#L18-L54 "WIDTH")). `verify` rebuilds the leaf, folds it up the path with `compress`, and compares the top with the root; a zero root and the padding kind admit nothing ([`nonos-attest-path/src/verify.rs:48-51`](../../nonos-attest-path/src/verify.rs#L48-L51 "compress")).

## The trailer

A v4 trailer carries the path and the proof side by side, little-endian, with nothing allowed after the proof (`MAGIC_V4`, [`nonos-attest-path/src/v4/layout.rs:28-36`](../../nonos-attest-path/src/v4/layout.rs#L28-L36 "MAGIC_V4")):

| Offset | Size | Field |
|---|---|---|
| 0 | 8 | `NATTV4` and two zero bytes |
| 8 | 1 | kind: 0 kernel, 1 capsule, 3 bootloader |
| 9 | 4 | n, the length of the path |
| 13 | n | the v3 path, starting with its own magic `NZKPATH1` |
| 13 + n | 4 | m, the length of the proof |
| 17 + n | m | the STARK proof, whose header names its parameter id |

The v3 path is `NZKPATH1`, one depth byte, one 32-byte sibling per level as four canonical little-endian words, then the direction bits from the leaf up, so a depth-8 path is 266 bytes (`parse`, [`nonos-attest-path/src/trailer.rs:36-63`](../../nonos-attest-path/src/trailer.rs#L36-L63 "parse")). The reader refuses a depth of 0 or above `MAX_DEPTH`, 32 ([`nonos-attest-path/src/params.rs:34`](../../nonos-attest-path/src/params.rs#L34 "MAX_DEPTH")), a depth byte other than the depth the gate expects, any length but the exact one, and set bits past the depth in the last direction byte (`parse`, [`nonos-attest-path/src/trailer.rs:36-51`](../../nonos-attest-path/src/trailer.rs#L36-L51 "parse")). `bytes_to_digest` refuses any word at or above the modulus, so each path has one encoding ([`nonos-attest-path/src/trailer.rs:64-75`](../../nonos-attest-path/src/trailer.rs#L64-L75 "bytes_to_digest")).

`parse_v4` refuses any other magic, a kind other than the one the caller expects, an inner path without its own magic, an empty proof or one over the bound of the caller, and any byte past the proof ([`nonos-attest-path/src/v4/parse.rs:32-58`](../../nonos-attest-path/src/v4/parse.rs#L32-L58 "parse_v4")). `MAX_PROOF_V4` caps any proof at 256 KiB ([`nonos-attest-path/src/v4/layout.rs:32-36`](../../nonos-attest-path/src/v4/layout.rs#L32-L36 "MAX_PROOF_V4")), and `parse_v4` refuses outright when a caller passes a bound of 0 or one above that ([`nonos-attest-path/src/v4/parse.rs:32-35`](../../nonos-attest-path/src/v4/parse.rs#L32-L35 "parse_v4")). The gates pass `ATTEST.max_proof_bytes`, the bound of the statement they check ([`src/security/capsule_attest/path.rs:101`](../../src/security/capsule_attest/path.rs#L101 "parse_v4"), on a development image).

## The v5 trailer

A capsule ships `NZKPATH2`: the magic, the depth byte, which must be 8, eight siblings of four canonical little-endian words from the leaf up, and one byte that is the slot, bit k telling whether the node at level k is the right child. That is 266 bytes, and nothing may follow ([`nonos-attest-path/src/v5/path.rs:35-57`](../../nonos-attest-path/src/v5/path.rs#L35-L57 "NZKPATH2")). The slot is bound into the leaf as well: `leaf_at` puts the slot plus one in word 6 beside the kind in word 5, so a leaf enrolled at one slot folds to the root at that slot alone, and no v5 leaf, slot 0 included, equals the slot-free leaf of a v1 path, whose word 6 is 0 ([`nonos-attest-path/src/v5/path.rs:42-60`](../../nonos-attest-path/src/v5/path.rs#L42-L60 "leaf_at")). A node is the permutation of two free digests, a leaf the permutation of `NONOSLV3`, the context digest, the kind, the slot plus one and a zero; the gate never takes a leaf value, only a context, and the depth is fixed, so no node can stand in for a leaf.

`verify_v5` refuses a zero root, the `Pad` kind, any length but 266, another magic, a depth byte other than 8 and a non-canonical sibling, then folds and compares ([`nonos-attest-path/src/v5/path.rs:80-98`](../../nonos-attest-path/src/v5/path.rs#L80-L98 "verify_v5")). Its tests refuse a flipped sibling bit, every other slot byte, another context or kind, the v1 magic, a depth of 7, one byte more or less, a node above two leaves offered with the seven siblings above it, and the v1 path of every slot, slot 0 included, under a v5 root (`nonos-attest-path/src/tests/v5_tests.rs`).

## Three trees

| Tree | Root file | Made by | Checked by |
|---|---|---|---|
| capsule policy | `zk_capsule_policy_root.bin` | `nonos-stark-enroll capsules` | the kernel, at every spawn |
| kernel | `kernel_attest_root.bin` | `nonos-stark-enroll kernel` | the loader, before the jump |
| bootloader | `bootloader_attest_root.bin` | `nonos-stark-enroll bootloader` | the kernel, at boot, under the boot-root record |

All three root files sit under `nonos-data/trust/policy/` (`ZK_CAPSULE_ROOT`, [`mk/00-config.mk:96-120`](../../mk/00-config.mk#L96-L120 "ZK_CAPSULE_ROOT")). Each tree has depth 8, so 256 leaves (`DEPTH`, [`nonos-stark-enroll/src/context.rs:21-24`](../../nonos-stark-enroll/src/context.rs#L21-L24 "DEPTH")).

The kernel compiles the capsule [policy root](../overview/glossary-peer-list.md#policy-root) in as a static read through `black_box`, so it stays 32 contiguous bytes, and a file of another length fails the build (`ROOT`, [`src/crypto/util/constant_time/barriers.rs:73-77`](../../src/crypto/util/constant_time/barriers.rs#L73-L77 "black_box")). The loader compiles the kernel root in as `KERNEL_ATTEST_ROOT`. A loader built without `dev-mode` or `dev-qemu` fails to build when that root is not given or is all zero, and any loader build fails on a root file that is not 32 bytes (`generate_kernel_attest_root`, [`nonos-bootloader/build.rs:21-52`](../../nonos-bootloader/build.rs#L21-L52 "generate_kernel_attest_root")). The comment above that function says a development build boots on signature trust alone; that is out of date, since `attest_kernel` refuses an unattested kernel in every mode. The kernel is enrolled from a frozen copy, `kernel.enrolled.elf`, so a relink in the middle of a build cannot change the bytes under the proof (`KERNEL_ATTEST_STAMP`, `mk/20-build.mk:637-648`).

The loader tree cannot live in the loader, whose measurement would then depend on a root that depends on it. Its root is embedded in nothing; the release signs it into the [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record), as `bootloader` in the enroll tool explains ([`nonos-stark-enroll/src/commands.rs:62-70`](../../nonos-stark-enroll/src/commands.rs#L62-L70 "bootloader")).

## Who makes the trailers

`nonos-stark-enroll` is the host tool that builds the trees and writes the trailers, the step called [enrollment](../overview/glossary-dma-pool.md#enrollment). It links `nonos-attest-path` with its `alloc` feature, `nonos-boot-measure`, and from the STARKs repository the prover `stark_proofs` with `fri8` and `parallel` and the verifier `nox_verify` ([`nonos-stark-enroll/Cargo.toml:22-25`](../../nonos-stark-enroll/Cargo.toml#L22-L25 "nox_verify")).

| Verb | What it does |
|---|---|
| `capsules <root.bin> <CAPS:image:trailer> ...` | one tree over every capsule given, each with its capability word in hex |
| `kernel <image> <root.bin> <trailer.bin>` | a tree with one slot, for the kernel BLAKE3 |
| `bootloader <image.efi> <root.bin> <trailer.bin>` | a tree with one slot, for the loader Authenticode digest |
| `verify`, `verify-kernel`, `verify-bootloader` | check trailers again with the check of the gate |
| `recompute <root.bin.transcript>` | rebuild a root from its transcript |
| `refusal-variants` | broken trailers for the booted refusal test |
| `authenticode <image.efi>` | print a loader Authenticode digest |
| `selftest` | the enroll, trailer and gate loop, end to end |

The verbs are in `usage` and `main` ([`nonos-stark-enroll/src/main.rs:40-71`](../../nonos-stark-enroll/src/main.rs#L40-L71 "usage")).

`enroll` takes 1 to 256 slots and starts every leaf as a padding leaf from `pad_leaf`, drawn from a 32-byte pad seed, so no padding digest is known before the tree exists ([`nonos-stark-enroll/src/policy.rs:45-53`](../../nonos-stark-enroll/src/policy.rs#L45-L53 "pad_leaf"), [`nonos-attest-path/src/leaf.rs:90-96`](../../nonos-attest-path/src/leaf.rs#L90-L96 "pad_leaf")). The slots take the first leaves in order, the tree is committed, and the path of each slot is folded with the `verify` of the gate before anything else ([`nonos-stark-enroll/src/policy.rs:56-70`](../../nonos-stark-enroll/src/policy.rs#L56-L70 "verify")). `emit` takes the pad seed from `pad_seed`, a hash of the slots' contexts in order keyed by the enroll key, so the same slots under the same key give the same root ([`nonos-stark-enroll/src/derive.rs:119-123`](../../nonos-stark-enroll/src/derive.rs#L119-L123 "pad_seed")), and writes the root, each trailer, and a transcript beside the root ([`nonos-stark-enroll/src/commands.rs:28-38`](../../nonos-stark-enroll/src/commands.rs#L28-L38 "pad_seed")).

`prove_v4` builds the prover statement, then `agree` compares the prover public words with those of `nox_verify` and refuses on any difference, so a drift between the two is an enrollment error rather than a kernel that refuses its own boot ([`nonos-stark-enroll/src/stark/prove.rs:42-55`](../../nonos-stark-enroll/src/stark/prove.rs#L42-L55 "nox_verify")). It proves with 64 bytes of fresh entropy, makes at most three such attempts when the zero-knowledge rank certificate is not reached, and passes the result through `check_v4`, the full check of the gate, before it returns ([`nonos-stark-enroll/src/stark/prove.rs:46-55`](../../nonos-stark-enroll/src/stark/prove.rs#L46-L55 "check_v4"), [`nonos-stark-enroll/src/stark/check.rs:24-28`](../../nonos-stark-enroll/src/stark/check.rs#L24-L28 "check_v4")). A trailer the boot would refuse never leaves the tool.

A tree of capsules alone is enrolled natively: `enroll_native` builds each leaf with `leaf_at` at its slot, writes each trailer with `encode_v5` and checks it with `verify_v5` before it leaves, with no proof ([`nonos-stark-enroll/src/native.rs:22-44`](../../nonos-stark-enroll/src/native.rs#L22-L44 "verify_v5")). 170 capsules enroll in 0.11 s and verify in 0.06 s on a 4-core machine, where proving them in format 8 took 101 s. A kernel or loader tree is proved: `prove_all` proves slots in parallel and hands the trailers back in slot order ([`nonos-stark-enroll/src/stark/batch.rs:41-78`](../../nonos-stark-enroll/src/stark/batch.rs#L41-L78 "prove_all")). It runs `NONOS_JOBS` at a time when that is set (`NONOS_ENROLL_JOBS` is read too), and otherwise every core but one, never more than the memory budget holds at 512 MiB a proof; the budget is `NONOS_PROOF_MEM_MB`, or three quarters of the memory of the machine ([`nonos-stark-enroll/src/stark/budget.rs:30-53`](../../nonos-stark-enroll/src/stark/budget.rs#L30-L53 "NONOS_PROOF_MEM_MB")). A format 8 proof peaks far below that budget: 32 capsule proofs, three at a time, peaked at 14.7 MiB resident for the whole process.

With `NONOS_PROOF_CACHE` set, which the make rules set to `target/proof-cache`, each slot is first looked up by a hash, keyed by the enroll key, of the bytes of the enroll tool itself, the format, the root, the kind, the context and the path; a trailer found there passes `check_v4` before it is used, and one made fresh is stored ([`nonos-stark-enroll/src/stark/cache.rs:32-66`](../../nonos-stark-enroll/src/stark/cache.rs#L32-L66 "NONOS_PROOF_CACHE"), [`nonos-stark-enroll/src/stark/batch.rs:85-97`](../../nonos-stark-enroll/src/stark/batch.rs#L85-L97 "check_v4")). The proof is deterministic in those inputs, so a hit is the trailer the prover would make. Every slot statement holds the root, and the root covers every slot, so a change to one capsule changes every statement and every proof is made again; a rebuild with no capsule changed proves nothing. Each proof prints one line on stderr (slot, kind, format, milliseconds, the peak resident set of the process so far, and whether the cache held it), and the run prints the totals: proofs, cache hits, proofs made, workers, wall time and peak resident set ([`nonos-stark-enroll/src/stark/check.rs:24-28`](../../nonos-stark-enroll/src/stark/check.rs#L24-L28 "check_v4"), [`nonos-stark-enroll/src/stark/check.rs:24-28`](../../nonos-stark-enroll/src/stark/check.rs#L24-L28 "check_v4")).

The transcript, headed `nonos-policy-transcript v2`, records the depth, both epochs, the pad seed, every slot and the root, since nothing in a tree is secret (`render`, [`nonos-stark-enroll/src/transcript.rs:26-49`](../../nonos-stark-enroll/src/transcript.rs#L26-L49 "render")). `recompute` rebuilds the root through the same `enroll`, so it proves every slot again unless `NONOS_ENROLL_PATHS` is 1, which builds the paths alone ([`nonos-stark-enroll/src/transcript.rs:28-68`](../../nonos-stark-enroll/src/transcript.rs#L28-L68 "enroll"), [`nonos-stark-enroll/src/policy.rs:69-77`](../../nonos-stark-enroll/src/policy.rs#L69-L77 "NONOS_ENROLL_PATHS")). The make rules build the tool at `NONOS_STARK_ENROLL`, under `nonos-stark-enroll/target/` ([`mk/00-config.mk:94`](../../mk/00-config.mk#L94 "NONOS_STARK_ENROLL")). To check a published capsule root from its transcript without proving:

```sh
NONOS_ENROLL_PATHS=1 nonos-stark-enroll recompute zk_capsule_policy_root.bin.transcript
```

Not tested in this release.

The make rule for `ZK_CAPSULE_ROOT` calls `capsules` once with every capsule in `NONOS_ENROLLED_CAPSULES`, so the whole set shares one root; with `NONOS_TRUST_REUSE` set to 1 it only checks that the committed root exists ([`mk/20-build.mk:638-651`](../../mk/20-build.mk#L638-L651 "NONOS_TRUST_REUSE")). The [seal](../overview/glossary-rollback-index.md#seal) runs `kernel` and then `verify-kernel`, `bootloader` and then `verify-bootloader` ([`tools/nonos_seal/chain.py:58-74`](../../tools/nonos_seal/chain.py#L58-L74 "bootloader")).

## Who checks them

### At every capsule spawn

```mermaid
sequenceDiagram
    participant P as preflight
    participant G as attest_gate
    participant V as verify_capsule_attestation
    participant A as verify_against
    participant N as nox_verify
    participant E as enrolled_roots
    P->>G: spec, required_caps
    G->>V: trailer, ELF, required_caps
    V->>A: the vendor root
    A->>N: proof and public words
    N-->>A: accepted or a refusal code
    A-->>V: measurement or AttestError
    V->>E: only after a vendor refusal
    V-->>G: Proved or the vendor error
    G-->>P: Proved or AttestationRejected
```

`preflight` sorts the manifest namespace: `systems.nonos` and names under it are `Tier::Enrolled`, everything else `Tier::Publisher` ([`src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs:19-28`](../../src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs#L19-L28 "Publisher")). Both tiers end in the same `attest_gate`, with the manifest `required_caps` as the capability word of the context ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:77-87`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L77-L87 "required_caps"), [`src/services/registry/policy.rs:88-93`](../../src/services/registry/policy.rs#L88-L93 "required_caps")).

`attest_gate` refuses an empty trailer outright, and any refusal reaches `preflight` as `AttestationRejected`. It prints `[ZK-ATTEST] ok`, `none` or `FAIL` on the serial line with the capsule name and then the authority or the reason, and for a refused proof the `nox_verify` code ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:37-65`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L37-L65 "AttestationRejected")). The reasons are the strings of `AttestError`: missing, malformed, root unavailable, rejected, or `ProofRefused` with a code from 1 to 7 ([`src/security/capsule_attest/error.rs:28-41`](../../src/security/capsule_attest/error.rs#L28-L41 "ProofRefused")).

`verify_capsule_attestation` hashes the ELF once with BLAKE3, in serve units so that a long hash still answers [TLB shootdowns](../overview/glossary-stark-proof.md#tlb-shootdown) (`measure`, [`src/security/capsule_attest/measure.rs:26-32`](../../src/security/capsule_attest/measure.rs#L26-L32 "measure")). It tries the vendor root first and always; only when that refuses does it try `enrolled_roots`, the roots a person enrolled on this machine, and when none admits the capsule it returns the refusal of the vendor root ([`src/security/capsule_attest/verify.rs:19-61`](../../src/security/capsule_attest/verify.rs#L19-L61 "enrolled_roots")). Against the vendor root only a v5 trailer counts. Under an enrolled root, `enrolled` checks a trailer that starts with the local-build magic as a keyed tag of a build made on this machine, not as a STARK ([`src/security/capsule_attest/against_root.rs:38-49`](../../src/security/capsule_attest/against_root.rs#L38-L49 "enrolled")).

`verify_against` builds `capsule_context` from the measurement, the capability word and `POLICY_EPOCH`, and folds a v5 trailer with `verify_v5` under the root; any other trailer is refused as malformed. A development image (`nonos-dev-attest`, which `nonos-release` refuses) also takes a v4 trailer, path and STARK, from a tree enrolled before v5 ([`src/security/capsule_attest/path.rs:73-109`](../../src/security/capsule_attest/path.rs#L73-L109 "verify_v5")). A success is a `Proved`: the measurement and the `Authority` that vouched, kept as one value ([`src/security/capsule_attest/proved.rs:17-26`](../../src/security/capsule_attest/proved.rs#L17-L26 "Authority")). The spawn writes both into the attestation registry with `record_attested` once the process exists and before it can run (`record` in [`src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs:57-67`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflighted.rs#L57-L67 "record"), called by `install` at [`src/security/attest_registry/record.rs:31`](../../src/security/attest_registry/record.rs#L31 "record_attested")).

### Before the kernel runs

The loader check of the kernel trailer is in its verification module, which these pages do not describe. `attest_kernel` turns its result into a boot or a stop, in every mode ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:34-60`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L34-L60 "attest_kernel")). The `AttestPolicy` of the handoff carries the kernel root only when that gate ran and passed, and zero otherwise ([`nonos-bootloader/src/handoff/types/security.rs:52-68`](../../nonos-bootloader/src/handoff/types/security.rs#L52-L68 "AttestPolicy")). The kernel keeps a copy of the same check, `verify_kernel_self_attestation`: a v4 kernel trailer, `boot_context` over BLAKE3 of the image at `BOOT_EPOCH`, the path and then the proof, and nothing calls it ([`src/security/kernel_attest.rs:33-53`](../../src/security/kernel_attest.rs#L33-L53 "BOOT_EPOCH")).

### The loader, checked by the kernel

`membership` checks the loader slot the way the [spawn gate](../overview/glossary-rollback-index.md#spawn-gate) checks a capsule: `boot_context` over the Authenticode digest at `BOOT_EPOCH`, the path under the signed root, then the STARK with the bootloader kind ([`nonos-boot-measure/src/gate/membership.rs:26-59`](../../nonos-boot-measure/src/gate/membership.rs#L26-L59 "BOOT_EPOCH")). A refused proof is logged as 400 plus the `nox_verify` code (`BootError`, [`nonos-boot-measure/src/gate/error.rs:42-55`](../../nonos-boot-measure/src/gate/error.rs#L42-L55 "BootError")). Where the measurement and the root come from is on [Measured boot and the TPM](measured-boot-and-tpm.md).

### From userspace

`MkAttestPolicy` returns the root, epoch and depth of the kernel tree when the handoff marks them as checked, and those of the capsule tree (`sys_attest_policy`, [`src/syscall/microkernel/attest_policy.rs:27-46`](../../src/syscall/microkernel/attest_policy.rs#L27-L46 "sys_attest_policy")). Any caller with a valid token may ask (`MkAttestPolicy`, [`src/syscall/contract/cap_table/mk.rs:38-42`](../../src/syscall/contract/cap_table/mk.rs#L38-L42 "MkAttestPolicy")).

## The anonymous device proof

`nonos-device-attest` proves, to a verifier that learns nothing else, that an approved bootloader started the machine (a `Bootloader` slot in the loader tree), that an approved kernel runs on it (a `Kernel` slot in the kernel tree), that it is an enrolled device (a commitment to its secret is a leaf of a device registry), and that a tag is its tag for the verifier scope; which loader, which kernel and which device stay hidden from it, and one device has one tag per scope ([`nonos-device-attest/src/lib.rs:22-37`](../../nonos-device-attest/src/lib.rs#L22-L37 "Kernel")). The public side is `Statement`: the three roots, the registry depth, the verifier scope and context, and the tag, all absorbed before the first commitment, so a proof is bound to the verifier nonce ([`nonos-device-attest/src/statement.rs:24-55`](../../nonos-device-attest/src/statement.rs#L24-L55 "Statement")). It is proven at `N_QUERIES` 19 with a 28-bit grind and 5 extra blowup bits over a trace of `2^14` rows, and the registry ships at depth 20 ([`nonos-device-attest/src/params.rs:52-75`](../../nonos-device-attest/src/params.rs#L52-L75 "N_QUERIES")).

The proof shows that an approved chain exists and that the prover holds an enrolled secret. That this machine booted that chain is the [TPM](../overview/glossary-stark-proof.md#tpm) part: the TPM derives the [device secret](../overview/glossary-claim-epoch.md#device-secret) only under the release `PolicyAuthorize` over [PCR](../overview/glossary-linux-personality.md#pcr) 9 and this machine PCRs 0, 4 and 7 ([`nonos-device-attest/src/lib.rs:32-35`](../../nonos-device-attest/src/lib.rs#L32-L35 "PolicyAuthorize")). The derivation is on [Measured boot and the TPM](measured-boot-and-tpm.md).

The capsule that proves on the booted system is `nonos.prove`, namespace `systems.nonos.app.prove`. Its `CAPSULE_REQUIRED_CAPS` has no network bit, so the person brings the request in and the proof stays on the [data volume](../overview/glossary-claim-epoch.md#data-volume) ([`userland/capsule_prove/Capsule.mk:35-45`](../../userland/capsule_prove/Capsule.mk#L35-L45 "CAPSULE_REQUIRED_CAPS")). It is the one capsule allowed to hold `DeviceSecret`: `DEVICE_SECRET_BIT` 35 is refused in the caps of any other capsule at signing time ([`scripts/check_device_secret_cap.py:34-51`](../../scripts/check_device_secret_cap.py#L34-L51 "DEVICE_SECRET_BIT")), and the kernel answers the call only for a caller the vendor root proved (`device_secret_caller`, [`src/syscall/microkernel/device_proof/gate.rs:28-36`](../../src/syscall/microkernel/device_proof/gate.rs#L28-L36 "device_secret_caller")). Its [proof crate](../overview/glossary-peer-list.md#proof-crate), `proofs-prove_proofs`, passed 30 tests in this release flake checks; the tests of `nonos-device-attest` itself are not among those checks.

## Where the STARK code comes from

The kernel depends on `nox_verify` from the [STARKs repository](https://github.com/NON-OS/STARKs) (`nox_verify`, `Cargo.toml:917-921`). Every manifest names its `main` branch, and the one pin is the flake `starks` input (`flake.nix:24-32`), locked at `a41bb8bb0dacfea614acc6fb500d0b96abd78d2b` in `flake.lock`. `tools/nonos-starks-sync --check` fails when a lock or a manifest names another commit, and the flake check `starks-pin` runs it against `starks.rev` ([`tools/nix/checks.nix:463`](../../tools/nix/checks.nix#L463 "starks")).

Two crates in this tree are older or separate. `stark-attest` is the v3-era engine, crate `nonos-stark` in `stark-attest/crates/stark-core`; its README says the gates have moved to v4 trailers and `nox_verify`, and that it checks v3 trailers only ([`stark-attest/README.md:18-26`](../../stark-attest/README.md#L18-L26 "nox_verify")). `nonos-device-attest` takes `stark_proofs` and `nonos-stark` from STARKs, at the same pinned commit ([`nonos-device-attest/Cargo.toml:13-20`](../../nonos-device-attest/Cargo.toml#L13-L20 "stark_proofs")).

## What a trailer does not prove

- That the image is signed. Signatures are a separate check, on [Boot chain and signatures](boot-chain-and-signatures.md).
- What a capsule may do beyond the capability word bound into its context, or that its code behaves.
- Anything about a root the gate did not supply. The root is always the compiled-in of the gate or signed value.
- Which slot it is. The v3 path sits in the v4 trailer beside the proof, in the clear, so anyone holding a trailer learns the slot position and siblings.
- Freshness by epoch. `POLICY_EPOCH` and `BOOT_EPOCH` are both 1 ([`src/security/capsule_attest/layout.rs:20-21`](../../src/security/capsule_attest/layout.rs#L20-L21 "POLICY_EPOCH"), [`nonos-boot-measure/src/gate/membership.rs:28-29`](../../nonos-boot-measure/src/gate/membership.rs#L28-L29 "BOOT_EPOCH")); a new root at each enrollment does that work. See [Rollback protection](rollback-protection.md).

The path check rests on the collision resistance of Poseidon, and the soundness of the proof is the claim of the STARKs repository. No proof in this tree covers either.

## Development images

A [development image](../overview/glossary-claim-epoch.md#development-image) takes, for its kernel and loader, trailers that are the v1 path alone; its capsules carry v5 trailers as a release does, and it also takes a v4 capsule trailer from a tree enrolled before v5. The flake adds the kernel feature `nonos-dev-attest` to a profile with `dev` set, gives that profile the `dev-qemu` loader, and refuses `nonos-dev-attest` with any other loader ([`tools/nix/config.nix:142-168`](../../tools/nix/config.nix#L142-L168 "qemu")). The kernel refuses to compile it beside `nonos-release` with a `compile_error` (`src/profile_guards.rs`). Its capsule gate checks such a v4 trailer in `dev_v4`, path and STARK ([`src/security/capsule_attest/path.rs:94-109`](../../src/security/capsule_attest/path.rs#L94-L109 "dev_v4")). The seal sets `NONOS_ENROLL_PATHS` for such an image and refuses to seal it as a release ([`tools/nonos_seal/__main__.py:50-61`](../../tools/nonos_seal/__main__.py#L50-L61 "NONOS_ENROLL_PATHS")).

## Tests

- `proofs-nonos-attest-path`: 43 host tests of the path crate, known answers, tamper and hostile input. Passed in this release flake checks.
- `attest-poc`: the kernel self-attestation path on the host, enrolled, embedded with the real footer assembler, parsed and checked, and the attacks on each; it covers the path half only. Passed.
- `attest-battery`: the red-team battery and parser fuzz in `security/nonos-secops`, also the path half only; the STARK half is held by the `selftest` of the enroll tool ([`security/README.md:8-13`](../../security/README.md#L8-L13 "selftest")). Passed.
- `proofs-stark_proofs`: 198 host tests of the in-tree `userland/stark_proofs` crate, which tests the v3-era engine, not `nox_verify` and not the STARKs prover that shares its name. Passed.
- No flake check runs the STARK half of a gate, `nox_verify` over a real proof. The `selftest` does (`selftest`, [`nonos-stark-enroll/src/main.rs:40`](../../nonos-stark-enroll/src/main.rs#L40 "selftest")), and so does check D of the seal on every trailer it writes; no run of either is recorded for this commit.
- The booted refusal test boots a test kernel under QEMU and expects four refusals (`flip`, `extra_cap`, `kernel_kind`, `stale_epoch`) and one admission (`CASES`, [`nonos-ci/attest_refusal_check.py:26`](../../nonos-ci/attest_refusal_check.py#L26 "CASES")). It is the make target `nonos-mk-attest-refusal-run` (`ATTEST_REFUSAL_LOG`, [`mk/25-attest-refusal.mk:83-88`](../../mk/25-attest-refusal.mk#L83-L88 "ATTEST_REFUSAL_LOG")), and was not run for this release.
- Two Kani harnesses for `parse_v4` and the v3 reader live in `nonos-attest-path/src/kani_proofs.rs`; `Kani` runs in its own workflow, outside the flake checks (`tools/nix/checks.nix:5-7`), and was not run for this release.

## The loader kernel_verify gate

### Kernel self-attestation (`nonos-bootloader/src/kernel_verify/self_attest.rs`)

Kernel self-attestation is checked before the jump. A v4 trailer: the path is folded from this kernel leaf to the enrolled root, then the STARK proof of the same slot is checked over words built from the kernel bytes alone.

The enrolled kernel measurement root the boot chain trusts is provisioned by `build.rs` from `NONOS_KERNEL_ATTEST_ROOT`. Only a dev build may carry it zeroed, which accepts nothing. It is a static read through black_box, so it stays 32 contiguous bytes in the image where the build receipt finds it. `enrolled_root` is the root the gate folds to, for the handoff.

`verify_kernel_self_attestation` is true only when the path folds from exactly this kernel leaf to exactly this root and the STARK proof of that slot verifies.

The trailer of a development kernel is the path alone. The context is built from this kernel bytes as above and the path must fold to the same enrolled root; only the STARK proof is absent. `verify_kernel_path_only` is built only with dev-attest, which only the development loader policy turns on.

`proof_len` is the STARK proof length in a v4 kernel trailer, zero for any other bytes.

### The self-attestation trailer check (`nonos-bootloader/src/kernel_verify/trailer.rs`)

The kernel self-attestation trailer is carried in the image proof footer. `verify_kernel_self_attestation` checks that path trailer against the enrolled boot root. Without a valid one the gate refuses the kernel in every mode, development included. What was found is recorded as well as the verdict, so the boot screen can say which of the two it was.

### The attestation policy (`nonos-bootloader/src/kernel_verify/policy.rs`)

`attest_policy` reports what the kernel is told it was checked against. Everything is zero unless the path gate passed, so a dev boot that skipped it reports no root rather than one it never met. `kernel_attested` is whether the kernel measurement is enrolled under the boot root.

### The verify result (`nonos-bootloader/src/kernel_verify/types.rs`)

In `CryptoVerifyResult`: `path_attested` is the kernel self-attestation path verified against the enrolled root. `proof_present` is whether the proof footer of the image carried a self-attestation trailer. `proof_len` is that the STARK proof of the trailer in bytes, zero unless it reads as a v4 kernel trailer.

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Measured boot and the TPM](measured-boot-and-tpm.md)
- [Rollback protection](rollback-protection.md)
- [Device secrets and keys](device-secrets-and-keys.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Checking the security claims yourself](checking-the-claims.md)
