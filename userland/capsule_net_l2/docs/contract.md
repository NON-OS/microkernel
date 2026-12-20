# capsule_net_l2: the contracts, authority and privacy

This page covers the system calls the capsule makes, the interface it serves, the authority it holds, and its privacy and persistence posture.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x0001c`: Network (`0x04`), IPC (`0x08`) and Memory
  (`0x10`). the kernel mirror (`src/userspace/capsule_net_l2/spawn.rs`) requests
  exactly `Capability::IPC | Capability::Memory | Capability::Network`. no
  optional caps.
- service `service:4400:net.l2`, reply `reply:4401:endpoint.net.l2.reply`,
  declared for the manifest; the kernel registers the `net.l2` name at spawn.
- the feature is `nonos-capsule-net-l2`, namespace
  `systems.nonos.net.l2`.
- it reaches the kernel only over the `MkIpc*` syscall surface. it serves
  requests with `MkIpcRecvFrom` (`mk_ipc_recv_from`) and answers with
  `MkIpcReply` (`mk_ipc_reply`); it finds and drives the NIC driver capsule with
  `MkServiceLookup` (`mk_service_lookup`) and `MkIpcCall` (`mk_ipc_call`). it
  paces its bring-up loop with `MkYield` (`mk_yield`) and leaves with `MkExit`
  (`mk_exit`) only when the heap fails to initialise.
- the kernel `HELD` list lets only `net.core` and `net.l2` reach a wired card
  driver (`src/services/registry/held.rs`).

## Interface contract

requests carry the 20-byte header shared by the stack capsules, magic
`0x4E4C3200` ("NL2\0"), version 1 ([`src/protocol/header.rs`](../src/protocol/header.rs)). the op set
([`src/protocol/ops.rs`](../src/protocol/ops.rs)):

| Op | Value | Who may call | Meaning |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | anyone | liveness |
| `OP_GET_MAC` | 2 | anyone | the MAC of the card |
| `OP_GET_LINK` | 3 | anyone | link state from the driver |
| `OP_SEND_FRAME` | 4 | `net.ip`, `net.dhcp.client` | send one ethernet frame |
| `OP_POLL_FRAME` | 5 | `net.ip`, `net.dhcp.client` | take one received frame |
| `OP_ARP_RESOLVE` | 6 | anyone | IPv4 to MAC, from the cache or by asking |
| `OP_SET_IP` | 7 | `net.dhcp.client` | the address ARP answers for |
| `OP_LIST_SENT` | 8 | `app.settings` and its two instance names | a page of the sent ledger |

every frame handed to the NIC is first counted in the sent ledger
(`nonos_sent_ledger`, `src/sent/`): one entry per sender and destination (protocol, IPv4 address,
port), with when it was first and last sent to since boot, its frames and its
bytes. it is held in memory only, at most 64 destinations, the one sent to
longest ago dropped and counted past that. only the Settings app may read it.

[`src/server/authz.rs`](../src/server/authz.rs) compares the pid of the sender with the pid the registry bound
to the named service. the errnos are in [`src/protocol/errno.rs`](../src/protocol/errno.rs): `E_NO_LINK`,
`E_NO_NEIGHBOUR`, `E_TX_BUSY`, `E_RX_EMPTY`, `E_PERM` and the header errors.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x0001c` is the whole authority the capsule asks for:
Network, IPC and Memory. Network because the kernel registers a network service
only for a holder of it. no CoreExec, Crypto, FileSystem, Debug, Driver,
DeviceEnum, MMIO, IRQ, DMA or PIO: the NIC driver owns the hardware, and this
capsule reaches it only by IPC. the kernel installs the mask from the verified
manifest at spawn and the capsule cannot widen it.

## Privacy and persistence

the capsule sees link-layer addresses and frames in transit. it keeps the ARP
cache in memory and writes nothing to storage. it reads no user data and holds
no secret.
