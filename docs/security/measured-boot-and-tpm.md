# Measured boot and the TPM

NONOS uses a [TPM](../overview/glossary-stark-proof.md#tpm) 2.0 to record which kernel the loader admitted, to check the loader that started the kernel, to derive keys that exist only in one boot state, and to sign quotes; without a TPM every mode but Hardened and Air-Gapped still boots, and the last table on this page says what is lost.

## PCRs

| PCR | Extended by | Used by NONOS for |
|---|---|---|
| 0 | the firmware | the [machine key](../overview/glossary-linux-personality.md#machine-key), the [device secret](../overview/glossary-claim-epoch.md#device-secret), quotes |
| 1, 2 | the firmware | quotes |
| 4 | the firmware, once for each UEFI application it starts | the kernel check of its loader, the machine key, the device secret |
| 7 | the firmware, for the [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) state | the machine key, the device secret, quotes |
| 9 | the loader, once, for the kernel it admitted | the machine key, the approval of the device secret |

The firmware hashes every UEFI application it starts with the PE Authenticode SHA-256, extends [PCR](../overview/glossary-linux-personality.md#pcr) 4 with it and logs an event, as the header of the boot-measure crate says, whose `authenticode` module rebuilds that digest ([`nonos-boot-measure/src/lib.rs:32-38`](../../nonos-boot-measure/src/lib.rs#L32-L38 "authenticode")). The kernel reads PCR 4 from the SHA-256 bank with `pcr4` ([`src/security/tpm/boot_reads/pcr4.rs:25-52`](../../src/security/tpm/boot_reads/pcr4.rs#L25-L52 "TPM_CC_PCR_READ")). The machine key binds `BOUND_PCRS`, PCRs 0, 4, 7 and 9 ([`src/security/tpm/machine_key/pcrs.rs:24-27`](../../src/security/tpm/machine_key/pcrs.rs#L24-L27 "BOUND_PCRS")). The device secret binds `APPROVED_PCRS`, PCR 9, and `MACHINE_PCRS`, PCRs 0, 4 and 7 ([`src/security/tpm/device_secret/consts.rs:42-46`](../../src/security/tpm/device_secret/consts.rs#L42-L46 "MACHINE_PCRS")); a data volume handover binds PCR 9 the same way and `HANDOVER_PCRS`, PCRs 0 and 7 ([`src/security/tpm/device_secret/consts.rs:46`](../../src/security/tpm/device_secret/consts.rs#L46 "HANDOVER_PCRS")). A quote covers `QUOTED_PCRS`, PCRs 0, 1, 2, 4, 7, 8, 9 and 14 (`src/security/attest_doc/document_consts.rs`), read first with `read_pcrs` (`src/security/tpm/boot_reads/pcrs.rs`). Nothing in the kernel TPM code extends a PCR.

## PCR 9: the admitted kernel

`attest_kernel` extends PCR 9 once, in `measure_admitted_kernel`, after the kernel STARK trailer has passed, and only when the loader found measured boot active ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:76-80`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L76-L80 "measure_admitted_kernel")). The data is 64 bytes, the kernel BLAKE3 hash then the kernel root the loader was built with. The loader hashes it with SHA-256 and the firmware TCG2 extend hashes it again, so on a PCR 9 that starts at zero, as `measure_admitted_kernel` documents ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:76-85`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L76-L85 "measure_admitted_kernel")):

```text
PCR9 = SHA-256(0^32 || SHA-256(SHA-256(kernel_blake3 || kernel_attest_root)))
```

That value is the same on every machine for one release, which is what lets a release sign it. `kernel_pcr9` in the release tool computes the same value (`tools/nonos-policy-approve:73-77`). A failed extend is not fatal: the loader logs `the admitted kernel was not measured into PCR 9`, and as `measure_admitted_kernel` notes, nothing bound to PCR 9 then unseals, which fails closed. How the loader decides that measured boot is active, and the TCG2 calls it makes, are in its verification module and are not described here. Its panel shows `TPM2 MeasuredBoot active` or `TPM2 not available` (`display_subsystem_status`, [`nonos-bootloader/src/boot/security/platform.rs:50-60`](../../nonos-bootloader/src/boot/security/platform.rs#L50-L60 "display_subsystem_status")).

## Parts

- [The kernel TPM driver and the check of the loader](measured-boot-and-tpm-loader-check.md)
- [Derived keys, quotes, no TPM, limits and what the loader hands over](measured-boot-and-tpm-keys.md)

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Rollback protection](rollback-protection.md)
- [STARK attestation](stark-attestation.md)
- [Device secrets and keys](device-secrets-and-keys.md)
- [Platform drivers](../drivers/platform.md)
- [Protections and limits](protections-and-limits.md)
- [TCG PC Client Platform Firmware Profile](https://trustedcomputinggroup.org/resource/pc-client-specific-platform-firmware-profile-specification/)
- [TPM 2.0 Library specification](https://trustedcomputinggroup.org/resource/tpm-library-specification/)
