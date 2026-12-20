# capsule_net_sockets: contracts and authority

What the socket layer needs from the kernel, what it serves, the authority it holds and what it keeps.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS := 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
  (`0x10`). `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, granted only by a
  `capsule-serial-debug` build; the kernel mirror
  (`src/userspace/capsule_net_sockets/spawn.rs`) requests `Capability::IPC |
  Capability::Memory | serial_debug_cap() | Capability::Network`.
- service `service:4460:net.sockets`, reply
  `reply:4461:endpoint.net.sockets.reply`, declared in `Capsule.mk`. the feature
  is `nonos-capsule-net-sockets`, namespace `systems.nonos.net.sockets`.
- it serves callers with `MkIpcRecvFrom` (`mk_ipc_recv_from`) and `MkIpcRecv`
  (`mk_ipc_recv`) and answers with `MkIpcReply` (`mk_ipc_reply`). it reaches the
  transports with `MkIpcCall` under a timeout (`mk_ipc_call_timeout`) after
  `MkServiceLookup` (`mk_service_lookup`), checks owners with `MkPidAlive`
  (`mk_pid_alive`), reads the clock with `MkTimeMonotonic` (`mk_uptime_ms`) and
  `MkTimeMillis` (`mk_time_millis`), and waits with `MkYield` (`mk_yield`).

## Interface contract

the capsule serves the `net.sockets` endpoint. requests carry the 20 byte
header shared by the stack capsules, magic `0x4E534B54` ("NSKT"), version 1.

| Op | Value | Meaning |
|---|---|---|
| `OP_HEALTHCHECK` | 1 | liveness |
| `OP_SOCKET` | 2 | a handle: family 4, kind 1 stream, 2 datagram, 3 mixnet |
| `OP_BIND` | 3 | bind a local port |
| `OP_LISTEN` | 4 | listen on a stream socket |
| `OP_ACCEPT` | 5 | take a connection off a listener; the answer is the new handle, then the peer IPv4 address and its port (10 bytes) |
| `OP_CONNECT` | 6 | connect to an address |
| `OP_SEND` | 7 | send bytes |
| `OP_RECV` | 8 | receive bytes |
| `OP_CLOSE` | 9 | release the handle and its transport |
| `OP_GETSOCKOPT` | 10 | read an option |
| `OP_SETSOCKOPT` | 11 | set an option |
| `OP_CONNECT_HOST` | 12 | connect to a host name |
| `OP_POLL` | 13 | readable and writable state |
| `OP_CONNECT_NB` | 14 | connect without waiting |

handles are keyed by pid and handle; a request answers only its owner. a frame
that fails header parsing is still answered, under the op and request id it
names, or under zeros when it is too short.

## Authority

`CAPSULE_REQUIRED_CAPS := 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
(`0x10`). `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, granted only by a
`capsule-serial-debug` build. no CoreExec, Crypto, FileSystem or hardware bits.
the kernel requires Network of every sender, so a capsule without it cannot open
a socket here. the kernel installs the mask from the verified manifest at spawn
and the capsule cannot widen it.

## Privacy and persistence

the table holds each socket owner, kind, addresses and transport handle in
memory. payloads pass through and are not kept beyond what a mixnet read holds
for its caller. nothing is written to storage.
