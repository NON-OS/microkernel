# capsule_net_dhcp: the contracts

This page gives the microkernel contract of the capsule, the interface it offers, and the authority it holds.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x0001c`: Network (`0x04`), IPC (`0x08`) and
  Memory (`0x10`). the kernel mirror
  (`src/userspace/capsule_net_dhcp/spawn.rs`) requests exactly
  `Capability::IPC | Capability::Memory |
  Capability::Network`, and `serial_debug_cap()`.
- `CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, granted only by a build with
  `capsule-serial-debug`. It carries one line per bound lease,
  `[DHCP] lease <ip>/<prefix> gw <gw> from <server>` (`none` for an address
  the server left out; `userland/capsule_net_dhcp/src/dora/lease_line.rs`), which is how a boot reads
  that the card received the offer and the ack. Without it the lease binds
  all the same.
- service `service:4440:net.dhcp.client`, reply
  `reply:4441:endpoint.net.dhcp.client.reply`, declared for the manifest; the
  kernel registers the `net.dhcp.client` name at spawn.
- the feature is `nonos-capsule-net-dhcp`, namespace
  `systems.nonos.net.dhcp.client`.
- it reaches the kernel only over the `MkIpc*` syscall surface. it serves its
  own endpoint with `MkIpcRecvFrom` (`mk_ipc_recv_from`) and `MkIpcReply`
  (`mk_ipc_reply`); it resolves `net.l2` and `net.ip` with `MkServiceLookup`
  (`mk_service_lookup`) and drives both with `MkIpcCall` (`mk_ipc_call`),
  sending and polling bootp frames on `net.l2` and installing the lease and
  address on `net.ip` and `net.l2`. it paces its ladder with `MkYield`
  (`mk_yield`) and calls `MkExit` (`mk_exit`) only when the heap fails to
  initialise. `CryptoRandom`, which needs no capability, draws each transaction
  id (`nonos_libc::crypto_random`,
  `userland/capsule_net_dhcp/src/state/global.rs`).

## Interface contract

requests carry the 20-byte header shared by the stack capsules, magic
`0x4E444843` ("NDHC"), version 1. the op set (`userland/capsule_net_dhcp/src/protocol/ops.rs`):

| Op | Value | Who may call | Meaning |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | anyone | liveness |
| `OP_LEASE_REQUEST` | 2 | `app.settings` | acquire a lease again |
| `OP_LEASE_STATUS` | 3 | anyone | the current lease |
| `OP_LEASE_RELEASE` | 4 | `app.settings` | give the lease back |
| `OP_LEASE_RENEW` | 5 | `app.settings` | REQUEST the bound address again |

request, renew and release change the address of the machine, so only the Settings
app may send them; any other sender gets `E_PERM` (8). `LEASE_ADMINS` and
`may_change_lease` in `userland/capsule_net_dhcp/src/server/lease_admin.rs` hold the rule.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x0001c` is the whole authority the capsule asks for:
Network, IPC and Memory. Network because the kernel registers a network
service only for a holder of it. Each bootp transaction id is drawn with
`CryptoRandom`, which needs no capability.
Debug is optional, for the lease line alone. no CoreExec, FileSystem or
hardware bits: the card belongs to the NIC driver
capsule, reached through `net.l2`. `net.l2` lets only this capsule and `net.ip`
move frames, and only this capsule set the address. the kernel installs the mask
from the verified manifest at spawn and the capsule cannot widen it.
