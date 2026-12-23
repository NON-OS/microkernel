# Security

NONOS protects what runs, the data a machine keeps and where the machine is on the network: the kernel admits only signed and attested code, holds each capsule to the capability word its manifest grants, and seals the data volume under a key the TPM derives ([assets](../overview/threat-model-assets.md#assets)). It defends against a hostile capsule, app or Linux program, a device that tries DMA outside its grants where a remapping unit is in service, an observer of connections made under Nym or Tor, someone who reads the disk of a machine that is off, and a kernel or capsule changed after it was signed and enrolled ([in scope](../overview/threat-model-in-scope.md#in-scope)). It does not defend against firmware, a CPU or a TPM that lies, physical access to a running machine, or timing side channels between capsules ([out of scope](../overview/threat-model-in-scope.md#out-of-scope)).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Firmware["UEFI firmware"] -->|"Secure Boot, when on"| Loader["NONOS loader"]
    Firmware -->|"measures loader, PCR 4"| Tpm["TPM"]
    Loader -->|"Ed25519, ML-DSA-65, STARK, rollback floor"| Kernel["kernel"]
    Loader -->|"extends kernel hash, PCR 9"| Tpm
    Tpm -->|"PCR-bound machine key"| Kernel
    Record["boot-root record"] -->|"P-256 signed loader root"| Kernel
    Kernel -->|"checks loader slot"| Loader
    Cert["ID certificate and manifest"] -->|"Ed25519 and ML-DSA-65"| Kernel
    Kernel -->|"v5 path, capability ceiling"| Capsule["running capsule"]
    Capsule -->|"every system call: capability token"| Kernel
    Kernel -->|"any check fails"| Stop["refused"]
    class Kernel ring0
    class Capsule ring3
    class Loader,Tpm,Record,Cert trusted
    class Stop refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

The loader stops the boot on a bad kernel signature in every mode but Development, on a rollback index below the TPM floor where a TPM holds one (Hardened and Air-Gapped require it), and on a bad attestation trailer in every mode, a release loader also requiring its STARK proof; the kernel then checks the loader against the signed boot-root record before any program starts, and checks every capsule before it spawns one ([`verify_signature`](../../nonos-bootloader/src/boot/crypto/signature/verify.rs#L25-L40 "verify_signature"), [`check_bootloader`](../../src/security/boot/loader_check/run.rs#L28-L31 "check_bootloader"), [`preflight.rs:40`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L40 "NONOS_PRODUCTION_POLICY")). [The trust model](security-the-trust-model.md) and [its continuation](security-the-trust-model-2.md) walk the chain link by link.

## Boot and attestation

| Page | What it answers |
|---|---|
| [Boot chain and signatures](boot-chain-and-signatures.md) | who checks each stage of a boot, with which Ed25519, ML-DSA-65 or P-256 key, and what each refusal does |
| [Deterministic signing and enrollment](signing-determinism.md) | why the build host ML-DSA-65 and P-256 signatures and its enrollment are deterministic, and what that costs |
| [Rollback protection](rollback-protection.md) | how an older signed kernel, loader tree or trust anchor is held below a TPM floor that NONOS itself never lowers, and what happens with no TPM or a cleared one |
| [Rollback floor authorisation](rollback-floor-authorisation.md) | the migration NKA-2026-006 asks for: who may write the floor, steps 1 and 2 in the tree, 3 to 5 later |
| [Measured boot and the TPM](measured-boot-and-tpm.md) | which PCRs are extended, the kernel check of the loader, the machine key, the device secret and the attestation key |
| [STARK attestation](stark-attestation.md) | the Poseidon tree, the v4 and v5 trailers, and how the kernel, loader and capsule gates use them |
| [STARK transcripts](stark-transcripts.md) | why the separate FRI transcript of the kernel profile is sound, and its error bound |
| [Boot aggregate](boot-aggregate.md) | the one proof a development twin checks over every capsule manifest before init, what it binds and its numbers |
| [Soundness of every proof in use](proof-soundness.md) | the provable and conjectured bits of each STARK a trust path, tool or test checks, side by side |
| [Kernel attestation profile v2](kernel-profile-v2.md) | a design, not yet code, to bring the kernel and loader gates to 100 provable bits |

## Isolation

| Page | What it answers |
|---|---|
| [Capsule isolation](capsule-isolation.md) | how one capsule is kept from another; parts: [address spaces](capsule-isolation-address-spaces.md), [the capability check](capsule-isolation-the-capability-check.md) and [continued](capsule-isolation-the-capability-check-2.md), [IPC](capsule-isolation-ipc-who-may.md), [drivers and the IOMMU](capsule-isolation-drivers-the-broker.md) and [continued](capsule-isolation-drivers-the-broker-2.md), [the Linux sandbox](capsule-isolation-the-linux-personalitys.md), [what it does not cover](capsule-isolation-what-isolation-does.md) |
| [Service names](service-names.md) | who may hold a service name, and what a capsule loaded from the store may declare |
| [Agora threats](agora-threats.md) | what an app, a peer or a publisher can try against the Marketplace, what stops it, and which test fails without the defence |

## Privacy and network

| Page | What it answers |
|---|---|
| [Privacy: every way off the machine](privacy.md) | each capsule that holds Network and each place the image reaches; parts: [the capsules](privacy-capsules.md), [unprompted](privacy-unprompted.md), [on request](privacy-on-request.md), [names that dial nothing](privacy-inert.md), [the threat model](privacy-threat-model.md) |
| [Privacy guarantees](privacy-guarantees.md) | each promise about leaving no trace, with its proof and whether it was booted, host-tested or is design only; its records are under `privacy-evidence/` |
| [How the Nym and Tor transports are built](anonymity-transports.md) | the two anonymity transports and their wire cryptography; parts: [Nym](anonymity-transports-nym.md), [Tor](anonymity-transports-tor.md) |
| [TLS and certificate trust](tls-and-certificates.md) | the TLS 1.3 client capsules share, the chain check, the roots and the clock |

## Keys and crypto

| Page | What it answers |
|---|---|
| [Device secrets and keys](device-secrets-and-keys.md) | where each secret lives, what protects it, what is lost at power off and what shutdown wipes |
| [Randomness and cryptography](randomness-and-cryptography.md) | where random bytes come from and which code runs which algorithm; parts: [generators](randomness-generators.md), [a missing source](randomness-when-missing.md), [services and calls](randomness-services.md), [algorithms and tests](randomness-algorithms.md) |
| [Post-quantum cryptography](post-quantum.md) | which primitives hold against a quantum computer and where each sits; [what is still classical](post-quantum-limits.md) and why |
| [Private NOX transfers](private-transfers.md) | the shielded pool: [specification](private-transfers/spec.md), [notes](private-transfers/notes.md), [privacy](private-transfers/privacy.md), [threat model](private-transfers/threat-model.md), [risks](private-transfers/risks.md), [no admin](private-transfers/admin.md), [no one needed](private-transfers/independence.md), [gas](private-transfers/gas.md), [Lean](private-transfers/lean.md), [audit scope](private-transfers/audit-scope.md), [future designs](private-transfers/future.md) |

## Audits and limits

| Page | What it answers |
|---|---|
| [Protections and limits](protections-and-limits.md) | what NONOS addresses and what it does not; parts: [how to read it](protections-and-limits-how-to-read.md), [not addressed](protections-and-limits-what-nonos-does.md), [checking a running machine](protections-and-limits-checking-a-running.md) |
| [Checking the security claims yourself](checking-the-claims.md) | the tools that test the claims and what they printed; parts: [what you need](checking-the-claims-what-you-need.md), [ring 0 budget](checking-the-claims-ring-0-stays.md), [capabilities enforced](checking-the-claims-every-capability-and.md) and [continued](checking-the-claims-every-capability-and-2.md), [a removed control](checking-the-claims-a-removed-control.md), [a boot sends nothing](checking-the-claims-a-boot-sends.md), [an amnesic boot](checking-the-claims-an-amnesic-boot.md), [signed artifacts](checking-the-claims-signed-artifacts-verify.md) and [continued](checking-the-claims-signed-artifacts-verify-2.md), [attestation proofs](checking-the-claims-attestation-proofs.md), [the whole image](checking-the-claims-the-whole-image.md) and [continued](checking-the-claims-the-whole-image-2.md), [a running machine](checking-the-claims-what-a-running.md) and [continued](checking-the-claims-what-a-running-2.md) |
| [The self-test](self-test.md) | three boots in which a program tries what an attacker would, and the checker that passes only when every attempt is refused |
| [Timing channels and WCET](timing.md) | what is proved about time, what the kernel does against speculation without a proof, and what is not done |
| [Holes ledger](holes.md) | one row per finding in what the standard image runs, closed only by a fix and a test that fails on the code before it |
| [Standard image inventory](inventory-standard.md) | the 109 components of the standard profile, their size, unsafe sites and capability ceilings |
| [Driver audit, 2026-10-11](audits/drivers/README.md) | kernel DMA and interrupt isolation, the grant broker, IPC to driver endpoints, and 32 drivers and libraries |
| [Reporting a vulnerability](reporting-a-vulnerability.md) | how to report a security bug in private |

## About this section

[Pages in this section](security-pages-in-this.md) gives each page a paragraph, and [Where to start](security-where-to-start.md) suggests an order for a reviewer, a person keeping data, a network user, a driver author and a reporter. The threat model these pages answer is [Threat model](../overview/threat-model.md).
