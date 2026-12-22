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

## Parts

- [The trailer, the v5 trailer, the three trees and who makes them](stark-attestation-trailers.md)
- [Who checks them, the anonymous device proof and the STARK code](stark-attestation-checks.md)
- [What a trailer does not prove, development images, tests and the loader gate](stark-attestation-limits.md)
- [The boot aggregate: one proof over every capsule manifest, checked before init](boot-aggregate.md)

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Measured boot and the TPM](measured-boot-and-tpm.md)
- [Rollback protection](rollback-protection.md)
- [Device secrets and keys](device-secrets-and-keys.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Checking the security claims yourself](checking-the-claims.md)
