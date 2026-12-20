# NØNOS documentation: a security reviewer

The path for a person who checks what NØNOS claims, what holds each claim
and where the claims stop. Each step names the pages; each page cites the
code. Two checks to start from: the loader resets the machine rather than
start a kernel whose measurement is not enrolled under the boot root, and
checks the STARK proof in a release build and the path alone in a
development build ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:62`](../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L62 "fatal_reset"),
[`nonos-bootloader/src/kernel_verify/trailer.rs:31`](../nonos-bootloader/src/kernel_verify/trailer.rs#L31 "dev-attest")); a call whose capability the caller does not hold is refused
with EPERM, and a native capsule that calls outside its signed manifest is
ended with SIGSYS ([`src/syscall/contract/dispatch.rs:35`](../src/syscall/contract/dispatch.rs#L35 "dispatch")).

## The claims and their limits

1. [Threat model](overview/threat-model.md), then [security](security/README.md).
2. [Protections and limits](security/protections-and-limits.md): what NØNOS
   protects against, the code that does it, and the known gaps.
3. [Holes](security/holes.md): the open findings.

## The trust path

1. [Boot chain and signatures](security/boot-chain-and-signatures.md),
   [STARK attestation](security/stark-attestation.md),
   [rollback protection](security/rollback-protection.md) and
   [measured boot and the TPM](security/measured-boot-and-tpm.md).
2. [Capsule isolation](security/capsule-isolation.md),
   [capabilities](kernel/capabilities.md) and
   [object capabilities](kernel/object-capabilities.md), [the IOMMU](kernel/iommu.md) and
   [signing and publisher keys](userland/signing-and-publisher-keys.md).
3. [Device secrets and keys](security/device-secrets-and-keys.md) and
   [randomness and cryptography](security/randomness-and-cryptography.md).

## What leaves the machine

[TLS and certificate trust](security/tls-and-certificates.md),
[the Nym and Tor transports](security/anonymity-transports.md) and
[the privacy guarantees](security/privacy-guarantees.md).

## Check it yourself

1. [Checking the claims](security/checking-the-claims.md): the tools that
   test each claim, and how to run them.
2. [Reproducible builds](build/reproducible-builds.md) and [the SBOM](build/sbom.md).
3. [The 0.9.4 security rows](release/0.9.4/security.md).

A finding goes to [reporting a vulnerability](security/reporting-a-vulnerability.md).
