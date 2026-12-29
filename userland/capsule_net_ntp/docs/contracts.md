# capsule_net_ntp: the contracts

This page gives the microkernel contract of the capsule, the interface it offers, and the authority it holds.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS := 0x40001C`: Network (`0x04`), IPC (`0x08`), Memory
  (`0x10`) and TimeSet (`0x400000`). `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug,
  granted only by a `capsule-serial-debug` build; the kernel mirror
  (`src/userspace/capsule_net_ntp/spawn.rs`) requests `Capability::Network |
  Capability::IPC | Capability::Memory | serial_debug_cap() |
  Capability::TimeSet`.
- service `service:4482:net.ntp.client`, reply
  `reply:4483:endpoint.net.ntp.client.reply`, declared in `Capsule.mk`. the
  capsule never reads that inbox: a request sent there is not answered. the
  feature is `nonos-capsule-net-ntp`, namespace `systems.nonos.net.ntp.client`.
- it is a client only. it reaches `net.udp` with `MkIpcCall` (`mk_ipc_call`)
  after one `MkServiceLookup` (`mk_service_lookup`), reads the clock with
  `MkTimeMillis` (`mk_time_millis`), applies the result with `MkTimeAdjust`
  (`mk_time_adjust`), writes `[NTP]` markers with `MkDebug` (`mk_debug`) on a
  serial-debug build, waits with `MkYield` (`mk_yield`), and leaves with
  `MkExit` (`mk_exit`).

## Interface contract

the capsule exposes no served endpoint. it drives `net.udp` as a client
(`userland/capsule_net_ntp/src/udp_client`) over the shared 20 byte stack header, magic `0x4E554450`
("NUDP"), version 1:

| Op | Value | Use |
|---|---|---|
| `OP_BIND` | 2 | local port 50123; `E_PORT_IN_USE` is taken as success |
| `OP_SEND` | 4 | send the SNTP request |
| `OP_RECV` | 5 | poll for the reply |

## Authority

`CAPSULE_REQUIRED_CAPS := 0x40001C` and `CAPSULE_OPTIONAL_CAPS := 0x100`:

| Bit | Name | Why |
|---|---|---|
| 0x000004 | Network | `net.udp` requires it of callers |
| 0x000008 | IPC | `MkServiceLookup`, `MkIpcCall`, the policy store read |
| 0x000010 | Memory | the heap for request and reply buffers |
| 0x000100 | Debug (optional) | the `[NTP]` serial markers; a `capsule-serial-debug` build only |
| 0x400000 | TimeSet | `MkTimeAdjust` |

no CoreExec, Crypto, FileSystem or hardware bit. without Crypto the nonce is drawn
from the random number instruction of the CPU, which takes no bit, and a CPU
without one sends no request (`src/nonce.rs`). TimeSet is the one authority here that changes
system state: whoever controls an accepted reply sets the wall clock of the machine.
the kernel installs the mask from the verified manifest at spawn and the capsule
cannot widen it.
