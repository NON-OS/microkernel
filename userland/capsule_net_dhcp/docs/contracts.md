# capsule_net_dhcp: the contracts

This page gives the microkernel contract of the capsule, the interface it offers, and the authority it holds.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x0001c`: Network (`0x04`), IPC (`0x08`) and
  Memory (`0x10`) ([Capsule.mk](../Capsule.mk#L16 "CAPSULE_REQUIRED_CAPS")). The kernel mirror requests exactly
  `Capability::IPC | Capability::Memory | Capability::Network`, and `serial_debug_cap()`
  ([`spawn.rs:56-58`](../../../src/userspace/capsule_net_dhcp/spawn.rs#L56-L58 "requested_caps")).
- `CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, granted only by a build with
  `capsule-serial-debug` ([Capsule.mk](../Capsule.mk#L17-L21 "Debug")). It carries one line per bound lease,
  `[DHCP] lease <ip>/<prefix> gw <gw> from <server>`, with `none` for an address
  the server left out ([`lease_line.rs:17-23`](../src/dora/lease_line.rs#L17-L23 "lease")), which is how a boot reads
  that the card received the offer and the ack. Without it the lease binds all the same ([Capsule.mk](../Capsule.mk#L18-L20 "kernel")).
- Service `service:4440:net.dhcp.client`, reply `reply:4441:endpoint.net.dhcp.client.reply`
  ([Capsule.mk](../Capsule.mk#L14-L15 "CAPSULE_SERVICE_ENDPOINT")).
- The feature is `nonos-capsule-net-dhcp`, namespace `systems.nonos.net.dhcp.client`
  ([Capsule.mk](../Capsule.mk#L12-L13 "CAPSULE_FEATURE")).
- It serves its own endpoint with `ipc_recv_from` and `ipc_reply` ([`runner.rs:22`](../src/server/runner.rs#L22 "ipc_recv_from"),
  [`respond.rs:20`](../src/server/respond.rs#L20 "ipc_reply")); it resolves `net.l2` and `net.ip` by service lookup
  ([`discover.rs:19`](../src/setup/discover.rs#L19 "service_lookup_into")) and drives both with `ipc_call`, sending and polling bootp frames on
  `net.l2` and installing the lease and address on `net.ip` and `net.l2` ([`tx.rs:22`](../src/l2_client/tx.rs#L22 "ipc_call"),
  [`set_config.rs:20`](../src/ip_client/set_config.rs#L20 "ipc_call")). It paces its ladder with `mk_yield` and calls `mk_exit` only when the
  heap fails to initialise ([`userland/capsule_net_dhcp/src/main.rs:47-52`](../src/main.rs#L47-L52 "_start")). `random_fill`, which needs no capability, draws each
  transaction id ([`global.rs:17-18`](../src/state/global.rs#L17-L18 "STATE"), [`global.rs:61`](../src/state/global.rs#L61 "random_fill")).

## Interface contract

Requests carry the 20-byte header shared by the stack capsules, magic
`0x4E444843` ("NDHC"), version 1 ([`header.rs:19`](../src/protocol/header.rs#L19 "MAGIC"), [`parse_req.rs:17-18`](../src/server/parse_req.rs#L17-L18 "parse")).
The op set ([`ops.rs:19-23`](../src/protocol/ops.rs#L19-L23 "OP_HEALTHCHECK")):

| Op | Value | Who may call | Meaning |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | anyone | liveness ([`ops.rs:19`](../src/protocol/ops.rs#L19 "OP_HEALTHCHECK")) |
| `OP_LEASE_REQUEST` | 2 | `app.settings` | acquire a lease again ([`ops.rs:20`](../src/protocol/ops.rs#L20 "OP_LEASE_REQUEST")) |
| `OP_LEASE_STATUS` | 3 | anyone | the current lease ([`ops.rs:21`](../src/protocol/ops.rs#L21 "OP_LEASE_STATUS")) |
| `OP_LEASE_RELEASE` | 4 | `app.settings` | give the lease back ([`ops.rs:22`](../src/protocol/ops.rs#L22 "OP_LEASE_RELEASE")) |
| `OP_LEASE_RENEW` | 5 | `app.settings` | REQUEST the bound address again ([`ops.rs:23`](../src/protocol/ops.rs#L23 "OP_LEASE_RENEW")) |

Request, renew and release change the address of the machine, so only the Settings
app may send them; any other sender gets `E_PERM` (8) ([`errno.rs:27`](../src/protocol/errno.rs#L27 "E_PERM")). `LEASE_ADMINS` and
`may_change_lease` hold the rule ([`lease_admin.rs:30-35`](../src/server/lease_admin.rs#L30-L35 "LEASE_ADMINS")).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x0001c` is the whole authority the capsule asks for:
Network, IPC and Memory ([Capsule.mk](../Capsule.mk#L4-L5 "IPC")). Each bootp transaction id is drawn with
`CryptoRandom`, which needs no capability ([Capsule.mk](../Capsule.mk#L5 "CryptoRandom")).
Debug is optional, for the lease line alone. No CoreExec, FileSystem or
hardware bits: the card belongs to the NIC driver capsule, reached through `net.l2` ([Capsule.mk](../Capsule.mk#L1-L2 "net_dhcp")).
`net.l2` lets only this capsule and `net.ip` move frames, and only this capsule set the address
([`send_frame.rs:17`](../../capsule_net_l2/src/server/handlers/send_frame.rs#L17 "OP_SEND_FRAME"), [`poll_frame.rs:17`](../../capsule_net_l2/src/server/handlers/poll_frame.rs#L17 "OP_POLL_FRAME"),
[`set_ip.rs:17`](../../capsule_net_l2/src/server/handlers/set_ip.rs#L17 "OP_SET_IP")).
