# Capabilities: What a capability is

Part of [Capabilities](capabilities.md).

## What a capability is

A [capability](../overview/glossary-boot-root-record.md#capability) is one bit in a 64-bit mask,
the [capability word](../overview/glossary-boot-root-record.md#capability-word) of the process.
`capability_table!` is the one list of them, with the bit each occupies
(`src/capabilities/types/defs.rs:19-83`), and `count` is derived from that list
rather than written down ([`src/capabilities/types/table.rs:42-46`](../../src/capabilities/types/table.rs#L42-L46 "count")). The
[capability token](../overview/glossary-boot-root-record.md#capability-token) of a capsule carries the
capabilities it holds as `permissions`
([`src/capabilities/token/types/defs.rs:25-28`](../../src/capabilities/token/types/defs.rs#L25-L28 "permissions")), and the syscall gates ask the
token. The kernel installs a capsule mask when it starts it, with
`install_caps`
([`src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs:113-114`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L113-L114 "install_caps")).
On a [boot profile](../overview/glossary-amnesic-boot.md#boot-profile) that runs no network,
`caps` removes `Network` from the mask of every capsule
([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:52-59`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L52-L59 "caps")).

`abi/caps.toml` publishes the same bits under upper-case names for toolchains.
`scripts/check_caps_abi.py` fails when a published bit disagrees with the
kernel. On 2026-12-20 it printed that all 52 published bits agree.

## The bits

Syscalls it admits lists every call whose cap table gate names the capability,
alone, with another (`and`), or as one choice (`or`); see
[Syscalls](syscalls-the-capability-check.md#the-capability-check) for how each gate reads. "none"
means no syscall gate names the bit; the next section says where the kernel
checks it instead.

| Bit | Mask | Name | `caps.toml` | Meaning | Syscalls it admits |
|---|---|---|---|---|---|
| 0 | `0x1` | `CoreExec` | `CORE_EXEC` | Run as a process; asked for, with IPC and Memory, by capsule loading. The argument call (`MKAR`) needs only a valid token. | `MCLD`, `MCVF` |
| 1 | `0x2` | `IO` | `IO` | Enforces nothing. | none |
| 2 | `0x4` | `Network` | `NETWORK` | Reach the network services. Removed from every capsule on a boot profile that runs no network. | none |
| 3 | `0x8` | `IPC` | `IPC` | Send and receive messages, and start and drive child processes. | `MISD`, `MIRC`, `MICL`, `MIRF`, `MIRY`, `MIRQ`, `MIRT`, `MISP`, `MSVL`, `MSVR`, `MCLD`, `MWAT`, `MKIL`, `MTSP`, `MOUT`, `MERR`, `MPIN`, `MSRD`, `MTRN`, `MTTY`, `MSOW`, `MSEW`, `MPVW`, `MCVF`, `MPJB` |
| 4 | `0x10` | `Memory` | `MEMORY` | Map and unmap pages. | `MMAP`, `MUMP`, `MCLD`, `MCVF` |
| 5 | `0x20` | `Crypto` | `CRYPTO` | Use the crypto calls (random bytes need none). | `CHSH`, `CENC`, `CDEC`, `CEAD`, `CDAD`, `CXPK`, `CXSH`, `CHMC`, `CHKF`, `CKEC`, `CMKY` |
| 6 | `0x40` | `FileSystem` | `FILE_SYSTEM` | Read the data volume, and reach the VFS service. | `MDIM`, `MDST`, `MDRD`, `MDIR`, `MDPW`, `MDHO` |
| 7 | `0x80` | `Hardware` | `HARDWARE` | Enforces nothing. | none |
| 8 | `0x100` | `Debug` | `DEBUG` | Write diagnostic lines to the boot serial. | `MDBG` |
| 9 | `0x200` | `Admin` | `ADMIN` | Grant capabilities, and revoke them from another process (the revoke handler asks it). No capsule holds it. Accepted in place of `ProcessControl` in `MkKill` and of `RegisterService`; never of the window right, of `DeviceEnum`, or of a [broker](../overview/glossary-hardware-broker.md#broker) or input right. | `MCGT` |
| 10 | `0x400` | `RegisterService` | `REGISTER_SERVICE` | Register a service name at run time, from a short fixed list. | none |
| 11 | `0x800` | `GraphicsDisplayQuery` | `GRAPHICS_DISPLAY_QUERY` | Read the display size and wait on the kernel frame clock. | `MDVW`, `GDIM` |
| 12 | `0x1000` | `GraphicsSurfaceCreate` | `GRAPHICS_SURFACE_CREATE` | Register, share and release surfaces, and wait on the release fence of a surface. | `MSRG`, `MSSH`, `MSRL`, `MSFW`, `MPPN`, `MPUP` |
| 13 | `0x2000` | `GraphicsSurfaceMap` | `GRAPHICS_SURFACE_MAP` | Map a surface another capsule shared, and release its fence once done reading it; with `Dma`, lend it to a claimed device for scanout. | `MSAT`, `MSFR`, `MDIS`, `MDUS` |
| 14 | `0x4000` | `GraphicsPresent` | `GRAPHICS_PRESENT` | Present a surface to the display. | `MSPR` |
| 15 | `0x8000` | `DeviceEnum` | `DEVICE_ENUM` | List broker devices, and read the booted image for an install. Claiming a device is `Driver`. | `MISR`, `MDLS` |
| 16 | `0x10000` | `Driver` | `DRIVER` | Claim and release a device through the broker, and use its PCI configuration space. | `MDCL`, `MDRL`, `MPCR`, `MPCW` |
| 17 | `0x20000` | `Mmio` | `MMIO` | Map a slice of the BAR of a claimed device into the address space of the holder itself. | `MMMP`, `MMUM`, `MBFB` |
| 18 | `0x40000` | `Irq` | `IRQ` | Bind a claimed device interrupt and wait on it. | `MIRB`, `MIRU`, `MIRA`, `MIRP`, `MIRW` |
| 19 | `0x80000` | `Dma` | `DMA` | Receive a DMA buffer a claimed device may read or write through. | `MDMM`, `MDMU`, `MDIS`, `MDUS` |
| 20 | `0x100000` | `Pio` | `PIO` | Get a port grant on a port BAR and have the kernel run `in` and `out` on its ports. | `MPGT`, `MPRD`, `MPWR`, `MPRL` |
| 21 | `0x200000` | `InputSource` | `INPUT_SOURCE` | Post input events; for the Apple keyboard driver, read its records. | `MIEP`, `MAHR` |
| 22 | `0x400000` | `TimeSet` | `TIME_SET` | Correct the wall clock. | `MTAD` |
| 23 | `0x800000` | `SpawnBroker` | `SPAWN_BROKER` | Attribute the parent of a capsule load to a live pid other than the caller, and ask whether the sender of a message holds SpawnWindow or AppInstall. | `MCOF` |
| 24 | `0x1000000` | `SpawnWindow` | `SPAWN_WINDOW` | Launch a capsule for the user beyond the capabilities of the launcher itself, or spawn another instance of an embedded app. | `MSPI`, `MCLD`, `MTRN` |
| 25 | `0x2000000` | `ProcessControl` | `PROCESS_CONTROL` | Terminate a process the caller does not parent, and read the full process table. | none |
| 26 | `0x4000000` | `StoreWrite` | `STORE_WRITE` | Read and write the package store; with FileSystem, import into, key and hand over the data volume. | `MSWR`, `MSRR`, `MDIM`, `MDPW`, `MDHO` |
| 27 | `0x8000000` | `EnrolDevRoot` | `ENROL_DEV_ROOT` | Enrol a signing root, so capsules built on this machine run on it. `Admin` does not imply it. | `MDRQ`, `MDRC`, `MDRO`, `MLCG`, `MLCR` |
| 28 | `0x10000000` | `Keyring` | `KEYRING` | Meant to gate the keyring capsule. Only the kernel keyring client asks for it ([`src/security/keyring_capsule/capability.rs:30-39`](../../src/security/keyring_capsule/capability.rs#L30-L39 "gate_caller")); its two kernel callers, `mount_volume` and `format_volume`, have no caller of their own. | none |
| 29 | `0x20000000` | `Entropy` | `ENTROPY` | Meant to gate the entropy capsule. No kernel code checks it: the capsule is the entropy authority and holds no `CAP_ENTROPY` itself ([`src/security/entropy_capsule/spawn.rs:40-43`](../../src/security/entropy_capsule/spawn.rs#L40-L43 "CAP_ENTROPY")). | none |
| 30 | `0x40000000` | `AppInstall` | `APP_INSTALL` | Ask for a marketplace install, launch or removal, and reach the marketplace. | `MAIN`, `MAPL`, `MAIS`, `MAUN` |
| 31 | `0x80000000` | `AttestRead` | `ATTEST_READ` | Read the attestation registry, the kernel log tail, the boot census and the full process table. The signed document also needs the caller to lack Network. | `MADC`, `MAEN`, `MLOG`, `MCEN` |
| 32 | `0x100000000` | `ForeignExec` | `FOREIGN_EXEC` | Host code this kernel has not verified: create a process with no capabilities, build its address space, and answer its refused syscalls. | `MFSP`, `MFST`, `MFWT`, `MFRP`, `MFCX`, `MFSG`, `MFIN`, `MPMP`, `MPCP`, `MPPT`, `MPRR`, `MPPN`, `MPUP`, `MFTH`, `MPTL`, `MFFK`, `MPUN`, `MFEX`, `MLVF`, `MLRN`, `MSRV`, `MSNT` |
| 33 | `0x200000000` | `LocalSign` | `LOCAL_SIGN` | Mint a proof that this machine agreed to run bytes it installed itself, and leave the line on why that install failed. | `MLSG`, `MAIS` (the line of its failed install only) |
| 34 | `0x400000000` | `StreamImport` | `STREAM_IMPORT` | Stream a file into the data volume, kept only if it hashes to the digest named first. Grants no read. | `MDFB`, `MDFD`, `MDRM` |
| 35 | `0x800000000` | `DeviceSecret` | `DEVICE_SECRET` | Receive the TPM-derived device secret of this machine and its boot slots, and run the TPM half of enrolment. | `MDVS`, `MBSL`, `MENR`, `MSLR` |
| 36 | `0x1000000000` | `InputConsumer` | `INPUT_CONSUMER` | Drain and wait on the input ring, which carries every keystroke. Held by input_router alone. | `MIED`, `MIEW` |
| 37 | `0x2000000000` | `CameraCapture` | `CAMERA_CAPTURE` | Take frames from a camera. The kernel gates no call with it; the USB stack and the compositor indicator check a peer with `MkCapCheck`. Held by no capsule until a signed policy (`scripts/check_capture_caps.py`). | none |
| 38 | `0x4000000000` | `MicrophoneCapture` | `MICROPHONE_CAPTURE` | Take samples from a microphone, checked as `CameraCapture` is by the audio service and the indicator. Held by no capsule until a signed policy. | none |
| 39 | `0x8000000000` | `ScreenCapture` | `SCREEN_CAPTURE` | Copy the whole screen through the compositor, which shows a notice while it does. Held by no capsule until a signed policy. | none |
| 40 | `0x10000000000` | `UserFiles` | `USER_FILES` | Keep the files of the person on the data volume, as numbered objects under `/u/`. Held by the user-files broker alone. | `MUOP`, `MUOR`, `MUOS`, `MUOD` |
| 41 | `0x20000000000` | `AcpiOwner` | `ACPI_OWNER` | Run the firmware AML: its tables, regions, ports and configuration space, its events, and the late PCI probe. The calls also ask that the caller own the `acpi` service. Held by the ACPI capsule alone; `Admin` does not imply it. | `MTBL`, `MRGN`, `MRIO`, `MRPC`, `MAPW`, `MAEV`, `MASL`, `MSMB`, `MACP`, `MAHO`, `MPPF`, `MPDP`, `MAFO`, `MAHE`, `MAPD`, `MAUP`, `MAXP`, `MAMR`, `MAPX`, `MAOG`, `MALP`, `MAFP`, `MRSL`, `MALD`, `MATL` |
| 42 | `0x40000000000` | `PolicyPush` | `POLICY_PUSH` | Push a policy decision to the kernel. Held by the policy capsule alone; `Admin` does not imply it. | `APPS` |
| 43 | `0x80000000000` | `PowerControl` | `POWER_CONTROL` | Power the machine off or reset it, wiping on the way. Held by the power and ACPI capsules; `Admin` does not imply it. | `ARBT`, `ASDN` |
| 44 | `0x100000000000` | `ProcessSpawn` | `PROCESS_SPAWN` | Start a signed program as the child of the caller itself, inside the capabilities of the caller. Held by no capsule yet. | |
| 45 | `0x200000000000` | `Workbench` | `WORKBENCH` | Seal and admit what a developer workbench built, for that workbench alone. Reserved for the workbench personality; held by no capsule yet. Never ambient. | |
| 46 | `0x400000000000` | `RawNetInject` | `RAW_NET_INJECT` | Put a hand-built IP packet on the lab card, past the stack. Only net.raw, in a lab build; a standard build never lets a spawn keep it. | |
| 47 | `0x800000000000` | `RawNetCapture` | `RAW_NET_CAPTURE` | Read every frame the lab card hears, other hosts' included. Only net.raw, in a lab build; a standard build never lets a spawn keep it. | |
| 48 | `0x1000000000000` | `DrivePackages` | `DRIVE_PACKAGES` | Read the packages data drive (`MkDriveRead` role 1). For the vfs. | |
| 49 | `0x2000000000000` | `DriveModels` | `DRIVE_MODELS` | Read the models data drive (`MkDriveRead` role 2). For engine.tide. | |
| 50 | `0x4000000000000` | `ThreadRedirect` | `THREAD_REDIRECT` | Redirect a thread of its own process at its next return to user mode (`MkThreadRedirect`, ADR 0002). Optional; held by no capsule yet. Never ambient. | |
| 51 | `0x8000000000000` | `Enrol` | `ENROL` | Read the TPM endorsement key, its certificate and the attestation key, and activate a registrar credential, for nsh/1 enrolment; never the device secret, the boot slots or an AK signature. nsh.attest alone. Never ambient. | `MENR` |
