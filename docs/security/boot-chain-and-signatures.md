# Boot chain and signatures

Each stage of a NONOS boot is checked: with [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) on, the firmware checks the loader; the loader checks the kernel before it jumps; the kernel checks the loader that started it before any program runs; and the kernel checks every [capsule](../overview/glossary-boot-root-record.md#capsule) before it spawns one.

## The chain

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    A[UEFI firmware] --> B[BOOTX64.EFI]
    B --> C[run_crypto_verification]
    C --> D[attest_kernel]
    D --> E[commit_rollback]
    E --> F[check_bootloader]
    F --> G[verify_id_cert]
    G --> H[verify_with_publisher_measured]
    H --> I[attest_gate]
    I --> J[spawn_verified]
```

The UEFI firmware starts the loader, `BOOTX64.EFI`. With Secure Boot on, the firmware first checks the loader signature against the keys enrolled in it. The loader `run_verified_boot` reads the kernel, runs `run_crypto_verification` for the signature and the [rollback index](../overview/glossary-rollback-index.md#rollback-index), then `attest_kernel` for the kernel STARK trailer, parses the ELF, runs `commit_rollback` to raise the [TPM](../overview/glossary-stark-proof.md#tpm) floor, and only then prepares the [handoff](../overview/glossary-amnesic-boot.md#handoff) ([`nonos-bootloader/src/entry/pipeline.rs:21-41`](../../nonos-bootloader/src/entry/pipeline.rs#L21-L41 "commit_rollback")).

Early in `microkernel_main`, right after the installer check and before any userspace, the kernel runs `check_bootloader`, its own check of the loader that started it; no userspace starts when that check fails ([`src/kernel_core/init/entry/microkernel_main.rs:26-31`](../../src/kernel_core/init/entry/microkernel_main.rs#L26-L31 "microkernel_main")). Every capsule then passes `preflight::run`, which calls `verify_id_cert`, `verify_with_publisher` and `attest_gate` in that order ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:40-85`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L40-L85 "verify_id_cert")). `spawn_verified` asks `profile_gate::check` whether the boot mode lets the capsule start at all, and creates the process only after all three checks pass ([`src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs:52-82`](../../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L52-L82 "check")).

## Parts

- [Algorithms, the kernel image, keys and the verdict of the loader](boot-chain-and-signatures-kernel.md)
- [Secure Boot, the loader check, capsules, refusals and limits](boot-chain-and-signatures-capsules.md)

## See also

- [Deterministic signing and enrollment](signing-determinism.md)
- [Rollback protection](rollback-protection.md)
- [STARK attestation](stark-attestation.md)
- [Measured boot and the TPM](measured-boot-and-tpm.md)
- [Device secrets and keys](device-secrets-and-keys.md)
- [Capsule isolation](capsule-isolation.md)
- [Signing and publisher keys](../userland/signing-and-publisher-keys.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [Boot modes](../install/boot-modes.md)
- [The seal](../build/seal.md)
- [Checking the security claims yourself](checking-the-claims.md)
