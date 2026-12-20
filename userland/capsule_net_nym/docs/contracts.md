# capsule_net_nym: the contracts

This page gives the microkernel contract of the capsule and the interface it offers.

## Microkernel contract

| | |
|---|---|
| handle | `net.nym` |
| endpoint | `service:4470:net.nym` |
| reply endpoint | `reply:4471:endpoint.net.nym.reply` |
| capabilities | `0x0003c` (Network, IPC, Memory, Crypto), Debug optional |
| transport | `net.tcp`, registered by `net.core` |
| kernel mirror | `src/userspace/capsule_net_nym` |

The syscalls it uses:

- `MkIpcRecvFrom` receives requests on inbox 0 with a 400 ms timeout
 (`userland/capsule_net_nym/src/server/runner.rs`). Before setup completes, `MkIpcRecv` waits on the same inbox
 (`userland/capsule_net_nym/src/main.rs`).
- `MkIpcReply` answers the kernel-attested sender pid (`userland/capsule_net_nym/src/server/respond.rs`).
- `MkIpcCall` reaches `net.tcp` (`userland/capsule_net_nym/src/tcp_client/envelope.rs:30`).
- `MkIpcCallTimeout` asks `net.dhcp.client` for lease status before a directory fetch
 (`userland/capsule_net_nym/src/directory_sync/lease.rs:58`).
- `MkServiceLookup` resolves `net.tcp`, `net.dhcp.client`, and `net.admin` for control-op
 authorization (`userland/capsule_net_nym/src/server/authz.rs`).
- The libc crypto calls `crypto_random`, `crypto_hash`, `crypto_hmac_sha256`,
 `crypto_hkdf_sha256`, `crypto_encrypt`, `crypto_decrypt`, `crypto_x25519_public` and
 `crypto_x25519_shared`.
- `MkDebug` writes the `[NET-NYM]` serial markers. `MkTimeMillis`, `MkUptimeMs`, `MkIdleMs`
 and `MkYield` pace the loops.

The kernel does not build Sphinx packets, hold mix keys, choose routes or talk to gateways.

## Interface contract

Operations are listed in `userland/capsule_net_nym/src/protocol/ops.rs:17`. The ones a caller normally
needs are open session, set destination, send, receive and close; the rest
configure topology, timing, credentials and the trust anchor.

| Operation | Value | Caller |
|---|---|---|
| `OP_HEALTHCHECK` | 1 | any |
| `OP_SET_GATEWAY` | 2 | admin |
| `OP_OPEN_SESSION` | 3 | any |
| `OP_SEND` | 4 | session owner |
| `OP_RECV` | 5 | session owner |
| `OP_COVER_TICK` | 6 | session owner |
| `OP_CLOSE` | 7 | session owner |
| `OP_SET_TOPOLOGY` | 8 | admin |
| `OP_SET_CREDENTIAL` | 9 | admin |
| `OP_CREATE_SURB` | 10 | session owner |
| `OP_SEND_REPLY` | 11 | session owner |
| `OP_SET_TIMING` | 12 | admin |
| `OP_SET_AUTHORITY` | 13 | admin |
| `OP_SYNC_DIRECTORY` | 14 | admin |
| `OP_TOPOLOGY_STATUS` | 15 | any |
| `OP_TIMING_STATUS` | 16 | any |
| `OP_SET_DESTINATION` | 17 | session owner; any number of sessions at once |
| `OP_SET_IDENTITY` | 18 | admin |
| `OP_GET_EXIT` | 19 | any |
| `OP_RECV_BATCH` | 20 | session owner |
| `OP_SET_COVER` | 21 | admin |
| `OP_ADDRESS` | 22 | session owner |
| `OP_LISTEN_INBOX` | 23 | session owner; one session at a time, `E_BUSY` for a second |

"Admin" means the sender pid must equal the pid registered as `net.admin`
(`userland/capsule_net_nym/src/server/authz.rs`). No capsule registers that name today, so every admin op answers
`E_PERM` (deny by default). Sessions are kept per owner pid in the session table
(`userland/capsule_net_nym/src/state/table`).

Each session also gets a serial when it opens, from a counter that never repeats in the
life of `net.nym` (`userland/capsule_net_nym/src/state/table/serial.rs`). A reply carries no session id: it comes
back on a reply block, and the key of each block is kept with the serial of the session it
was built for (`userland/capsule_net_nym/src/surb/store.rs`). The reply is rebuilt in sets named by that serial and
handed to that session alone, which also counts the block as spent and sends any top up.
A session that closes, or is reaped with its ended client, takes its keys and its
part-built sets with it (`userland/capsule_net_nym/src/state/table/retire.rs`); a reply on one of its blocks then
opens under nothing and is dropped without an answer. A later session, even of a process
on the same pid, inherits none of it.
