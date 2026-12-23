# TPM and rollback floor: current state and the boundary failure

The rollback floor and every TPM operation the kernel performs today, and why that breaks the boundary.

## Current state

### The rollback floor

The bootloader keeps an anti-rollback floor in two TPM NV indices: a counter at `0x01000020` and a base at `0x01000021`; the floor is counter minus base. It defines the counter with attributes `0x02040014` and an empty index authorisation ([`nonos-bootloader/src/security/tpm_nv/consts.rs:22-26`](../../../nonos-bootloader/src/security/tpm_nv/consts.rs#L22-L26 "DEFINE_COUNTER_CMD"), [`nonos-bootloader/src/security/tpm_nv/floor_cmd.rs:25-36`](../../../nonos-bootloader/src/security/tpm_nv/floor_cmd.rs#L25-L36 "FloorRead")), defines the base under the owner hierarchy and writes and locks it on first boot (`nonos-bootloader/src/security/tpm_nv/floor_cmd.rs:38-46`, `base` in `nonos-bootloader/src/security/tpm_nv/floor_seq.rs`), and refuses any kernel whose signed rollback index is below the floor.

The kernel reads the floor again on its way to userland: two `TPM2_NV_Read` commands authorised by each index itself with an empty password ([`src/security/tpm/boot_reads/floor.rs:44-62`](../../../src/security/tpm/boot_reads/floor.rs#L44-L62 "read")), a counter never written read as floor 0 and a counter without a base read as an error ([`src/security/tpm/boot_reads/floor.rs:66-72`](../../../src/security/tpm/boot_reads/floor.rs#L66-L72 "rollback_floor")). The value feeds the measured-boot verdict (`src/security/boot/loader_check/run.rs:42-46`).

### Every TPM operation the kernel performs

The kernel maps the PC Client window, five 4 KiB localities from `0xFED40000` ([`src/arch/tpm_window.rs:23-27`](../../../src/arch/tpm_window.rs#L23-L27 "tpm_window"), [`src/security/tpm/mmio/map.rs:26`](../../../src/security/tpm/mmio/map.rs#L26 "TPM_MMIO_SIZE")), and uses locality 0.

| Operation | Commands | When | Caller |
|---|---|---|---|
| Boot verdict | `PCR_Read` (PCR 4), `NV_Read` (floor) | Once, before userland | `src/kernel_core/init/entry/microkernel_main.rs:30` |
| Capsule event | `PCR_Extend` (PCR 14) | Every capsule admission | `src/security/capsule_measure/extend.rs:44`, from [`src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs:49`](../../../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L49 "capsule_measure::admit") |
| Machine key | `StartAuthSession`, `PolicyPCR`, `PolicyGetDigest`, `CreatePrimary`, `HMAC`, `FlushContext` | On demand | Volume key (`src/fs/blockfs_volume/key_pick.rs:38`), local-build key (`src/security/local_build/identity.rs:45`), `CryptoMachineKey` (`src/syscall/dispatch/crypto/machine_key.rs`) |
| Device secret | `StartAuthSession`, `PolicyPCR`, `PolicyGetDigest`, `LoadExternal`, `VerifySignature`, `PolicyAuthorize`, `CreatePrimary`, `HMAC`, `FlushContext` (`src/security/tpm/device_secret/derive.rs:50-54`, `src/security/tpm/device_secret/authorized.rs:42-53`) | On demand | Volume key v2 (`src/fs/blockfs_volume/key_pick.rs:60`), handover (`src/fs/blockfs_volume/handover/sector.rs:43`), `MkDeviceSecret` |
| Enrolment | `NV_ReadPublic`, `NV_Read` (EK certificates), `ReadPublic`, `ActivateCredential`, `PolicySecret`, `Sign`, `Hash` | On demand | `MkEnroll` |
| Attestation document | `CreatePrimary` (AK), `PCR_Read`, `Quote` | On demand | `MkAttestDoc` |

None of these needs ring 0 after boot. Each is a command buffer written to the TPM FIFO or CRB registers and a response read back. What makes them sensitive is who may ask (a vendor-authority capsule for the device secret and enrolment, any Crypto holder for its namespace machine key), and deciding who may ask is an authorisation question that needs no CPU privilege.

## The boundary failure

NKA-2026-006 is a failure at the firmware-to-kernel boundary, and the kernel is not where it fails. Anyone who can send TPM commands with the default empty owner and index authorisation, for example by booting another operating system, can increment the counter (raising the floor until every shipped kernel is refused), undefine the base (resetting the floor to 0), or define the base first with a value of their choosing. The audit reproduced all three against `swtpm` with the code of the loader itself.

The part of the kernel is small: its read path assumes the indices it reads are those of the bootloader, and authorises the read with an empty password. That assumption is what the attack breaks.
