# Design principles: Everything that runs is signed and measured

Part of [Design principles](design-principles.md).

## Everything that runs is signed and measured

A capsule runs only after `spawn_verified` has passed it through `preflight`.
Before that, the profile gate refuses a capsule the menu entry of the boot rules out,
such as a network driver on an Air-Gapped boot (`check` in
[`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:31-45`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L31-L45 "check")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant S as spawn_verified
    participant P as preflight
    participant G as attest_gate
    participant R as record_attested
    S->>P: certificate, manifest and ELF
    P->>P: verify_id_cert, then verify_with_publisher_measured
    P->>G: the capsule and its trailer
    G-->>P: measurement and authority, or AttestationRejected
    P-->>S: install_caps from the manifest
    S->>R: pid, measurement and capabilities
```

1. `verify_id_cert` checks the capsule [NONOS ID
   certificate](glossary-linux-personality.md#nonos-id-certificate) against the [trust
   anchor](glossary-stark-proof.md#trust-anchor) under `NONOS_PRODUCTION_POLICY`, which
   requires both Ed25519 and ML-DSA-65
   ([`src/security/nonos_id_cert/policy.rs:28-29`](../../src/security/nonos_id_cert/policy.rs#L28-L29 "NONOS_PRODUCTION_POLICY")).
2. `verify_with_publisher_measured` checks the manifest and the ELF image under the same
   policy and returns `install_caps`, the capabilities to install
   ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:69-80`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L69-L80 "install_caps")).
3. The capsule and its trailer then pass `attest_gate`: an empty [attestation
   trailer](glossary-amnesic-boot.md#attestation-trailer), or one whose proof does not
   verify, ends the spawn with `AttestationRejected`
   ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:36-47`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L36-L47 "AttestationRejected")).
   A capsule in the `systems.nonos` namespace goes straight to it; any other is
   in the publisher tier and reaches the same gate through `publisher_gate`
   ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:82-88`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L82-L88 "publisher_gate"),
   [`src/kernel_core/process_spawn/capsule_spawn/runner/publisher_gate.rs:24-37`](../../src/kernel_core/process_spawn/capsule_spawn/runner/publisher_gate.rs#L24-L37 "publisher_gate")).
4. Once a pid exists, `record_attested` writes the capsule measurement and
   capabilities into the attestation registry
   ([`src/security/attest_registry/record.rs:31`](../../src/security/attest_registry/record.rs#L31 "record_attested")). The measurement is the BLAKE3
   digest of the ELF (`measure` in
   [`src/security/capsule_attest/image/measured.rs:72-78`](../../src/security/capsule_attest/image/measured.rs#L72-L78 "measure")).

The [Linux personality](glossary-linux-personality.md#linux-personality) holds Linux programs to
the same rule. A program read from the store runs only if the trailer kept
beside it verifies, and an exec of one that does not gets EPERM (`resolve` in
[`userland/capsule_linux/src/linux/call/spawn/exec_resolve.rs:46-66`](../../userland/capsule_linux/src/linux/call/spawn/exec_resolve.rs#L46-L66 "resolve")). The
built-in BusyBox is part of the measured image of the personality itself.

The kernel image comes before any of this. The loader menu names Ed25519,
ML-DSA-65, STARK, rollback and RNG as the checks for every entry that boots
(`STD` in `nonos-bootloader/src/bootmenu/entries.rs:58-59`), and [Boot chain and
signatures](../security/boot-chain-and-signatures.md) covers the loader side.
The loader itself carries no NONOS signature: it is signed only for [Secure
Boot](glossary-rollback-index.md#secure-boot), when the [seal](glossary-rollback-index.md#seal) holds a db
key. It is held to its own [STARK proof](glossary-stark-proof.md#stark-proof) slot instead,
which the kernel checks under the signed [boot-root
record](glossary-boot-root-record.md#boot-root-record) before any program starts
(`check_bootloader` in [`src/security/boot/loader_check/run.rs:28-31`](../../src/security/boot/loader_check/run.rs#L28-L31 "check_bootloader")).

The limit: a `dev` image admits capsules on their path alone, without the STARK
proof, and the seal refuses it for release ([`tools/nix/config.nix:150-157`](../../tools/nix/config.nix#L150-L157 "dev")). Its
loader is built with `dev-attest`, which the comment above it describes as
taking the kernel path-only trailer the same way, and with `dev-mode`, which
boots an unsigned kernel when F12 is held and Secure Boot is off (`dev-qemu` in
[`nonos-bootloader/Cargo.toml:73-77`](../../nonos-bootloader/Cargo.toml#L73-L77 "dev-mode")).
