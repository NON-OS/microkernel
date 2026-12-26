# STARK attestation: the trailers and who makes them

This page covers the attestation trailer, the v5 trailer, the three policy trees and the tools that make the trailers.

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

All three root files sit under `nonos-data/trust/policy/` (`ZK_CAPSULE_ROOT`, [`mk/00-config.mk:113-137`](../../mk/00-config.mk#L113-L137 "ZK_CAPSULE_ROOT")). Each tree has depth 8, so 256 leaves (`DEPTH`, [`nonos-stark-enroll/src/context.rs:21-24`](../../nonos-stark-enroll/src/context.rs#L21-L24 "DEPTH")).

The kernel compiles the capsule [policy root](../overview/glossary-peer-list.md#policy-root) in as a static read through `black_box`, so it stays 32 contiguous bytes, and a file of another length fails the build (`ROOT`, [`src/crypto/util/constant_time/barriers.rs:73-77`](../../src/crypto/util/constant_time/barriers.rs#L73-L77 "black_box")). The loader compiles the kernel root in as `KERNEL_ATTEST_ROOT`. A loader built without `dev-mode` or `dev-qemu` fails to build when that root is not given or is all zero, and any loader build fails on a root file that is not 32 bytes (`generate_kernel_attest_root`, [`nonos-bootloader/build.rs:21-53`](../../nonos-bootloader/build.rs#L21-L53 "generate_kernel_attest_root")). The comment above that function says a development build boots on signature trust alone; that is out of date, since `attest_kernel` refuses an unattested kernel in every mode. The kernel is enrolled from a frozen copy, `kernel.enrolled.elf`, so a relink in the middle of a build cannot change the bytes under the proof (`KERNEL_ATTEST_STAMP`, [`mk/20-build.mk:965-977`](../../mk/20-build.mk#L965-L977 "KERNEL_ATTEST_STAMP")).

The loader tree cannot live in the loader, whose measurement would then depend on a root that depends on it. Its root is embedded in nothing; the release signs it into the [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record), as `bootloader` in the enroll tool explains ([`nonos-stark-enroll/src/commands.rs:62-70`](../../nonos-stark-enroll/src/commands.rs#L62-L70 "bootloader")).

## Who makes the trailers

`nonos-stark-enroll` is the host tool that builds the trees and writes the trailers, the step called [enrollment](../overview/glossary-dma-pool.md#enrollment). It links `nonos-attest-path` with its `alloc` feature, `nonos-boot-measure`, `nonos-proof-verify` to check every trailer again before it is written, from the STARKs repository at a pinned revision the verifier `nox_verify` and the format 8 AIR `air8` and engine `stark8` with `parallel`, and the format 7 aggregate engine from `stark-attest` with `parallel` ([`nonos-stark-enroll/Cargo.toml:20-30`](../../nonos-stark-enroll/Cargo.toml#L20-L30 "nox_verify")).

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

The transcript, headed `nonos-policy-transcript v2`, records the depth, both epochs, the pad seed, every slot and the root, since nothing in a tree is secret (`render`, [`nonos-stark-enroll/src/transcript.rs:26-49`](../../nonos-stark-enroll/src/transcript.rs#L26-L49 "render")). `recompute` rebuilds the root through the same `enroll`, so it proves every slot again unless `NONOS_ENROLL_PATHS` is 1, which builds the paths alone ([`nonos-stark-enroll/src/transcript.rs:28-68`](../../nonos-stark-enroll/src/transcript.rs#L28-L68 "enroll"), [`nonos-stark-enroll/src/policy.rs:69-77`](../../nonos-stark-enroll/src/policy.rs#L69-L77 "NONOS_ENROLL_PATHS")). The make rules build the tool at `NONOS_STARK_ENROLL`, under `nonos-stark-enroll/target/` ([`mk/00-config.mk:112`](../../mk/00-config.mk#L112 "NONOS_STARK_ENROLL")). To check a published capsule root from its transcript without proving:

```sh
NONOS_ENROLL_PATHS=1 nonos-stark-enroll recompute zk_capsule_policy_root.bin.transcript
```

Not tested in this release.

The make rule for `ZK_CAPSULE_ROOT` calls `capsules` once with every capsule in `NONOS_ENROLLED_CAPSULES`, so the whole set shares one root; with `NONOS_TRUST_REUSE` set to 1 it only checks that the committed root exists ([`mk/20-build.mk:638-651`](../../mk/20-build.mk#L638-L651 "NONOS_TRUST_REUSE")). The [seal](../overview/glossary-rollback-index.md#seal) runs `kernel` and then `verify-kernel`, `bootloader` and then `verify-bootloader` ([`tools/nonos_seal/chain.py:58-74`](../../tools/nonos_seal/chain.py#L58-L74 "bootloader")).
