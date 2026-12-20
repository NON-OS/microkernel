# capsule_net_ip: contracts and authority

What the IP layer needs from the kernel, what it serves, the authority it holds and what it keeps.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
  (`0x10`). the kernel mirror (`src/userspace/capsule_net_ip/spawn.rs`) requests
  exactly `Capability::IPC | Capability::Memory | Capability::Network`. no
  optional caps.
- service `service:4402:net.ip`, reply `reply:4403:endpoint.net.ip.reply`,
  declared for the manifest; the kernel registers the `net.ip` name at spawn.
- the feature is `nonos-capsule-net-ip`, namespace `systems.nonos.net.ip`.
- it reaches the kernel only over the `MkIpc*` syscall surface. it serves
  requests with `MkIpcRecvFrom` (`mk_ipc_recv_from`) and answers with
  `MkIpcReply` (`mk_ipc_reply`); it resolves `net.l2` with `MkServiceLookup`
  (`mk_service_lookup`) and sends and polls frames through it with `MkIpcCall`
  (`mk_ipc_call`). it paces bring-up with `MkYield` (`mk_yield`) and calls
  `MkExit` (`mk_exit`) only when the heap fails to initialise.

## Interface contract

requests carry the 20-byte header shared by the stack capsules, magic
`0x4E495034` ("NIP4"), version 1 ([`src/protocol/header.rs`](../src/protocol/header.rs)). the op set
([`src/protocol/ops.rs`](../src/protocol/ops.rs)):

| Op | Value | Who may call | Meaning |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | anyone | liveness |
| `OP_GET_CONFIG` | 2 | anyone | address, prefix and gateway |
| `OP_SET_CONFIG` | 3 | `net.dhcp.client` | install a lease and its default route |
| `OP_SEND_PACKET` | 4 | anyone | build and send one IPv4 packet |
| `OP_POLL_PACKET` | 5 | anyone | the next inbound packet of one protocol |
| `OP_ROUTE_ADD` | 6 | `net.admin` | add a route |
| `OP_ROUTE_CLEAR` | 7 | `net.admin` | empty the table |

[`src/server/authz.rs`](../src/server/authz.rs) compares the pid of the sender with the pid the registry bound
to the named service. no capsule registers `net.admin`, so `OP_ROUTE_ADD` and
`OP_ROUTE_CLEAR` answer `E_PERM` to everyone.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x0001c` is the whole authority the capsule asks for:
Network, IPC and Memory. Network because the kernel registers a network service
only for a holder of it. no CoreExec, Crypto, FileSystem, Debug or hardware
bits: the card belongs to the NIC driver capsule, reached indirectly through
`net.l2`. the kernel installs the mask from the verified manifest at spawn and
the capsule cannot widen it.

## Privacy and persistence

the capsule holds the interface address, prefix, gateway and route table in
memory. packets pass through and are not kept or logged. it writes nothing to
storage and holds no secret.
