# Kernel and boot chain

The microkernel holds every capability, address space and process, and the boot chain decides which kernel it runs. 0.9.4 adds a capability object core with per-process tables, endpoints and notifications, 34 new system calls and 8 new capability bits, console consent for what a person builds or sends, and a TPM rollback floor that only a release-approved boot path can raise. Drivers and the Apple M5 are in [hardware-and-drivers.md](hardware-and-drivers.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    appr["floor.approval"]:::trusted
    tpm["TPM floor pair"]:::trusted
    loader["UEFI loader"]:::ring0
    stage["Apple first stage"]:::ring0
    kernel["kernel"]:::ring0
    core["capability core"]:::ring0
    spawn["MkProcSpawn"]:::ring0
    drive["data drives"]:::trusted
    console["console code"]:::ring0
    capsule["capsule"]:::ring3
    refused["refused call"]:::refused
    appr -->|"signed policy per PCR 4"| loader
    loader -->|"approved increment"| tpm
    loader -->|"verified kernel, seed, floor"| kernel
    stage -->|"checked kernel, device tree"| kernel
    capsule -->|"KCPY..KWAI handles"| core
    capsule -->|"program, caps asked"| spawn
    spawn -->|"child inside caller caps"| core
    drive -->|"chunks checked by header roots"| kernel
    console -->|"typed code"| kernel
    core -->|"rights grow, class denied"| refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Capability core

- **Object tables per process.** Each process holds a table of up to 4,095 capabilities, and Copy, Mint, Move, Delete and Revoke are one pure `step` written to be extracted and refined against `Formal.Cap`. A copy can only narrow rights; a revoke clears every derived slot in every table. [`src/capabilities/core/types.rs:27`](../../../src/capabilities/core/types.rs#L27 "SLOTS"), [`src/capabilities/core/step.rs:29`](../../../src/capabilities/core/step.rs#L29 "step"), [`src/syscall/microkernel/capability/objects.rs:91`](../../../src/syscall/microkernel/capability/objects.rs#L91 "sys_obj_revoke")
- **Endpoints and notifications.** KNEW, KSND, KCAL, KRCV, KRPY, KSIG and KWAI block and wake the caller; a message is up to 64 bytes and may carry one capability to a receiver already waiting. [`src/syscall/microkernel/capability/endpoint.rs:59`](../../../src/syscall/microkernel/capability/endpoint.rs#L59 "sys_ep_send"), [`src/syscall/microkernel/capability/endpoint.rs:120`](../../../src/syscall/microkernel/capability/endpoint.rs#L120 "sys_ntf_wait")
- **Object quota.** A process may keep 64 live objects it made, a service holding RegisterService 1,024, taken from its signed manifest. [`src/capabilities/core/quota.rs:26`](../../../src/capabilities/core/quota.rs#L26 "DEFAULT_LIMIT"), [`src/capabilities/core/quota.rs:29`](../../../src/capabilities/core/quota.rs#L29 "SERVICE_LIMIT")
- **Signed IPC peer lists.** A capsule names in its manifest the services it may send to; the kernel refuses a send outside them and logs `[CAP-DENY]`. [`src/services/registry/peers_signed.rs:67`](../../../src/services/registry/peers_signed.rs#L67 "admits_send"), [`nonos-mk/capsule.mk:128`](../../../nonos-mk/capsule.mk#L128 "CAPSULE_IPC_PEERS")
- **Eight new capability bits**, 44 to 51: ProcessSpawn, Workbench, RawNetInject, RawNetCapture, DrivePackages, DriveModels, ThreadRedirect and Enrol. [`src/capabilities/types/defs.rs:84`](../../../src/capabilities/types/defs.rs#L84 "ProcessSpawn"), [`src/capabilities/types/defs.rs:101`](../../../src/capabilities/types/defs.rs#L101 "Enrol")

### Processes and memory

- **MkProcSpawn** starts a signed program as a child of the caller, verified as any capsule load and bounded inside the caps of the caller; a copy form starts a copy of an already admitted program by its measurement. [`src/syscall/microkernel/proc_spawn/mod.rs:37`](../../../src/syscall/microkernel/proc_spawn/mod.rs#L37 "sys_proc_spawn"), [`src/kernel_core/process_spawn/capsule_spawn/admitted_copies/mod.rs:33`](../../../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/mod.rs#L33 "admit_copy")
- **Job control and threads.** MkJob stops or continues a child for a shell, MkExitGroup ends every thread of a group, MkThreadName names a thread, and MkThreadRedirect sends a thread of the caller to a user handler at its next return to user mode, which `pthread_cancel` needs. [`src/syscall/microkernel/job.rs:25`](../../../src/syscall/microkernel/job.rs#L25 "sys_job"), [`src/syscall/microkernel/process/thread_name.rs:34`](../../../src/syscall/microkernel/process/thread_name.rs#L34 "sys_thread_name"), [`src/process/redirect/call.rs:28`](../../../src/process/redirect/call.rs#L28 "sys_thread_redirect")
- **MkMprotect** changes the protection of pages of the caller, every page judged before any changes, under the lock of the address space until the TLB round ends. [`src/syscall/microkernel/memory/mprotect.rs:38`](../../../src/syscall/microkernel/memory/mprotect.rs#L38 "sys_mprotect")
- **Stores into another address space** translate each 4 KiB page on its own, so a write never leaves its frame (NKA-2026-020). [`src/memory/asid_store/mod.rs:37`](../../../src/memory/asid_store/mod.rs#L37 "store_in_asid")
- **Parked lends give frames back.** A frame freed while lent to a block driver is recorded and returned once the fenced unmap is confirmed (row O-K11). [`src/memory/phys/quarantine_lent.rs:93`](../../../src/memory/phys/quarantine_lent.rs#L93 "swallow")

### Consent, drives and the TPM

- **Developer workbench.** Code built on the machine runs in a confined tier; MkWorkbenchConsent asks the person before a widening applies. [`src/security/workbench/mod.rs:23`](../../../src/security/workbench/mod.rs#L23 "consent"), [`src/syscall/microkernel/workbench_consent/ops.rs:63`](../../../src/syscall/microkernel/workbench_consent/ops.rs#L63 "sys_workbench_consent")
- **MkDevGrant** (`nonos dev grant`) grants a local app one capability only when the person types back a code the kernel wrote to the console. [`src/syscall/microkernel/dev_grant.rs:40`](../../../src/syscall/microkernel/dev_grant.rs#L40 "sys_dev_grant")
- **Send consent.** MkSendConsentAsk, Redeem and Take hold a receipt on the machine until the person types the console code for its digest; wrong codes are throttled. [`src/syscall/microkernel/send_consent.rs:74`](../../../src/syscall/microkernel/send_consent.rs#L74 "sys_send_consent_take")
- **Data drives.** MkDriveRead reads the read-only packages or models drive under DrivePackages or DriveModels; MkDriveProof proves a caller image is a file of the packages drive and adds its digest under kind DRIVE, granting nothing (rows O-K12, O-K13). [`src/syscall/microkernel/drive_read.rs:30`](../../../src/syscall/microkernel/drive_read.rs#L30 "sys_drive_read"), [`src/syscall/microkernel/drive_proof.rs:50`](../../../src/syscall/microkernel/drive_proof.rs#L50 "sys_drive_proof")
- **TPM calls.** MkTpmOwner sets the owner and lockout authorisations to values nobody keeps (interim, NKA-2026-006); MkTpmVendor returns the maker and firmware words. [`src/syscall/microkernel/tpm_owner.rs:67`](../../../src/syscall/microkernel/tpm_owner.rs#L67 "sys_tpm_owner"), [`src/syscall/microkernel/tpm_vendor.rs:28`](../../../src/syscall/microkernel/tpm_vendor.rs#L28 "VENDOR_BYTES")

### Architecture

- **SME on aarch64.** SME is offered to tasks and saved per task with TPIDR2_EL0. [`src/arch/aarch64/fpu/sme_switch.rs:47`](../../../src/arch/aarch64/fpu/sme_switch.rs#L47 "offered")
- **x86_64 entry.** VERW clears CPU buffers on every return to user mode where MD_CLEAR is reported, and a release kernel stops without SMEP and SMAP. [`src/arch/x86_64/asm/verw.inc:28`](../../../src/arch/x86_64/asm/verw.inc#L28 "VERW_TO_USER"), [`src/memory/mmu/types/protection.rs:58`](../../../src/memory/mmu/types/protection.rs#L58 "release_boot_refusal")

### Boot chain

- **Protected floor pair.** The rollback counter and base live at TPM NV 0x01000022 and 0x01000023, writable only under a policy the release key approved for the command and PCR 4, read from `\EFI\nonos\floor.approval`. A path no approval covers holds the floor and raises nothing. [`nonos-bootloader/src/security/tpm_nv/pair.rs:32`](../../../nonos-bootloader/src/security/tpm_nv/pair.rs#L32 "COUNTER"), [`nonos-bootloader/src/security/tpm_nv/approvals.rs:33`](../../../nonos-bootloader/src/security/tpm_nv/approvals.rs#L33 "MAGIC"), [`nonos-bootloader/src/security/anti_rollback/raise_rule.rs:41`](../../../nonos-bootloader/src/security/anti_rollback/raise_rule.rs#L41 "raise_rule")
- **Floor shadow on disk** keeps the highest accepted index in the key header of the data volume. [`nonos-bootloader/src/loader/file/floor_shadow.rs:37`](../../../nonos-bootloader/src/loader/file/floor_shadow.rs#L37 "SHADOW_MAGIC")
- **Own boot entry.** The loader places its own Boot#### option in the firmware boot order. [`nonos-bootloader/src/boot_entry/place.rs:38`](../../../nonos-bootloader/src/boot_entry/place.rs#L38 "place_own_entry")
- **Boot screen.** A ledger shows each real check with its value, a quiet boot shows the emblem and one bar, and the menu is one key away. [`nonos-bootloader/src/display/boot/ledger/model.rs:58`](../../../nonos-bootloader/src/display/boot/ledger/model.rs#L58 "Ledger"), [`nonos-bootloader/src/bootmenu/start_rule.rs:42`](../../../nonos-bootloader/src/bootmenu/start_rule.rs#L42 "start_for")
- **Stricter checks.** Measured boot is active only with a SHA-256 bank and a crypto-agile log (NKA-2026-068); a long Platform Key no longer reads as absent (NKA-2026-048); the seed says whether EFI_RNG_PROTOCOL fed it. [`nonos-bootloader/src/security/check/measured_rule.rs:35`](../../../nonos-bootloader/src/security/check/measured_rule.rs#L35 "measured"), [`nonos-bootloader/src/security/check/pk_rule.rs:36`](../../../nonos-bootloader/src/security/check/pk_rule.rs#L36 "present"), [`nonos-bootloader/src/entropy/vouch.rs:36`](../../../nonos-bootloader/src/entropy/vouch.rs#L36 "seed_from_firmware")
- **Loader bounds.** Relocation targets and program header slots are checked against the image. [`nonos-bootloader/src/loader/reloc/bounds.rs:23`](../../../nonos-bootloader/src/loader/reloc/bounds.rs#L23 "within"), [`nonos-bootloader/src/loader/validate/ph_slot.rs:30`](../../../nonos-bootloader/src/loader/validate/ph_slot.rs#L30 "ph_slot")
- **Measurements.** nonos-boot-measure measures the Apple first stage with its relocation slots read as zero, and each attestation slot names the proof formats it accepts (8, and 7 until trailers are re-proved). [`nonos-boot-measure/src/apple_stage.rs:43`](../../../nonos-boot-measure/src/apple_stage.rs#L43 "apple_stage1"), [`nonos-boot-measure/src/gate/slot.rs:30`](../../../nonos-boot-measure/src/gate/slot.rs#L30 "ACCEPTED")
- **Capsule builds.** A capsule whose build-std names `panic_unwind` unwinds, and `CAPSULE_TEST_HARNESS` builds a libtest harness. [`nonos-mk/capsule.mk:144`](../../../nonos-mk/capsule.mk#L144 "panic_unwind"), [`nonos-mk/capsule.mk:171`](../../../nonos-mk/capsule.mk#L171 "CAPSULE_TEST_HARNESS")

## Changed

- **ABI size.** `abi/syscalls.toml` grows from 196 to 232 calls (36 added, none removed) and `abi/caps.toml` from 44 to 52 bits. [`src/syscall/microkernel/numbers/hardware.rs:25`](../../../src/syscall/microkernel/numbers/hardware.rs#L25 "SYS_OBJ_COPY")
- **MkCapCheck** answers only about the own thread group, a process heard from, or for a holder of AttestRead or ProcessControl (NKA-2026-005). [`src/syscall/microkernel/capability/check_gate.rs:30`](../../../src/syscall/microkernel/capability/check_gate.rs#L30 "may_check")
- **MkMmap** covers up to 2,560 MiB in one call, up from 1 GiB. [`src/syscall/microkernel/memory/consts.rs:23`](../../../src/syscall/microkernel/memory/consts.rs#L23 "MAX_MMAP_SIZE")

## Status and limits

| Row | Status |
|---|---|
| O-K7 trusted core reduced to the target object model | open |
| O-K8 every unsafe block with a SAFETY comment | built |
| O-K10 crash record and reboot to the last good slot | open |
| O-K11 parked lend frames returned after the fence | open |
| O-K12, O-K13 MkDriveProof and its refusals on a booted image | open |
| O-K14 MkDevRun (design only) | open |
| X5, X6 DrivePackages and DriveModels at the next release seal | open |
| F-6 capability core refined, F-7 integrity and confinement | partial |
| F-8 multicore, F-M4 | partial (the capability core lock) |
| F-9 boot chain and admission | partial |

O-K1 to O-K6 (boot time and latency against Linux) are open. Until the next seal, DrivePackages and DriveModels are granted only on a development image. MkTpmOwner is interim and goes once the TPM service exists. No theorem covers two cores at once (F-8).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml
cargo test --manifest-path nonos-bootloader/boot_proofs/Cargo.toml
cargo test --manifest-path nonos-boot-measure/Cargo.toml
python3 scripts/check_syscall_caps.py
python3 tools/ratchets/safety_comments.py
```
