# Target system-call surface: migration and checks

How the 196 calls of today map onto the target, how a call is checked, and how both surfaces coexist during the move.

## From the surface of the today to the target

| The family of Today (count) | In the target |
|---|---|
| IPC and services (11) | `KSND`, `KCAL`, `KRCV`, `KRPY`; service lookup and registration move to the names service |
| Memory (2) | `KMEM`, `KMAP`, `KUNM`, `KPRT` |
| Process, thread, spawn, session, stdio (24) | `KPRC`, `KSTA`, `KVRD`, `KKIL`, `KTHC`, `KEXT`, `KYLD`, futex; capsule load and verify go to init and verifier; process statistics, terminals and stdio go to procmgr |
| Foreign process (20) | Thread register and resume calls, `KACP`, `KMAP` and `KPRT` on the guest address space; the syscall-redirect endpoint replaces `MkForeignWait` and `MkForeignReply`; `MkLinuxRunNet` is deleted ([12-target-network-authority.md](12-target-network-authority.md)) |
| Device broker (27) | Eight device calls plus `KMAP`; per-access port I/O and the hypervisor pass-throughs become PortRange and MemoryObject capabilities |
| ACPI, platform, NUMA (33) | The acpi service, using MemoryObjects of firmware tables, PortRanges and the power capability |
| Storage, data volume, user files (15) | The volume and storage services |
| Trust, install, sign (17) | The verifier and the installer |
| Attestation, TPM, device secret (10) | The tpm and attest services; the measurement table is a MemoryObject |
| Crypto (12) | The crypto capsule, called directly; only `KRND` stays |
| Graphics, surface, input (12) | The display and input services over shared MemoryObjects and notifications |
| Capability management (3) | The six capability calls |
| Time (5) | The clock page, `KTMR`, `KTAD` |
| Admin (3) | `KPWR`; policy push to the settings service |
| Battery, debug (2) | acpi; `KDBG` |

## How a call is checked

The resolver chain of today ([resolve.rs](../../src/syscall/contract/resolver/resolve.rs#L40 "check_token") to [check_syscall_allowed](../../src/syscall/contract/resolver/resolve.rs#L44 "check_syscall_allowed")) becomes one lookup: the handle indexes the table of the caller, the kind of the slot must match the call, the right of the call must be in the rights of the slot. There is no allowlist, no token and no per-call predicate table. For transfers (`KCPY`, `KMOV`, IPC with capabilities) the kernel also checks the receiver class mask, which is where the image ceiling is enforced.

## Compatibility during the migration

The 196 old calls and the new ones coexist during the migration ([13-migration-plan.md](13-migration-plan.md)): new numbers are new FourCC tags, and each old family is removed in the phase that moves its service out. The ABI checker scripts ([check_syscall_abi.py](../../scripts/check_syscall_abi.py#L23 "five") and its siblings, which walk the five layers) apply unchanged, since the five-layer structure stays until the old families are gone.
