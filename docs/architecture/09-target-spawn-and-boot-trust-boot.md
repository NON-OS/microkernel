# Spawn and boot trust: boot trust and PCR 14

How trust is carried from boot into the running system, and what the kernel no longer needs to hold.

## Boot trust

| Step | Today | Target |
|---|---|---|
| Kernel image signature and rollback index | Bootloader ([`nonos-bootloader/src/kernel_verify/verify.rs:32`](../../nonos-bootloader/src/kernel_verify/verify.rs#L32 "verify_kernel_crypto"), [`nonos-bootloader/src/kernel_verify/signature_message.rs:17`](../../nonos-bootloader/src/kernel_verify/signature_message.rs#L17 "signed_kernel_message")) | Unchanged; the image now also covers init, the pinned set and the boot package, as today it covers the embedded capsules |
| Rollback floor | Bootloader writes, kernel re-reads ([`src/security/tpm/boot_reads/floor.rs:66-72`](../../src/security/tpm/boot_reads/floor.rs#L66-L72 "rollback_floor")) | Bootloader writes; the tpm service reads ([migration/tpm-rollback-floor.md](migration/tpm-rollback-floor.md)) |
| Measured-boot verdict | Ring 0, halts on refusal ([`src/security/boot/loader_check/run.rs:45-55`](../../src/security/boot/loader_check/run.rs#L45-L55 "Refused"), [`src/kernel_core/init/entry/loader_refusal.rs:31`](../../src/kernel_core/init/entry/loader_refusal.rs#L31 "refuse_unchecked_loader")) | The attest service computes it from the handed-over log and a PCR read through tpm; init refuses to start the boot set on `Refused` or `NoEvidence` and powers off |
| Capsule measurements into PCR 14 | Ring 0 on every admission ([`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:49`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L49 "capsule_measure::admit")) | Ring 0 at `process_start`, one `PCR_Extend` at locality 1, from the kernel append-only log (see "PCR 14 and receipts") |
| Image capability ceiling | Ring 0, missing file means unrestricted (`src/security/image_ceiling/value.rs:42-53`) | Ring 0, required, generated from the catalogue ([migration/spawn-gate.md](migration/spawn-gate.md)) |

## PCR 14 and receipts

AgentProof receipts and the PCR 14 step of the nsh attestation replay the capsule event log against a quoted PCR 14 (`docs/agentproof/receipt-verify.md`, `docs/nsh/nsh-v1-attest.md`). Today the kernel extends PCR 14 on every admission, in ring 0 (`src/security/capsule_measure/extend.rs:44`, called from [`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:49`](../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L49 "capsule_measure::admit")). If the whole TPM driver moved to a userland service, that service would decide what reaches PCR 14, and a compromised one could skip an extend, reorder extends, or extend a digest that never ran. A quote would then prove only what the service chose to say.

The target therefore keeps two things in ring 0:

1. **The measurement log and its root.** For every `process_start` the kernel appends `(sequence, pid, D_load, D_file, class mask, authority, creator digest)` to an append-only log in the measurement table and folds it into a running root, `R_n = BLAKE3(R_{n-1} || entry_n)`. The log is readable by attest through a read-only MemoryObject and writable by nothing but the kernel. This is the attestation registry of the today made append-only.
2. **One TPM command: `PCR_Extend` of PCR 14 with `entry_n` digest,** issued by the kernel before the first instruction of the process, at locality 1. The userland tpm service holds only the locality-0 register page; the locality arbitration of the TPM (the `TPM_ACCESS` request and release protocol of the FIFO and CRB interfaces) serialises the two, so the kernel needs no lock shared with userland. This is about 300 lines of command code, against the 5,674 of the driver of the today.

What each party can then do:

| A compromised tpm or attest service could | Effect |
|---|---|
| Skip an extend | Not possible: the kernel extends |
| Reorder extends | Not possible: the kernel extends in log order before each start |
| Extend PCR 14 with an extra digest at locality 0 | Detected: the log no longer replays to the quoted PCR 14, so receipt and nsh verification fail closed. Availability, not integrity |
| Withhold or forge a quote | A forged quote fails the AK signature check; a withheld one is a denial of service |
| Report a different log | Detected: the log must replay to the quoted PCR 14, and the root of the kernel `R_n` is in the measurement table, which the verifier can also read through the report of attest |

What the kernel root guarantees on its own, without the TPM: the sequence of every image that started, with its digests, since boot, as observed by the kernel. What the quote adds: that this sequence ran on this machine after this measured boot chain (PCRs 0 to 7) and that the kernel itself was the measured one. The binding between them is the replay: a verifier recomputes PCR 14 from the log entries and compares it with the quoted value, as the receipt and nsh verifiers do today.

Whether locality 1 is available depends on the platform TPM interface; where it is not, the kernel extends at locality 0 and the tpm service must be stopped from mapping the TPM page while the kernel extend runs, which reintroduces a shared lock. [14-open-questions.md](14-open-questions.md) keeps this as a platform check.

## The rule for kernel-recorded facts

A fact the kernel records, a measurement, the measured set of a family, the grants of a holder, is never silently dropped because it arrived before the thing it belongs to existed. It is either refused, so the operation that produced it fails, or buffered against an owner that does exist. A seal gap in the Linux personality violated this: the seal ignored a program measured before its family was reserved ([`src/process/foreign/seal/absorb.rs:72-76`](../../src/process/foreign/seal/absorb.rs#L72-L76 "measured"), with the family reserved only at `src/process/foreign/spawn_guest.rs:32`), so the measured set of a sealed run could omit its main program. Every append to the measurement log and the family sets in the target follows the rule.

## What the kernel no longer needs

ELF parsing, relocation and RELRO walks; every TPM command but one; certificate, manifest and trailer parsing; Ed25519, ML-DSA-65 and P-256 verification; the STARK verifier and Merkle path folding; the admission cache; dev and local roots; the 168-capsule trust set as typed constants. Of the crypto, the kernel keeps BLAKE3 for the load digest and the log root, and its RNG.
