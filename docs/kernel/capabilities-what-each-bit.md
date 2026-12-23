# Capabilities: What each bit admits

Part of [Capabilities](capabilities.md).

## What each bit admits

The gates below are read from the cap table: `check` for the microkernel calls
(`src/syscall/contract/cap_table/mk.rs` and the `mk_*.rs` files beside it), and
the crypto, admin and graphics tables beside it. `Admin` stands in for
`RegisterService`, and for `ProcessControl` in `MkKill` but not in
`MkProcStat`. It stands in for neither `SpawnWindow` nor `DeviceEnum`, and for
no broker or input bit: `can_driver` and its siblings ask for their own bit
alone ([`src/capabilities/token/types/authority_broker.rs:29-66`](../../src/capabilities/token/types/authority_broker.rs#L29-L66 "can_driver")). No capsule
holds `Admin`.

| Bit | Kernel name | What it admits |
|---:|---|---|
| 0 | `CoreExec` | With `IPC` and `Memory`, `MkCapsuleVerify`, and `MkCapsuleLoad` for a caller that also holds `SpawnBroker` or `ProcessSpawn`. |
| 1 | `IO` | Nothing. The kernel list marks it as enforcing nothing. |
| 2 | `Network` | Reaching the network services, and `MkSendConsentTake`. Removed on offline boots. A holder is refused `MkAttestDoc`. |
| 3 | `IPC` | The eight IPC calls, `MkThreadSpawn`, `MkWait`, `MkKill`, `MkJob`, `MkProcOutput`, `MkProcError`, `MkProcInput`, `MkStdinRead`, `MkStdoutWrite`, `MkStderrWrite`, `MkPrivateWrite`, `MkToolRun`, `MkTtySet`. |
| 4 | `Memory` | `MkMmap`, `MkMunmap`, `MkMprotect`. |
| 5 | `Crypto` | The 12 crypto calls, `CRND` to `CMKY`. |
| 6 | `FileSystem` | `MkDataStat`, `MkDataRead`; with `StoreWrite`, `MkDataImport`, `MkDataPassphrase` and `MkDataHandover`. |
| 7 | `Hardware` | Nothing. The kernel list marks it as enforcing nothing. |
| 8 | `Debug` | `MkDebug`. |
| 9 | `Admin` | `MkCapGrant`; `MkCapRevoke` against another process, asked by its handler; and the stand in role above. No capsule holds it. |
| 10 | `RegisterService` | Claiming one of the run time service names. |
| 11 | `GraphicsDisplayQuery` | `GraphicsDisplayDimensions`, `MkDisplayVsyncWait`. |
| 12 | `GraphicsSurfaceCreate` | `MkSurfaceRegister`, `MkSurfaceShare`, `MkSurfaceRelease`, `MkSurfaceFenceWait`. |
| 13 | `GraphicsSurfaceMap` | `MkSurfaceAttach`, `MkSurfaceFenceRelease`; with `Dma`, `MkDmaImportSurface`, `MkDmaUnimportSurface`. |
| 14 | `GraphicsPresent` | `MkSurfacePresent`. |
| 15 | `DeviceEnum` | `MkDeviceList`, `MkInstallSource`. |
| 16 | `Driver` | `MkDeviceClaim`, `MkDeviceRelease`, `MkPciConfigRead`, `MkPciConfigWrite`. |
| 17 | `Mmio` | `MkMmioMap`, `MkMmioUnmap`, `MkBootFramebuffer`. |
| 18 | `Irq` | `MkIrqBind`, `MkIrqUnbind`, `MkIrqAck`, `MkIrqPoll`, `MkIrqWait`. |
| 19 | `Dma` | `MkDmaMap`, `MkDmaUnmap`; with `GraphicsSurfaceMap`, `MkDmaImportSurface`, `MkDmaUnimportSurface`. |
| 20 | `Pio` | `MkPioGrant`, `MkPioRead`, `MkPioWrite`, `MkPioRelease`. |
| 21 | `InputSource` | `MkInputEventPost`, and `MkAppleHidRead` for the process serving `driver.apple_hid0` alone. |
| 22 | `TimeSet` | `MkTimeAdjust`. `Admin` does not stand in for it. |
| 23 | `SpawnBroker` | `MkCapsuleLoad`, and naming another live pid as the parent of the load. |
| 24 | `SpawnWindow` | `MkSpawnInstance`; launching a capsule for the user beyond the capabilities of the launcher itself (`MkCapsuleLoad`, `MkToolRun`). `Admin` does not stand in. |
| 25 | `ProcessControl` | `MkKill` on a process the caller does not parent, but for a core service, which `Admin` alone ends ([`kill_rule.rs:39`](../../src/syscall/microkernel/kill_rule.rs#L39 "may_kill")), and every field of other processes in `MkProcStat`. |
| 26 | `StoreWrite` | `MkStoreWrite`, `MkStoreRead`; with `FileSystem`, the data import calls. |
| 27 | `EnrolDevRoot` | `MkDevRootRequest`, `MkDevRootConfirm`, `MkDevRootLocal`, `MkLocalConsent`, `MkLocalRestore`. `Admin` does not imply it. |
| 28 | `Keyring` | Nothing that runs. The kernel keyring client checks it in `gate_caller` ([`src/security/keyring_capsule/capability.rs:30-38`](../../src/security/keyring_capsule/capability.rs#L30-L38 "gate_caller")), but no kernel code calls that client, and a capsule sends to the keyring with `IPC` alone. |
| 29 | `Entropy` | Nothing that runs. No kernel code checks it, and a capsule sends to the entropy service with `IPC` alone. |
| 30 | `AppInstall` | `MkAppInstall`, `MkAppLaunch`, `MkAppInstallStatus`, `MkAppUninstall`. |
| 31 | `AttestRead` | `MkAttestEntries`, `MkLogTail`, `MkBootCensus`, `MkTpmVendor`, `MkSendConsentAsk`, `MkSendConsentRedeem`, every field of other processes in `MkProcStat`; `MkAttestDoc` only without `Network`. |
| 32 | `ForeignExec` | On 2026-12-20, 21 published calls: the 18 `MkForeign` and `MkPeer` calls that host a Linux guest, `MkServeOne`, `MkSealNote` and `MkLocalVerify` (`abi/syscalls.toml`). |
| 33 | `LocalSign` | `MkLocalSign`; `MkAppInstallStatus` only to leave the line of its failed install. |
| 34 | `StreamImport` | `MkDataFeedBegin`, `MkDataFeed`, `MkDataRemove`. |
| 35 | `DeviceSecret` | `MkDeviceSecret`, `MkBootSlots`, `MkEnroll` (every operation). |
| 36 | `InputConsumer` | `MkInputEventDrain`, `MkInputEventWait`; input_router alone holds it. |
| 37 | `CameraCapture` | No call. Services check it with `MkCapCheck`: the USB stack before it hands a video interface, the compositor before it takes a camera indicator. No capsule holds it until a signed policy (`scripts/check_capture_caps.py`). |
| 38 | `MicrophoneCapture` | No call. Checked as `CameraCapture` is, by the audio service and the compositor microphone indicator. |
| 39 | `ScreenCapture` | No call. The compositor checks it with `MkCapCheck` before a screenshot (NCMP 0x000C) and shows a notice while it takes one. No capsule holds it until a signed policy. |
| 40 | `UserFiles` | `MkUserObjPut`, `MkUserObjRead`, `MkUserObjSize`, `MkUserObjDrop`; the user-files broker alone holds it. |
| 41 | `AcpiOwner` | `MkAcpiTable`, `MkAcpiRegion`, `MkAcpiPort`, `MkAcpiPci`, `MkAcpiPower`, `MkAcpiEvent`, `MkAcpiSleep`, `MkSmbiosTable`, `MkAcpiCpu`, `MkAcpiHolds`, `MkPciProbeFunction`, `MkPciDepart`, `MkAcpiFunctionOf`, `MkAcpiHwError`, `MkAcpiPlatformDevice`, `MkAcpiUsbPorts`, `MkAcpiExternalPort`, `MkAcpiReserved`, `MkAcpiProximity`, `MkAcpiOscGrant`, `MkAcpiLpit`, `MkAcpiFirstPass`, `MkAcpiSlot`, `MkAcpiLoaded`, `MkAcpiThermalLimit`; the dispatch also asks that the caller own the `acpi` service. capsule_acpi alone holds it. `Admin` does not imply it. |
| 42 | `PolicyPush` | `AdminPolicyPush`; capsule_policy alone holds it. `Admin` does not imply it. |
| 43 | `PowerControl` | `AdminReboot`, `AdminShutdown`; capsule_power and capsule_acpi hold it. `Admin` does not imply it. |
| 44 | `ProcessSpawn` | With `CoreExec`, `IPC` and `Memory`, `MkProcSpawn`: a signed program as the child of the caller itself, inside the set of the caller. Also `MkCapsuleLoad` with the caller as the parent, the alternative to `SpawnBroker` the handler accepts. No capsule holds it. Never ambient. `Admin` does not imply it. |
| 45 | `Workbench` | Reserved for the personality of the developer workbench: sealing and admitting what a workbench built, for that workbench alone. No capsule holds it yet and no syscall is gated on it yet. Never ambient. |
| 46 | `RawNetInject` | Nothing in the kernel: net.raw asks for it before it puts a hand-built IP packet on the lab card. Only a lab build lets a spawn keep it. Never ambient; no nsh role may hold it. `Admin` does not imply it. |
| 47 | `RawNetCapture` | Nothing in the kernel: net.raw asks for it before it hands back the frames the lab card hears, other hosts' among them. Only a lab build lets a spawn keep it. Never ambient; no nsh role may hold it. `Admin` does not imply it. |
| 48 | `DrivePackages` | `MkDriveRead` of role 1, the packages data drive (toolchain trees), for the vfs. Never ambient. |
| 49 | `DriveModels` | `MkDriveRead` of role 2, the models data drive, for engine.tide. Never ambient. |
| 50 | `ThreadRedirect` | Reserved for `MkThreadRedirect` (ADR 0002): redirect a thread of its own process at its next return to user mode, for asynchronous `pthread_cancel`. Optional: no capsule holds it yet and no syscall is gated on it yet. Never ambient. |
| 51 | `Enrol` | `MkEnroll` without `AkSign`: the EK public area, the EK certificate, the AK public area and credential activation, for nsh/1 enrolment (`request::permitted`). Held by nsh.attest alone, vendor-signed as DeviceSecret is. Never ambient; Debug is withheld from its holder off the dev profile. |
