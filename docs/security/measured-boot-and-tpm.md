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

The [serial console](../overview/glossary-rollback-index.md#serial-console) gets one line when the part is found, from `announce`, for example `[TPM] interface CRB at 0xFED40000, locality 0 (id ..., ACPI agrees)` ([`src/security/tpm/transport/detect.rs:83-94`](../../src/security/tpm/transport/detect.rs#L83-L94 "announce")). The command builders and parsers are tested against byte vectors from the TPM 2.0 specification, the machine-key sequence against swtpm, and the FIFO protocol against a modelled register file, by `tpm_key_proofs` (`userland/tpm_key_proofs/Cargo.toml:4-9`). That crate passed 42 tests in this release flake checks. The CRB and FIFO transports on a hardware TPM were not tested for this release.

## The kernel checks its loader

```mermaid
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

## Keys the TPM derives instead of storing

The kernel creates no sealed TPM object to keep on disk. It asks the TPM to derive a key under a PCR policy each time it needs one, so the key exists only on this TPM in this boot state. The [machine key](../overview/glossary-linux-personality.md#machine-key) is `TPM2_HMAC` over a label under a primary key that the TPM derives from its storage seed and a template whose policy is the current value of PCRs 0, 4, 7 and 9 (`TPM2_HMAC`, [`src/security/tpm/machine_key/mod.rs:19-33`](../../src/security/tpm/machine_key/mod.rs#L19-L33 "TPM2_HMAC"); `derive`, [`src/security/tpm/machine_key/derive.rs:43-63`](../../src/security/tpm/machine_key/derive.rs#L43-L63 "derive")). The kernel uses it for a [data volume](../overview/glossary-claim-epoch.md#data-volume) made before key headers or on a boot with no approval, under the label `blockfs.data.v1` (`legacy`, [`src/fs/blockfs_volume/key_pick.rs:37-46`](../../src/fs/blockfs_volume/key_pick.rs#L37-L46 "legacy")), and for its local-build identity (`derive_for_kernel`, [`src/security/local_build/identity.rs:45-60`](../../src/security/local_build/identity.rs#L45-L60 "derive_for_kernel")). A capsule holding `Crypto` asks for one through `CryptoMachineKey`. Labels, error numbers and what each key protects are on [Device secrets and keys](device-secrets-and-keys.md).

The [device secret](../overview/glossary-claim-epoch.md#device-secret) is the witness of the anonymous device proof. It is derived like the machine key, under a `PolicyAuthorize` policy that the release must approve ([`src/security/tpm/device_secret/mod.rs:24-44`](../../src/security/tpm/device_secret/mod.rs#L24-L44 "PolicyAuthorize")):

1. `PolicyPCR` over PCR 9 alone, and `PolicyGetDigest` reads the approved policy back.
2. `TPM2_LoadExternal` loads the release P-256 policy key, and `TPM2_VerifySignature` checks the release signature over SHA-256 of the approved policy and `NONOS-DEVICE-SECRET-v1`, returning a ticket; the kernel checks that the TPM name for the key is the one the policy binds.
3. `PolicyAuthorize` takes the ticket, then `PolicyPCR` binds PCRs 0, 4 and 7 as they are on this machine.
4. A primary key is created under that policy, and HMAC blocks computed under the same policy give the secret.

The sequence is `device_secret`, which runs it through `with_approved_key` ([`src/security/tpm/device_secret/derive.rs:42-54`](../../src/security/tpm/device_secret/derive.rs#L42-L54 "with_approved_key")), the signature check is `verified` ([`src/security/tpm/device_secret/verify.rs:66-75`](../../src/security/tpm/device_secret/verify.rs#L66-L75 "verified")), and `a_hash` builds the signed digest ([`src/security/tpm/device_secret/digest.rs:30-35`](../../src/security/tpm/device_secret/digest.rs#L30-L35 "a_hash")). `draw` cuts each 32-byte HMAC block into four 8-byte words and keeps a word only below the Goldilocks modulus, trying at most four blocks ([`src/security/tpm/device_secret/digest.rs:30-35`](../../src/security/tpm/device_secret/digest.rs#L30-L35 "a_hash")). PCR 9 is the same on every machine for a release, so the release can sign it once. The policy names the release key, not one PCR 9 value, so a kernel update the release approves keeps the secret. PCRs 0, 4 and 7 differ per machine, so a firmware, Secure Boot or loader change gives a new secret.

The release signature arrives as `\EFI\nonos\kernel.approval`, 128 bytes, key x and y then r and s, which the loader reads and hands on untouched in `with_approval` ([`nonos-bootloader/src/entry/approval.rs:23-31`](../../nonos-bootloader/src/entry/approval.rs#L23-L31 "with_approval")). `from_boot` refuses when the compiled-in policy key is all zero, when no approval arrived, or when the approval names another key ([`src/security/tpm/device_secret/approval.rs:60-75`](../../src/security/tpm/device_secret/approval.rs#L60-L75 "from_boot")). The [seal](../overview/glossary-rollback-index.md#seal) writes that file only when it holds the device policy key, and says otherwise that the TPM keeps the device secret sealed (`records`, [`tools/nonos_seal/chain.py:77-94`](../../tools/nonos_seal/chain.py#L77-L94 "records")). The make rule that packs the [ESP](../overview/glossary-dma-pool.md#esp) does not place it (`ESP_DIR`, `mk/20-build.mk:1297-1305`).

A data volume formatted on an approved boot has a random key, wrapped under a key the same policy gives for `blockfs.data.v2`, so a signed kernel update keeps the volume where the machine key would not; a handover, for an update that brings a new bootloader, seals it for one boot under the policy without PCR 4. Both are on [Device secrets and keys](device-secrets-and-keys.md#the-handover).

`MkDeviceSecret` returns the four words as 32 bytes and keeps no copy. It returns `EPERM` unless the caller holds `DeviceSecret` and was proved by the vendor root, `EINVAL` for a buffer that is not 32 bytes, `EFAULT` for a buffer it cannot write, `ENOENT` with no approval, `EACCES` when the TPM refuses the policy, and `ENODEV` for any other TPM failure (`sys_device_secret`, [`src/syscall/microkernel/device_proof/device_secret.rs:37-70`](../../src/syscall/microkernel/device_proof/device_secret.rs#L37-L70 "sys_device_secret"), [`src/syscall/microkernel/device_proof/gate.rs:17-36`](../../src/syscall/microkernel/device_proof/gate.rs#L17-L36 "DeviceSecret")).

Against swtpm, `tpm_enroll_proofs` shows that an approved kernel gets one secret and a signed update keeps it, that an old approval does not cover a new kernel, that a forged signature is refused, and that another key or a changed PCR 7 gives another secret (`an_approved_kernel_gets_one_secret_and_a_signed_update_keeps_it`, [`userland/tpm_enroll_proofs/src/security/tpm/live/device_secret_tests.rs:41-72`](../../userland/tpm_enroll_proofs/src/security/tpm/live/device_secret_tests.rs#L41-L72 "an_approved_kernel_gets_one_secret_and_a_signed_update_keeps_it")). That crate passed 37 tests in this release flake checks. No run on a hardware TPM is recorded for this release.

## Quotes and the attestation key

The attestation key is a primary key under the endorsement hierarchy with a fixed template, so the same TPM gives the same key on every boot with nothing stored (`build_create_primary`, [`src/security/tpm/ak/create.rs:35-45`](../../src/security/tpm/ak/create.rs#L35-L45 "build_create_primary")). It is `restricted`, so it signs only digests the TPM produced itself (`OBJECT_ATTRIBUTES`, [`src/security/tpm/ak/attributes.rs:27`](../../src/security/tpm/ak/attributes.rs#L27 "OBJECT_ATTRIBUTES")). `load_ak` derives it once per boot and keeps the handle ([`src/security/tpm/ak/load.rs:37-67`](../../src/security/tpm/ak/load.rs#L37-L67 "load_ak")).

`MkAttestDoc` answers a 32-byte challenge with a `NONOSATT` version 5 document: a quote over PCRs 0, 1, 2, 4, 7, 8, 9 and 14, those PCRs' values, and the firmware event log followed by the PCR 14 events of the kernel itself, at most 1 MiB, the cap of the loader itself, and refused if longer (`src/security/attest_doc/log.rs`). The log is copied and the quote taken under the lock every PCR 14 extend takes, so the two cannot drift apart (`with_events`, `src/security/capsule_measure/log.rs`). The values are read before the quote and kept only if the digest of the quote is theirs; a PCR that moves in between is read and quoted once more, then refused (`src/security/attest_doc/produce_quote.rs`, `produce_judge.rs`). The qualifying data of the quote is BLAKE3 over `nonos.attest.bind.v3`, the challenge, the root of the attestation registry and the DMA posture, so the TPM signature covers what is running (`qualifying_data`, [`src/security/attest_doc/binding.rs:60-75`](../../src/security/attest_doc/binding.rs#L60-L75 "qualifying_data")). `produce` refuses while the registry is incomplete ([`src/security/attest_doc/produce.rs:49-60`](../../src/security/attest_doc/produce.rs#L49-L60 "qualifying_data")). `check_attest` confirms the signed structure was made by the TPM, is a quote, and carries the expected nonce before the document leaves ([`src/security/tpm/quote/attest.rs:28-66`](../../src/security/tpm/quote/attest.rs#L28-L66 "check_attest")).

The attestation key is the same on every boot and across a reinstall, so a quote names the machine, as the comment beside `MkAttestDoc` says ([`src/syscall/caps/checks/system.rs:62-71`](../../src/syscall/caps/checks/system.rs#L62-L71 "can_attest_doc")). The document therefore goes only to a capsule that holds `AttestRead` and does not hold `Network`, as `can_attest_doc` requires ([`src/syscall/caps/checks/system.rs:62-69`](../../src/syscall/caps/checks/system.rs#L62-L69 "can_attest_doc")). A refusal returns `EPERM`, and the reason goes to the serial console only, after `[ATTEST] refused:` (`sys_attest_doc`, [`src/syscall/microkernel/attest_doc.rs:42-57`](../../src/syscall/microkernel/attest_doc.rs#L42-L57 "sys_attest_doc")). `MkEnroll` gives the prover the public area of the endorsement key and certificate, the public area of the attestation key, `ActivateCredential`, and attestation-key signatures (`ak_sign`, [`src/security/tpm/enroll/mod.rs:26-39`](../../src/security/tpm/enroll/mod.rs#L26-L39 "ak_sign")), under the same gate as `MkDeviceSecret` (`device_secret_caller`, [`src/syscall/microkernel/device_proof/enroll/call.rs:41`](../../src/syscall/microkernel/device_proof/enroll/call.rs#L41 "device_secret_caller")).

The quote covers PCR 4, 8, 9 and 14, so it says which loader, kernel and capsule measurements booted; a verifier replays the event log to PCR 4 to find the loader among the applications the firmware started.

Before the document is built, `judge` (`src/security/attest_doc/produce_judge.rs`) compares the PCR digest the quote signed with the SHA-256 of the PCR values it read, taking that digest from the attest structure with `covered` (`src/security/tpm/quote/digest.rs`). On the extracted code, `covered` never panics on attest bytes 300 or more short of the top of `usize`, and the digest it answers is exactly the last 32 bytes of the attest structure, after a PCR selection under 256 bytes (`covered_spec`, `verification/extraction/lean/NonosExtraction/QuoteDigestCoveredRefinement.lean`).

The kernel extends PCR 14 once for each distinct capsule the spawn gate admits in a boot (`admit`, `src/security/capsule_measure/admit.rs`, called from `src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs`). The type of the event is `0x4E4F4E01`, in the space TCG PC Client PFP 1.06 r52, Table 27 leaves to application and OS use. Its 65-byte body is the SHA-256 of the capsule certificate, the SHA-256 of what verified it, and a kind: 1 for a STARK proof under the root of the vendor, 2 for a development image Merkle path alone, with the digest of the fixed tag `nonos capsule path-only` in the place of the trailer, 3 for a STARK proof under a root a person enrolled, and 4 for this machine local-build tag (`src/security/capsule_measure/kind.rs`). Each bank the firmware log declares gets the hash of that bank of the same body (`TPM2_PCR_Extend`, `src/security/tpm/pcr_extend.rs`); a log declaring a bank the kernel cannot hash extends nothing. A respawn with the same bytes adds no event. At 1024 distinct capsules it stops, as for a failure. A failed extend is sticky: the kernel log no longer describes PCR 14, so every later document is refused with `MeasureFailed` until reboot, and the serial console says `[MEASURE]`. The boot goes on. Only when no TPM was found is there nothing to extend, and no document to refuse.

## Without a TPM

| Part | What happens without a TPM |
|---|---|
| Loader | PCR 9 is not extended; with no rollback floor, Hardened and Air-Gapped refuse to boot and every other mode boots with rollback protection off |
| The kernel check of its loader | the self-reported path; the boot-root record is held to a floor of 0 and the log says `self-reported, not measured` |
| Machine key | `CryptoMachineKey` returns `ENODEV`; a data volume keyed by the TPM stays closed, and the local-build identity lasts one boot |
| Device secret | `MkDeviceSecret` returns `ENODEV`, or `ENOENT` when there is no approval |
| Quotes | `MkAttestDoc` returns `EPERM` |

`errno_for` maps a missing TPM to `ENODEV`, error 19 ([`src/syscall/dispatch/crypto/machine_key_errno.rs:31-41`](../../src/syscall/dispatch/crypto/machine_key_errno.rs#L31-L41 "errno_for")). For the data volume, `open_machine_volume` picks the key by what the volume key header says ([`src/fs/blockfs_volume/open_machine.rs:36-74`](../../src/fs/blockfs_volume/open_machine.rs#L36-L74 "open_machine_volume"), `open_into` in [`src/fs/blockfs_volume/open_into.rs:32-52`](../../src/fs/blockfs_volume/open_into.rs#L32-L52 "open_into")). A volume keyed by the TPM, and a blank one on a boot with no approval, take their key from `derive_for_kernel` in `legacy`, and when that fails the volume stays closed ([`src/fs/blockfs_volume/key_pick.rs:37-42`](../../src/fs/blockfs_volume/key_pick.rs#L37-L42 "legacy")). A volume with a wrapped key stays closed when this boot has no approved key (`opened`, [`src/fs/blockfs_volume/handover/moved.rs:37-59`](../../src/fs/blockfs_volume/handover/moved.rs#L37-L59 "opened")). The `no machine key` line goes to the structured log, which nothing installs in this release, so the line does not print. The local-build fallback is `mint`, a random key for this boot only ([`src/security/local_build/identity.rs:45-57`](../../src/security/local_build/identity.rs#L45-L57 "derive_for_kernel")). The rollback rule is on [Rollback protection](rollback-protection.md).

## Limits

- The loader TPM code (detection, the TCG2 extend, the event log copy and the NV counter) is in its verification module and is not described in these pages.
- A boot without a TPM or without a log checks the loader file that the loader itself handed over: the word of the loader itself, which the verdict says. Whether a log arrives is up to the loader, and `decide` takes the self-reported path whenever none did, with a TPM present and on a Hardened boot too, and `refuse_unchecked_loader` lets that verdict through ([`src/security/boot/loader_check/run.rs:34-55`](../../src/security/boot/loader_check/run.rs#L34-L55 "decide")). A changed loader that withholds the log is therefore checked on its own word; its changed PCR 4 still gives it another machine key.
- The attestation key has no `noDA`, so on a TPM built from the reference code its first authorization after each startup costs a retry.
- The machine key and the device secret both come from a primary key that `build_create` makes in the storage hierarchy ([`src/security/tpm/machine_key/create.rs:36-39`](../../src/security/tpm/machine_key/create.rs#L36-L39 "build_create")). Clearing the TPM changes the seed of that hierarchy and every key with it, so a data volume keyed by the TPM cannot be opened again; the module comment above `derive` calls this the way to make the data unrecoverable on purpose ([`src/security/tpm/machine_key/mod.rs:36-53`](../../src/security/tpm/machine_key/mod.rs#L36-L53 "derive")).
- The device secret stays sealed until a `kernel.approval` signed with the device policy key sits on the ESP; no make rule puts it there. Without one, a new data volume is keyed way 1 and does not outlive an update.
- Between the prepare of a handover and the next boot, an approved kernel opens the data volume on this machine whatever bootloader measured it. With Secure Boot off, a bootloader that lies about PCR 9 could start another kernel that does, and a copy of the disk taken then keeps the record ([Device secrets and keys](device-secrets-and-keys.md#the-handover)).
- In this release the command sequences, the rollback floor reads and the device secret were tested against swtpm over a socket, and the FIFO protocol against a modelled register file. The CRB and FIFO transports did not run against a hardware TPM.
- `nonos-boot-measure`, which holds the log replay, the record check and the verdicts above, has its own host tests under `nonos-boot-measure/src/tests` and five fuzz targets, but `proofDirs` does not name it, so no flake check runs them ([`tools/nix/checks.nix:22-32`](../../tools/nix/checks.nix#L22-L32 "proofDirs")), and the nightly fuzz workflow does not list its targets. They did not run for this release.

## What the loader hands the kernel

### The proofs panel (`nonos-bootloader/src/entry/proofs.rs`)

The boot screen proofs panel is fed from what this boot verified and the evidence it gathered for the kernel.

### The kernel approval (`nonos-bootloader/src/entry/approval.rs`)

The release approval of this kernel, read from beside it. It is a signature over the kernel PCR 9 policy, so it cannot live inside the image it approves. The loader reads it and hands it on untouched; it checks nothing, because the TPM does, under a key the kernel holds itself.

The approval file is `APPROVAL_LEN` bytes: key x, y, then r, s. `with_approval` returns the policy with the approval file attached, when there is one of the right length. Absent or malformed, the kernel simply has no approval, and the device secret stays sealed.

### Boot evidence (`nonos-bootloader/src/entry/boot_evidence.rs`)

What the kernel checks this loader with, gathered before boot services end: the TCG log of the firmware, the v4 trailer of the loader and the signed boot-root record, the last two from the ESP the loader came from. Each is a zero region when it is absent, and the kernel then says what it lacked.

`BootEvidence` holds the log, the trailer and the record as read, each `None` when absent. Its `modules` method returns the regions the kernel is handed, a zero one for each absent. Each file read is leaked into loader memory, which the kernel never reclaims.

## See also

- [Boot chain and signatures](boot-chain-and-signatures.md)
- [Rollback protection](rollback-protection.md)
- [STARK attestation](stark-attestation.md)
- [Device secrets and keys](device-secrets-and-keys.md)
- [Platform drivers](../drivers/platform.md)
- [Protections and limits](protections-and-limits.md)
- [TCG PC Client Platform Firmware Profile](https://trustedcomputinggroup.org/resource/pc-client-specific-platform-firmware-profile-specification/)
- [TPM 2.0 Library specification](https://trustedcomputinggroup.org/resource/tpm-library-specification/)
