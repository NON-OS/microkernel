# Measured boot and the TPM: the kernel driver and the loader check

This page covers the TPM driver of the kernel and the check the kernel makes of the loader that started it.

## The kernel TPM driver

The loader TPM stack ends with boot services. The kernel has its own, reached through `transact`, because a quote must be taken while the machine runs, against a nonce that did not exist at boot ([`src/security/tpm/mod.rs:41-42`](../../src/security/tpm/mod.rs#L41-L42 "transact")). It lives in `src/security/tpm`; the device-level view is on [Platform drivers](../drivers/platform.md).

- The register window is `TPM_MMIO_BASE`, `0xFED40000`, one 4 KiB page for each of localities 0 to 4, mapped once, uncached (`src/security/tpm/mmio/map.rs:25-49`).
- `start_method` reads the ACPI `TPM2` table, where start method 6 is FIFO and 7 and 8 are CRB ([`src/security/tpm/transport/acpi.rs:51-53`](../../src/security/tpm/transport/acpi.rs#L51-L53 "start_method"), [`src/security/tpm/transport/tpm2_start.rs:23-25`](../../src/security/tpm/transport/tpm2_start.rs#L23-L25 "START_FIFO")). `tpm2_table` ignores a table whose length is outside 52 to 4096 bytes or whose checksum fails ([`src/security/tpm/transport/acpi.rs:30-48`](../../src/security/tpm/transport/acpi.rs#L30-L48 "tpm2_table")).
- Start method 2 is refused, because its doorbell is an ACPI `_DSM` call and the kernel has no AML interpreter to make it; the code names it as the start method of the AMD firmware TPM (`START_ACPI`, [`src/security/tpm/transport/tpm2_start.rs:22-25`](../../src/security/tpm/transport/tpm2_start.rs#L22-L25 "START_ACPI")). `detect` refuses any start method other than 2, 6, 7 and 8 too ([`src/security/tpm/transport/detect.rs:29-47`](../../src/security/tpm/transport/detect.rs#L29-L47 "detect")).
- `identify` reads the interface identity register, `INTERFACE_ID`, at offset `0x30` ([`src/security/tpm/transport/ident.rs:25-36`](../../src/security/tpm/transport/ident.rs#L25-L36 "INTERFACE_ID")). In `classify`, type 1 is CRB, and type 0, or the all ones a TIS 1.3 part reads back, counts as FIFO only when the access register shows a valid part, since an empty window can read as either ([`src/security/tpm/transport/ident_rule.rs:41-48`](../../src/security/tpm/transport/ident_rule.rs#L41-L48 "classify")).
- `detect` refuses when ACPI and the part disagree, because the two register files overlap and driving one through the offsets of the other would write command bytes into control registers. With no usable ACPI table, `detect` lets the identity register decide alone, and it takes a CRB control area outside the window from the table alone ([`src/security/tpm/transport/detect.rs:29-91`](../../src/security/tpm/transport/detect.rs#L29-L91 "detect")).
- `transact` runs detection on first use, keeps the answer for the rest of the boot, and holds a lock so one command is in flight at a time ([`src/security/tpm/transport/dispatch.rs:38-57`](../../src/security/tpm/transport/dispatch.rs#L38-L57 "transact")).
- `transact_resending` sends a command again while the TPM answers `TPM_RC_RETRY`, at most three tries; on a TPM built from the reference code, the first authorization of the attestation key after each startup costs one retry ([`src/security/tpm/resend.rs:29-56`](../../src/security/tpm/resend.rs#L29-L56 "TPM_RC_RETRY")).
- A missing part, a timeout and an unreadable answer are the three `TpmError` values ([`src/security/tpm/error.rs:18-37`](../../src/security/tpm/error.rs#L18-L37 "TpmError")).

The [serial console](../overview/glossary-rollback-index.md#serial-console) gets one line when the part is found, from `announce`, for example `[TPM] interface CRB at 0xFED40000, locality 0 (id ..., ACPI agrees)` ([`src/security/tpm/transport/detect.rs:83-94`](../../src/security/tpm/transport/detect.rs#L83-L94 "announce")). The command builders and parsers are tested against byte vectors from the TPM 2.0 specification, the machine-key sequence against swtpm, and the FIFO protocol against a modelled register file, by `tpm_key_proofs` ([`userland/tpm_key_proofs/Cargo.toml:4-11`](../../userland/tpm_key_proofs/Cargo.toml#L4-L11 "tpm_key_proofs")). That crate passed 42 tests in this release flake checks. The CRB and FIFO transports on a hardware TPM were not tested for this release.

## The kernel checks its loader

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant L as BOOTX64.EFI
    participant K as check_bootloader
    participant T as TPM
    participant M as measured
    L->>K: TCG log, loader trailer, boot-root record
    K->>T: pcr4 and rollback_floor
    T-->>K: PCR 4 and the floor
    K->>M: log, PCR 4, floor, record, trailer
    M-->>K: Admitted or BootError
    K->>K: refuse_unchecked_loader
```

Before boot services end, `BOOTX64.EFI` gathers the firmware TCG event log, its own v4 trailer from `\EFI\nonos\bootloader.trailer` and the [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record) from `\EFI\nonos\boot_root.approval`, and hands each to the kernel as a module, a zero region when absent (`boot_evidence`, [`nonos-bootloader/src/entry/boot_evidence.rs:33-61`](../../nonos-bootloader/src/entry/boot_evidence.rs#L33-L61 "boot_evidence")). The kernel reads them, and the image of the loader itself, with a 4 MiB bound for the first three and 64 MiB for the image (`MAX_MODULE`, [`src/security/boot/loader_check/evidence.rs:26-47`](../../src/security/boot/loader_check/evidence.rs#L26-L47 "MAX_MODULE")). The replay itself refuses a log over 1 MiB or over 4096 events (`MAX_LOG_BYTES`, [`nonos-boot-measure/src/tcg/consts.rs:34-36`](../../nonos-boot-measure/src/tcg/consts.rs#L34-L36 "MAX_LOG_BYTES")).

`check_bootloader` decides once and keeps the verdict for the rest of the boot ([`src/security/boot/loader_check/run.rs:28-55`](../../src/security/boot/loader_check/run.rs#L28-L55 "check_bootloader")):

- No record or no trailer: `NoEvidence`.
- A log, and a TPM that answers both `pcr4` and `rollback_floor`: the measured path, whatever it finds.
- Otherwise, with the loader image: the self-reported path. Without it: `NoEvidence`.

`measured` replays the log, requires the replayed PCR 4 to equal the live one, takes the last application the log names as the loader measurement, checks the record against the TPM [rollback floor](../overview/glossary-peer-list.md#rollback-floor), and checks the loader slot under the root of the record; it returns `Admitted`, with the measurement, root and epoch, or a `BootError` ([`nonos-boot-measure/src/gate/verdict.rs:17-53`](../../nonos-boot-measure/src/gate/verdict.rs#L17-L53 "BootError")). The last application must be the enrolled loader, so anything started after the loader fails its enrollment. Applications measured before the loader are not examined, since the kernel holds no list of the machine boot managers: an earlier application could load the loader, which the firmware measures at load, and never start it, and the verdict is still `Measured` (NKA-2026-012, `an_application_measured_before_the_loader_is_not_examined`, `nonos-boot-measure/src/tests/gate_tests.rs`). `Measured` therefore says the last application in PCR 4 is enrolled, not that the loader ran. The remote nsh verifier checks every PCR 4 application against the machine enrolment ([nsh attestation](../nsh/nsh-v1-attest.md)). `replay` extends a zero PCR 4 with the SHA-256 digest of each PCR 4 event in log order, skips `EV_NO_ACTION`, and refuses a log that does not parse to its last byte ([`nonos-boot-measure/src/tcg/replay.rs:37-64`](../../nonos-boot-measure/src/tcg/replay.rs#L37-L64 "EV_NO_ACTION")).

The boot-root record is 104 bytes, `RECORD_LEN` ([`nonos-boot-measure/src/record/mod.rs:38-41`](../../nonos-boot-measure/src/record/mod.rs#L38-L41 "RECORD_LEN")):

| Offset | Size | Field |
|---|---|---|
| 0 | 32 | the bootloader tree root, four canonical little-endian words |
| 32 | 8 | the epoch, the release [rollback index](../overview/glossary-rollback-index.md#rollback-index), little-endian |
| 40 | 32 | ECDSA r, big-endian |
| 72 | 32 | ECDSA s, big-endian |

The signature is ECDSA P-256 over the SHA-256 of `NONOS-BOOT-ROOT-v1`, the root and the epoch, built by `message` ([`nonos-boot-measure/src/record/check.rs:24-32`](../../nonos-boot-measure/src/record/check.rs#L24-L32 "message")). The kernel checks it with the device policy key it was built with, and an all-zero key verifies nothing (`signed`, [`src/security/boot/loader_check/key.rs:27-38`](../../src/security/boot/loader_check/key.rs#L27-L38 "signed")).

`self_reported` hashes the loader file the loader itself handed over, and checks the record against a floor of 0; nothing measured those bytes, so the verdict says it is the loader word only ([`nonos-boot-measure/src/gate/verdict.rs:72-81`](../../nonos-boot-measure/src/gate/verdict.rs#L72-L81 "self_reported")).

| `BootError` code | Meaning |
|---|---|
| 1 | the log does not replay to the live PCR 4 |
| 2 | the log names no application in PCR 4 |
| 3 | the trailer is not a v4 bootloader trailer |
| 4 | the path of the measurement does not fold to the signed root |
| 5 | the signed root is not four canonical words |
| 100 + n | the log: 1 truncated, 2 not crypto-agile, 3 no SHA-256 bank, 4 too many banks, 5 unknown bank, 6 a PCR 4 event with no SHA-256 digest, 7 an event over 64 KiB, 8 over 4096 events, 9 over 1 MiB |
| 200 + n | the record: 1 length, 2 root word, 3 bad signature, 4 stale epoch |
| 300 + n | the loader image |
| 400 + n | the STARK proof, with the `nox_verify` code |

The codes come from `code` in `BootError`, `LogError` and `RecordError` ([`nonos-boot-measure/src/gate/error.rs:18-52`](../../nonos-boot-measure/src/gate/error.rs#L18-L52 "RecordError"), [`nonos-boot-measure/src/tcg/error.rs:19-54`](../../nonos-boot-measure/src/tcg/error.rs#L19-L54 "LogError"), [`nonos-boot-measure/src/record/error.rs:19-39`](../../nonos-boot-measure/src/record/error.rs#L19-L39 "RecordError")). `say` writes the verdict to the serial line: `[BOOT-ATTEST] bootloader measured and enrolled, epoch N`, `[BOOT-ATTEST] bootloader self-reported, not measured: enrolled, epoch N`, `[BOOT-ATTEST] bootloader refused, code N`, or `[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer` ([`src/security/boot/loader_check/log.rs:25-42`](../../src/security/boot/loader_check/log.rs#L25-L42 "say")).

`refuse_unchecked_loader` stops the boot before init on a refusal or on no evidence, with a console notice that the bootloader failed the check of the kernel or could not be checked; a measured or self-reported pass goes on ([`src/kernel_core/init/entry/loader_refusal.rs:31-52`](../../src/kernel_core/init/entry/loader_refusal.rs#L31-L52 "refuse_unchecked_loader")). Any [capsule](../overview/glossary-boot-root-record.md#capsule) with a valid token can read the verdict as the 80-byte `MkBootAttest` record: version, state, refusal code, epoch, the measurement of the loader and its root (`sys_boot_attest`, [`src/syscall/microkernel/boot_attest.rs:29-38`](../../src/syscall/microkernel/boot_attest.rs#L29-L38 "sys_boot_attest"), [`src/security/boot/loader_check/record.rs:17-35`](../../src/security/boot/loader_check/record.rs#L17-L35 "MkBootAttest"), `MkBootAttest`, [`src/syscall/contract/cap_table/mk.rs:40-44`](../../src/syscall/contract/cap_table/mk.rs#L40-L44 "MkBootAttest")).
