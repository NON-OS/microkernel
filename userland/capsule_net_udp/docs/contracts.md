# capsule_net_udp: the contracts

This page gives the microkernel contract of the capsule, the interface it offers, and the authority it holds.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS := 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
  (`0x10`). the kernel mirror (`src/userspace/capsule_net_udp/spawn.rs`)
  requests `Capability::IPC | Capability::Memory | Capability::Network`, the
  same mask.
- service `service:4420:net.udp`, reply `reply:4421:endpoint.net.udp.reply`,
  declared in `Capsule.mk`. the feature is `nonos-capsule-net-udp`, namespace
  `systems.nonos.net.udp`.
- it serves callers with `MkIpcRecvFrom` (`mk_ipc_recv_from`) on inbox 0 and
  answers with `MkIpcReply` (`mk_ipc_reply`). it reaches `net.ip` with
  `MkIpcCall` (`mk_ipc_call`) after one `MkServiceLookup` (`mk_service_lookup`),
  and uses `MkPidAlive` (`mk_pid_alive`) to find clients that ended and
  `MkYield` (`mk_yield`) to wait.

## Interface contract

the capsule serves the `net.udp` endpoint. requests carry the 20 byte header
shared by the stack capsules, magic `0x4E554450` ("NUDP"), version 1.

| Op | Value | Meaning |
|---|---|---|
| `OP_HEALTHCHECK` | 1 | liveness |
| `OP_BIND` | 2 | own a port |
| `OP_UNBIND` | 3 | give a port back |
| `OP_SEND` | 4 | send one datagram from a port the caller owns |
| `OP_RECV` | 5 | take one datagram for a port the caller owns |

a port has one owner; `OP_SEND` and `OP_RECV` from any other caller are
refused. a frame that fails header parsing is still answered, under the op and
request id it names, or under zeros when it is too short.

## Authority

`CAPSULE_REQUIRED_CAPS := 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
(`0x10`). Network because the kernel registers a network service only for a
holder of it, so a caller without it cannot send here. no CoreExec, Crypto,
FileSystem, Debug or hardware bits. the kernel installs the mask from the
verified manifest at spawn and the capsule cannot widen it.
