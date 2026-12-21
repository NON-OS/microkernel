# nsh/1 capabilities and shipped roles

The kernel capability names a grant and a ceiling use, the ones no role
may hold, and the three roles nsh ships. The index is
[nsh-v1-roles.md](nsh-v1-roles.md).

## Capabilities

There are 52 kernel capabilities ([`userland/nsh_roles/src/caps.rs:24-34`](../../userland/nsh_roles/src/caps.rs#L24-L34 "KERNEL_CAPS"), [`src/capabilities/types/defs.rs:101`](../../src/capabilities/types/defs.rs#L101 "Enrol")), and a wire list has room for 64
([`userland/nsh_wire/src/cap_names.rs:30`](../../userland/nsh_wire/src/cap_names.rs#L30 "MAX_CAPS")). Each
name stands for the bit at its index ([`caps.rs:59-61`](../../userland/nsh_roles/src/caps.rs#L59-L61 "bit")):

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
| 12 | `GraphicsSurfaceCreate` | 25 | `ProcessControl` | 38 | `MicrophoneCapture` | 51 | `Enrol` |

A name not on this list is unknown ([`caps.rs:20`](../../userland/nsh_roles/src/caps.rs#L20 "unknown"), [`cap_set.rs:36`](../../userland/nsh_roles/src/cap_set.rs#L36 "Unknown")).

### Forbidden capabilities

No role ceiling and no escalation ceiling may name any of these twenty-one
([`caps.rs:50-55`](../../userland/nsh_roles/src/caps.rs#L50-L55 "FORBIDDEN"), [`cap_set.rs:45`](../../userland/nsh_roles/src/cap_set.rs#L45 "Forbidden")):

`AcpiOwner`, `Admin`, `CameraCapture`, `Debug`, `DeviceSecret`, `DriveModels`,
`DrivePackages`, `Enrol`, `EnrolDevRoot`, `Keyring`, `LocalSign`, `MicrophoneCapture`,
`PolicyPush`, `PowerControl`, `RawNetCapture`, `RawNetInject`, `ScreenCapture`,
`SpawnWindow`, `ThreadRedirect`, `UserFiles`, `Workbench`.

`SpawnWindow` makes a process a launcher, which the kernel lets load
capsules beyond its own capabilities; a session holding it could pass the
ceiling of its role ([`caps.rs:43-46`](../../userland/nsh_roles/src/caps.rs#L43-L46 "SpawnWindow"), [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs:37-41`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L37-L41 "missing")). `AcpiOwner`, `PolicyPush` and `PowerControl` are the
three slices of Admin ([`caps.rs:39-40`](../../userland/nsh_roles/src/caps.rs#L39-L40 "Admin")).

A login must never be able to mint authority, reach the
secrets of the machine itself, see or hear what is in front of the machine (its camera,
microphone or screen), or reach the files of the person on the volume past the
broker, or put hand-built packets on the wire and read other hosts'
frames (`RawNetInject`, `RawNetCapture`, which only net.raw in a lab build
holds, [`defs.rs:89-91`](../../src/capabilities/types/defs.rs#L89-L91 "RawNetInject")), or read a whole data drive (`DrivePackages`, `DriveModels`, which only the vfs
and engine.tide hold, [`defs.rs:93-95`](../../src/capabilities/types/defs.rs#L93-L95 "DrivePackages")), or send the threads of its process to a handler
(`ThreadRedirect`, optional and never ambient, [`defs.rs:97-98`](../../src/capabilities/types/defs.rs#L97-L98 "ThreadRedirect")), or read the TPM
identity keys or activate an enrolment credential (`Enrol`, nsh.attest
alone, [`defs.rs:100-101`](../../src/capabilities/types/defs.rs#L100-L101 "Enrol")). A table whose ceiling names one is refused
([`userland/nsh_roles/src/error.rs:46`](../../userland/nsh_roles/src/error.rs#L46 "CapForbidden")). With twenty-one of the
52 forbidden, a ceiling names at most 31 capabilities.

Implemented in: [`userland/nsh_roles/src/caps.rs:24`](../../userland/nsh_roles/src/caps.rs#L24 "KERNEL_CAPS"), [`userland/nsh_roles/src/cap_set.rs:33`](../../userland/nsh_roles/src/cap_set.rs#L33 "named").

## Shipped roles

nsh ships three roles. The role table of a fleet writes them as they are here
([`userland/nsh_roles/src/shipped.rs:37-74`](../../userland/nsh_roles/src/shipped.rs#L37-L74 "SHIPPED")).

| Role | Ceiling | Escalation ceiling | Approvals | Longest session | Command record |
|---|---|---|---|---|---|
| `auditor` ([`shipped.rs:40-46`](../../userland/nsh_roles/src/shipped.rs#L40-L46 "auditor")) | AttestRead, CoreExec, FileSystem, IPC, Memory | (none) | 2 | 8 h | text |
| `deploy` ([`shipped.rs:50-61`](../../userland/nsh_roles/src/shipped.rs#L50-L61 "deploy")) | CoreExec, FileSystem, IPC, Memory, StoreWrite, StreamImport | AppInstall, CoreExec, FileSystem, IPC, Memory, Network, ProcessControl, StoreWrite, StreamImport | 1 | 1 h | text |
| `operator` ([`shipped.rs:64-73`](../../userland/nsh_roles/src/shipped.rs#L64-L73 "operator")) | AttestRead, CoreExec, FileSystem, IPC, Memory, ProcessControl | AttestRead, CoreExec, FileSystem, IPC, Memory, Network, ProcessControl, StoreWrite | 1 | 8 h | text |

- `auditor` never escalates: its escalation ceiling is empty, and a grant
  names at least one capability ([`shipped.rs:45`](../../userland/nsh_roles/src/shipped.rs#L45 "escalation"), [`grant/parse.rs:42`](../../userland/nsh_wire/src/grant/parse.rs#L42 "is_empty")).
- No role reaches the network at login. `AppInstall` makes init fetch a
  marketplace listing the caller names, so it is an outbound request and
  comes only by escalation ([`shipped.rs:47-48`](../../userland/nsh_roles/src/shipped.rs#L47-L48 "AppInstall")).
- No shipped ceiling names a forbidden capability, nor `TimeSet` (the
  grant checks trust the host clock), `InputConsumer` (every keystroke),
  `SpawnBroker`, `ForeignExec` or any driver capability ([`shipped.rs:19-21`](../../userland/nsh_roles/src/shipped.rs#L19-L21 "TimeSet")).
- `Crypto` (TPM-bound machine keys) and `RegisterService` (service names)
  are left out of every shipped ceiling. Admitting them needs session
  capsules with their own key namespace and scoped service names, which
  is a kernel change (K2 and later) ([`shipped.rs:21-22`](../../userland/nsh_roles/src/shipped.rs#L21-L22 "Crypto")).
- The ceiling of a role bounds the capabilities of the session capsule, and through
  it every capsule the session loads: the kernel refuses a load whose
  capabilities pass those of its parent and the ambient set, unless the parent is
  a launcher ([`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs:20`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L20 "SpawnWindow")),
  and no ceiling may make it one.

Implemented in: [`userland/nsh_roles/src/shipped.rs:37`](../../userland/nsh_roles/src/shipped.rs#L37 "SHIPPED"), [`userland/nsh_roles/README.md`](../../userland/nsh_roles/README.md).
