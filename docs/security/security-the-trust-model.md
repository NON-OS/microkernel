# Security: The trust model

Part of [Security](README.md).

## The trust model

NONOS trusts a short chain of code. Each link starts the next, and the kernel
checks everything that runs above it.

The UEFI firmware starts the machine. NONOS cannot inspect or contain it. What
NONOS can do is bind secrets to what was measured at boot: the [machine
key](../overview/glossary-linux-personality.md#machine-key) is derived under a
[TPM](../overview/glossary-stark-proof.md#tpm) policy over `BOUND_PCRS`,
[PCR](../overview/glossary-linux-personality.md#pcr) 0, 4, 7 and 9, which the
code describes as the firmware code, the boot manager the firmware measured, the
[Secure Boot](../overview/glossary-rollback-index.md#secure-boot) policy and the
kernel hash the bootloader extends
(`src/security/tpm/machine_key/pcrs.rs:21-24`). A changed firmware, NONOS
bootloader or kernel therefore gets a different key. [Measured boot and the
TPM](measured-boot-and-tpm.md) has the details.

The NONOS bootloader loads the kernel. It stops the boot when the kernel
signature fails or its [rollback
index](../overview/glossary-rollback-index.md#rollback-index) is below the TPM
floor, in every mode but Development, and when its STARK trailer fails, in every
mode (`verify_signature` in
[`nonos-bootloader/src/boot/crypto/signature/verify.rs:25-40`](../../nonos-bootloader/src/boot/crypto/signature/verify.rs#L25-L40 "verify_signature"), `enforce_floor` in
[`nonos-bootloader/src/boot/crypto/rollback/floor.rs:30-42`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L30-L42 "enforce_floor"), `attest_kernel` in
[`nonos-bootloader/src/boot/attestation/kernel_gate.rs:34-60`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L34-L60 "attest_kernel")). The checks that
reach those verdicts sit in the loader verification module, which these pages
do not describe; [Boot chain and signatures](boot-chain-and-signatures.md) and
[Rollback protection](rollback-protection.md) say what the loader does with each
one. Before any program starts, the kernel checks the bootloader in turn against
the signed [boot-root
record](../overview/glossary-boot-root-record.md#boot-root-record), and stops
when that check fails (`check_bootloader` in
[`src/security/boot/loader_check/run.rs:28-31`](../../src/security/boot/loader_check/run.rs#L28-L31 "check_bootloader")).

The kernel runs in ring 0 and is trusted. It admits a
[capsule](../overview/glossary-boot-root-record.md#capsule) only after
`verify_id_cert` has checked its [NONOS ID
certificate](../overview/glossary-linux-personality.md#nonos-id-certificate) and
`verify_with_publisher_measured` has checked its
[manifest](../overview/glossary-linux-personality.md#manifest) and its image
([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:43-67`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L43-L67 "DeclaredEndpoint")). The
signature policy it passes, `NONOS_PRODUCTION_POLICY`, requires both an Ed25519
and an ML-DSA-65 signature ([`src/security/nonos_id_cert/policy.rs:28-29`](../../src/security/nonos_id_cert/policy.rs#L28-L29 "NONOS_PRODUCTION_POLICY")). The
[capabilities](../overview/glossary-boot-root-record.md#capability) a manifest
asks for must fit under the
[ceiling](../overview/glossary-boot-root-record.md#capability-ceiling) in that
certificate, or `check_ceiling` refuses the capsule
([`src/security/capsule_manifest/verify/caps.rs:25-33`](../../src/security/capsule_manifest/verify/caps.rs#L25-L33 "check_ceiling")).

Capsules run in ring 3, each in its own address space, and hold only the
capability bits their verified manifest granted. Every NONOS system call passes
through one `dispatch` function, which refuses with `EPERM` when the caller
[capability token](../overview/glossary-boot-root-record.md#capability-token)
does not admit that call ([`src/syscall/contract/dispatch.rs:35-44`](../../src/syscall/contract/dispatch.rs#L35-L44 "dispatch")). A capsule
with no bits can compute, and every call it makes except `MkTtyQuery` is
refused.

Linux programs run as guests of the [Linux
personality](../overview/glossary-linux-personality.md#linux-personality). The
kernel creates each guest with an empty capability set through `install_spawn`
([`src/process/foreign/spawn_guest.rs:42-44`](../../src/process/foreign/spawn_guest.rs#L42-L44 "install_spawn")), so a guest reaches nothing except
through the capsule that answers its system calls.
