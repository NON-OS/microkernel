# nsh/1 capabilities and shipped roles

The kernel capability names a grant and a ceiling use, the ones no role
may hold, and the three roles nsh ships. The index is
[nsh-v1-roles.md](nsh-v1-roles.md).

## Capabilities

There are 50 kernel capabilities, and a wire list has room for 64. Each
name stands for the bit at its index:

| Bit | Name | Bit | Name | Bit | Name | Bit | Name |
|---|---|---|---|---|---|---|---|
| 0 | `CoreExec` | 13 | `GraphicsSurfaceMap` | 26 | `StoreWrite` | 39 | `ScreenCapture` |
| 1 | `IO` | 14 | `GraphicsPresent` | 27 | `EnrolDevRoot` | 40 | `UserFiles` |
| 2 | `Network` | 15 | `DeviceEnum` | 28 | `Keyring` | 41 | `AcpiOwner` |
| 3 | `IPC` | 16 | `Driver` | 29 | `Entropy` | 42 | `PolicyPush` |
| 4 | `Memory` | 17 | `Mmio` | 30 | `AppInstall` | 43 | `PowerControl` |
| 5 | `Crypto` | 18 | `Irq` | 31 | `AttestRead` | 44 | `ProcessSpawn` |
| 6 | `FileSystem` | 19 | `Dma` | 32 | `ForeignExec` | 45 | `Workbench` |
| 7 | `Hardware` | 20 | `Pio` | 33 | `LocalSign` | 46 | `RawNetInject` |
| 8 | `Debug` | 21 | `InputSource` | 34 | `StreamImport` | 47 | `RawNetCapture` |
| 9 | `Admin` | 22 | `TimeSet` | 35 | `DeviceSecret` | 48 | `DrivePackages` |
| 10 | `RegisterService` | 23 | `SpawnBroker` | 36 | `InputConsumer` | 49 | `DriveModels` |
| 11 | `GraphicsDisplayQuery` | 24 | `SpawnWindow` | 37 | `CameraCapture` | 50 | `ThreadRedirect` |
| 12 | `GraphicsSurfaceCreate` | 25 | `ProcessControl` | 38 | `MicrophoneCapture` |  |  |

A name not on this list is unknown.

### Forbidden capabilities

No role ceiling and no escalation ceiling may name any of these twenty-one:

`AcpiOwner`, `Admin`, `CameraCapture`, `Debug`, `DeviceSecret`, `DriveModels`,
`DrivePackages`, `Enrol`, `EnrolDevRoot`, `Keyring`, `LocalSign`, `MicrophoneCapture`,
`PolicyPush`, `PowerControl`, `RawNetCapture`, `RawNetInject`, `ScreenCapture`,
`SpawnWindow`, `ThreadRedirect`, `UserFiles`, `Workbench`.

`SpawnWindow` makes a process a launcher, which the kernel lets load
capsules beyond its own capabilities; a session holding it could pass the
ceiling of its role. `AcpiOwner`, `PolicyPush` and `PowerControl` are the
three slices of Admin.

A login must never be able to mint authority, reach the
secrets of the machine itself, see or hear what is in front of the machine (its camera,
microphone or screen), or reach the files of the person on the volume past the
broker, or put hand-built packets on the wire and read other hosts'
frames (`RawNetInject`, `RawNetCapture`, which only net.raw in a lab build
holds), or read a whole data drive (`DrivePackages`, `DriveModels`, which only the vfs
and engine.tide hold), or send the threads of its process to a handler
(`ThreadRedirect`, which only a manifest grants), or read the TPM
identity keys or activate an enrolment credential (`Enrol`, nsh.attest
alone). A table whose ceiling names one is refused. With twenty-one of the
52 forbidden, a ceiling names at most 31 capabilities.

Implemented in: `userland/nsh_roles/src/caps.rs`, `userland/nsh_roles/src/cap_set.rs`.

## Shipped roles

nsh ships three roles. The role table of a fleet writes them as they are here.

| Role | Ceiling | Escalation ceiling | Approvals | Longest session | Command record |
|---|---|---|---|---|---|
| `auditor` | AttestRead, CoreExec, FileSystem, IPC, Memory | (none) | 2 | 8 h | text |
| `deploy` | CoreExec, FileSystem, IPC, Memory, StoreWrite, StreamImport | AppInstall, CoreExec, FileSystem, IPC, Memory, Network, ProcessControl, StoreWrite, StreamImport | 1 | 1 h | text |
| `operator` | AttestRead, CoreExec, FileSystem, IPC, Memory, ProcessControl | AttestRead, CoreExec, FileSystem, IPC, Memory, Network, ProcessControl, StoreWrite | 1 | 8 h | text |

- `auditor` never escalates: its escalation ceiling is empty, and a grant
  names at least one capability.
- No role reaches the network at login. `AppInstall` makes init fetch a
  marketplace listing the caller names, so it is an outbound request and
  comes only by escalation.
- No shipped ceiling names a forbidden capability, nor `TimeSet` (the
  grant checks trust the host clock), `InputConsumer` (every keystroke),
  `SpawnBroker`, `ForeignExec` or any driver capability.
- `Crypto` (TPM-bound machine keys) and `RegisterService` (service names)
  are left out of every shipped ceiling. Admitting them needs session
  capsules with their own key namespace and scoped service names, which
  is a kernel change (K2 and later).
- The ceiling of a role bounds the capabilities of the session capsule, and through
  it every capsule the session loads: the kernel refuses a load whose
  capabilities pass those of its parent and the ambient set, unless the parent is
  a launcher (`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs`),
  and no ceiling may make it one.

Implemented in: `userland/nsh_roles/src/shipped.rs`, `userland/nsh_roles/README.md`.
