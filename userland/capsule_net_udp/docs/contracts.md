# capsule_net_udp: the contracts

This page gives the microkernel contract of the capsule, the interface it offers, and the authority it holds.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS := 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
  (`0x10`) ([Capsule.mk](../Capsule.mk#L14 "CAPSULE_REQUIRED_CAPS")). The kernel mirror requests
  `Capability::IPC | Capability::Memory | Capability::Network`, the same mask
  ([`spawn.rs:55-57`](../../../src/userspace/capsule_net_udp/spawn.rs#L55-L57 "requested_caps")).
- Service `service:4420:net.udp`, reply `reply:4421:endpoint.net.udp.reply`; the feature is `nonos-capsule-net-udp`,
  namespace `systems.nonos.net.udp` ([Capsule.mk](../Capsule.mk#L10-L13 "CAPSULE_FEATURE")).
- It serves callers with `ipc_recv_from` and answers with `ipc_reply` ([`runner.rs:22`](../src/server/runner.rs#L22 "ipc_recv_from"),
  [`respond.rs:20`](../src/server/respond.rs#L20 "ipc_reply")). It reaches `net.ip` with `ipc_call` after one service lookup
  ([`setup.rs:17-23`](../src/setup.rs#L17-L23 "Bring"), [`send.rs:22`](../src/ip_client/send.rs#L22 "ipc_call")), and uses `mk_pid_alive` to find
  clients that ended ([`bind.rs:26`](../src/server/handlers/bind.rs#L26 "mk_pid_alive")) and `mk_yield` to wait ([`main.rs:17-18`](../src/main.rs#L17-L18 "yields")).

## Interface contract

The capsule serves the `net.udp` endpoint. Requests carry the 20-byte header
shared by the stack capsules, magic `0x4E554450` ("NUDP"), version 1 ([`header.rs:19`](../src/protocol/header.rs#L19 "MAGIC"),
[`parse_req.rs:17`](../src/server/parse_req.rs#L17 "parse")).

| Op | Value | Meaning |
|---|---|---|
| `OP_HEALTHCHECK` | 1 | liveness ([`health.rs:17`](../src/server/handlers/health.rs#L17 "HEALTHCHECK")) |
| `OP_BIND` | 2 | own a port ([`bind.rs:17-18`](../src/server/handlers/bind.rs#L17-L18 "BIND")) |
| `OP_UNBIND` | 3 | give a port back ([`unbind.rs:17`](../src/server/handlers/unbind.rs#L17 "UNBIND")) |
| `OP_SEND` | 4 | send one datagram from a port the caller owns ([`send.rs:17-18`](../src/server/handlers/send.rs#L17-L18 "SEND")) |
| `OP_RECV` | 5 | take one datagram for a port the caller owns ([`handle.rs:17-18`](../src/server/handlers/recv/handle.rs#L17-L18 "RECV")) |

A port has one owner ([`table.rs:17-18`](../src/state/table.rs#L17-L18 "BindTable")). A frame that fails header parsing is still answered,
under the op and request id it names, or under zeros when it is too short ([`parse_req.rs:17-18`](../src/server/parse_req.rs#L17-L18 "refused")).

## Authority

`CAPSULE_REQUIRED_CAPS := 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
(`0x10`) ([Capsule.mk](../Capsule.mk#L3 "IPC")). No CoreExec, Crypto, FileSystem, Debug or hardware bits: the manifest names no optional
mask ([Capsule.mk](../Capsule.mk#L14-L15 "CAPSULE_REQUIRED_CAPS")).
