# capsule_net_tcp: microkernel and interface contracts, lifecycle and failures

This page covers what the capsule asks of the microkernel, the interface it
serves, the authority it holds, what it keeps, how it runs and fails, and
what it implements today.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS := 0x0001c`: Network (`0x04`), IPC (`0x08`) and
  Memory (`0x10`). the kernel mirror
  (`src/userspace/capsule_net_tcp/spawn.rs`) requests `Capability::IPC |
  Capability::Memory | Capability::Network`, the same mask.
- service `service:4430:net.tcp`, reply `reply:4431:endpoint.net.tcp.reply`,
  declared in `Capsule.mk`. the feature is `nonos-capsule-net-tcp`, namespace
  `systems.nonos.net.tcp`.
- it serves callers with `MkIpcRecvFrom` (`mk_ipc_recv_from`) on inbox 0 and
  answers with `MkIpcReply` (`mk_ipc_reply`). it sends and receives segments
  through `net.ip` with `MkIpcCall` (`mk_ipc_call`) after one `MkServiceLookup`
  (`mk_service_lookup`), reads the clock with `MkTimeMillis` (`mk_time_millis`),
  finds ended owners with `MkPidAlive` (`mk_pid_alive`), and waits with
  `MkYield` (`mk_yield`).

## Interface contract

the capsule serves the `net.tcp` endpoint. requests carry the 20 byte header
shared by the stack capsules, magic `0x4E544350` ("NTCP"), version 1.

| Op | Value | Meaning |
|---|---|---|
| `OP_HEALTHCHECK` | 1 | liveness |
| `OP_LISTEN` | 2 | passive open |
| `OP_CONNECT` | 3 | active open; blocks until established or 8 s pass |
| `OP_ACCEPT` | 4 | take an established connection off a listener |
| `OP_SEND` | 5 | queue bytes |
| `OP_RECV` | 6 | take received bytes, never more than the reply carries |
| `OP_CLOSE` | 7 | close |
| `OP_SHUTDOWN` | 8 | handled as a close |
| `OP_STATE` | 9 | the state of the connection |

a connection answers only its owner. a frame that fails header parsing is still
answered, under the op and request id it names, or under zeros when it is too
short. errnos are in `userland/capsule_net_tcp/src/protocol/errno.rs`.

## Authority

`CAPSULE_REQUIRED_CAPS := 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
(`0x10`). Network because the kernel registers a network service only for a
holder of it. The random ISS key is drawn with `CryptoRandom`, which needs no
capability. no
CoreExec, FileSystem, Debug or hardware bits. the kernel installs the mask from
the verified manifest at spawn and the capsule cannot widen it.

## Privacy and persistence

connections and their buffers live in memory and end with the process. nothing
is logged or written to storage.

## Runtime lifecycle

spawned by the verified path. `setup` resolves `net.ip` through
`MkServiceLookup`, waits until it is registered, seeds its ISS key from
`crypto_random`, then serves inbox 0. the server loop takes a request with
`MkIpcRecvFrom`, runs it, drives timers on each tick, and answers with
`MkIpcReply`. it is long lived and holds the one endpoint open.

## Failure model

- unknown ops are answered with `E_BAD_OP`, never dropped
  (`userland/capsule_net_tcp/src/server/runner.rs`); a dropped frame would leave the caller blocked.
- segments are checked as RFC 9293 and RFC 5961 ask: none to or from an address
  no unicast host can have, no ACK for bytes never sent, a reset believed only
  at exactly `RCV.NXT` and answered elsewhere in the window with a challenge
  ACK.
- the transmit seed is random per key so a forged SYN cannot predict the ISS.
- a malformed frame is answered rather than dropped.
- `OP_CONNECT` blocks the whole server for up to eight seconds while the
  handshake runs; this is a known limit, listed in
  [the non-goals](release.md#explicit-non-goals-today).

## Current implemented surface

the nine ops above, served on inbox 0. the full connection table and TCP state
machine (`src/tcp/`, `src/state/`), retransmission, Reno-shaped congestion
control, the reassembly buffer, the persist and linger timers, and the `net.ip`
segment client (`src/ip_client/`).
