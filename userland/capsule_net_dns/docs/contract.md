# capsule_net_dns: microkernel and interface contracts, lifecycle and failures

This page covers what the capsule asks of the microkernel, the interface it
serves, the authority it holds, what it keeps, how it runs and fails, and
what it implements today.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS = 0x0001c`: Network (`0x04`), IPC (`0x08`) and
  Memory (`0x10`). the kernel mirror
  (`src/userspace/capsule_net_dns/spawn.rs`) requests exactly
  `Capability::IPC | Capability::Memory |
  Capability::Network`. no optional caps.
- service `service:4450:net.dns`, reply `reply:4451:endpoint.net.dns.reply`,
  declared for the manifest; the kernel registers the `net.dns` name at spawn.
- the feature is `nonos-capsule-net-dns`, namespace `systems.nonos.net.dns`.
- it reaches the kernel only over the `MkIpc*` syscall surface. it serves its
  endpoint with `MkIpcRecvFrom` (`mk_ipc_recv_from`) and `MkIpcReply`
  (`mk_ipc_reply`); it resolves `net.udp` and `net.dhcp.client` with
  `MkServiceLookup` (`mk_service_lookup`) and drives the UDP socket (bind, send,
  recv) and the lease lookup with `MkIpcCall` (`mk_ipc_call`). it reads the
  clock for resend and deadline timing with `MkTimeMillis` (`mk_time_millis`),
  paces its waits with `MkYield` (`mk_yield`), and calls `MkExit` (`mk_exit`)
  only when the heap fails to initialise. `CryptoRandom`, which needs no
  capability, draws each query id and source port.

## Interface contract

requests carry the 20-byte header shared by the stack capsules, magic
`0x4E444E53` ("NDNS"), version 1. the op set (`userland/capsule_net_dns/src/protocol/ops.rs`):

| Op | Value | Who may call | Meaning |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | anyone | liveness |
| `OP_RESOLVE_A` | 2 | anyone | IPv4 address for a name |
| `OP_RESOLVE_AAAA` | 3 | anyone | IPv6 address for a name |
| `OP_FLUSH_CACHE` | 4 | `net.admin` | empty the cache |
| `OP_SET_UPSTREAM` | 5 | `net.admin` | change the upstream resolver |

no capsule registers `net.admin`, so the last two answer `E_PERM` to everyone
(`userland/capsule_net_dns/src/server/authz.rs`). errnos: `E_TIMEOUT`, `E_NXDOMAIN`, `E_SERVFAIL`,
`E_BAD_ANSWER`, `E_NO_RESOLVER`, `E_NAME_INVALID`, `E_PERM` and the header errors.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x0001c` is the whole authority the capsule asks for:
Network, IPC and Memory. Network because the kernel registers a network
service only for a holder of it. Each query id and source port is drawn with
`CryptoRandom`, which needs no capability.
no CoreExec, FileSystem, Debug or hardware bits. the kernel installs the mask
from the verified manifest at spawn and the capsule cannot widen it.

## Privacy and persistence

a lookup names the host to the upstream resolver and to everyone on the path:
queries go in the clear. the cache lives in memory and nothing is logged or
written to storage. this capsule reads no network route; callers that must not
look a name up in the clear ask `nonos_route_link::direct_refusal` first.

## Runtime lifecycle

`_start` (`userland/capsule_net_dns/src/main.rs`) initialises the heap, loops `setup::run` behind
`MkYield` until `net.udp` is resolved (`userland/capsule_net_dns/src/setup.rs`), and asks
`net.dhcp.client` for the lease; the leased DNS server becomes the upstream
when there is one (`src/dhcp_upstream`). there is no default resolver: until
the lease or an admin names one, a lookup asks the lease again (500 ms at
most) and is otherwise refused with `E_NO_RESOLVER` (14) before any query
leaves. it then serves inbox 0 forever
(`userland/capsule_net_dns/src/server/runner.rs`). it is not restarted.

## Failure model

a frame that fails header parsing is still answered, under the op and request id
it names, or under zeros when it is too short. the two `net.admin` ops answer
`E_PERM` to everyone. `exchange` sends from a random high port, resends every
`RESEND_MS` (400 ms) and gives up with `E_TIMEOUT` after `DEADLINE_MS` (3 s),
timed with `MkTimeMillis`. it reads a packet further only when it comes from the
upstream address and port 53 and is a response with the id of this query and
question; anything else is ignored and the wait goes on, so a stray or forged
packet cannot end the lookup. a server failure maps to `E_SERVFAIL`, a reply to
this query whose answer cannot be read to `E_BAD_ANSWER` (13), no resolver to
`E_NO_RESOLVER` (14), a missing
name to `E_NXDOMAIN`, a malformed name to `E_NAME_INVALID`. if the heap cannot
initialise at start, `_start` calls `mk_exit(1)`.

## Current implemented surface

the five ops above, each with a handler in `src/server/handlers`. the resolver
(`src/dns`): `first_address` takes a record of the asked type owned by the asked
name, or by the name a chain of up to `MAX_CHAIN`, eight, CNAMEs leads to; the
TTL is the least along the chain and a loop ends with no answer. names are read
with compression pointers that must point strictly backwards, labels of at most
63 bytes and names of at most 255. A records are cached for their TTL, never
longer than one day, in `ENTRY_CAP`, 128 slots; AAAA answers are not cached.
