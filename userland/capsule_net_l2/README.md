# capsule_net_l2

## Role

`capsule_net_l2` is the ethernet and ARP layer of the split network stack. It
sits above one wired NIC driver capsule and below `net.ip` and
`net.dhcp.client`. It passes ethernet frames between them and the card,
reports the MAC of the card, resolves IPv4 next hops with ARP, keeps the
neighbour cache and keeps a ledger of where frames went. It holds no hardware authority of its own.

```text
net.ip / net.dhcp.client --(20-byte "NL2\0" envelope over MkIpc)-->
net.l2 -- ARP cache + sent ledger --> first wired driver.* found ("NNET" envelope)
```

## Endpoint and authority

| Item | Value |
|---|---|
| Service endpoint | `service:4400:net.l2` ([`userland/capsule_net_l2/Capsule.mk:13`](Capsule.mk#L13 "CAPSULE_SERVICE_ENDPOINT")) |
| Reply endpoint | `reply:4401:endpoint.net.l2.reply` ([`userland/capsule_net_l2/Capsule.mk:14`](Capsule.mk#L14 "CAPSULE_REPLY_ENDPOINT")) |
| Capabilities | `0x0001c`, IPC, Memory and Network, no hardware ([`userland/capsule_net_l2/Capsule.mk:16`](Capsule.mk#L16 "CAPSULE_REQUIRED_CAPS"), [`src/userspace/capsule_net_l2/spawn.rs:55-57`](../../src/userspace/capsule_net_l2/spawn.rs#L55-L57 "Capability")) |
| IPC peers | the NIC driver names, `net.ip`, `net.dhcp.client`, `net.dns`, `net.sockets`, the Settings app and a few tools ([`userland/capsule_net_l2/Capsule.mk:19`](Capsule.mk#L19 "CAPSULE_IPC_PEERS")) |

The kernel starts it as `NET-L2` ([`src/userspace/init/spawn_plan/network/spawn_l2.rs:23`](../../src/userspace/init/spawn_plan/network/spawn_l2.rs#L23 "spawn_net_l2_capsule")). A gate names the caller by the process that owns a service name
([`userland/capsule_net_l2/src/server/authz.rs:32-38`](src/server/authz.rs#L32-L38 "authorized")).

## Lifecycle

`_start` initialises the heap (exit status 1 on failure), waits for setup and
serves ([`userland/capsule_net_l2/src/main.rs:40-46`](src/main.rs#L40-L46 "_start")). Setup includes the kernel NIC table by
`#[path]`, walks it in order, keeps only `Link::Wired` cards, and takes the
first whose name the service registry knows
([`userland/capsule_net_l2/src/setup/discover.rs:24`](src/setup/discover.rs#L24 "path"), [`userland/capsule_net_l2/src/setup/discover.rs:40-53`](src/setup/discover.rs#L40-L53 "first_available")). The table lists 17 wired
names, from `driver.virtio_net0` to `driver.rtl8153_0`
([`src/services/registry/nics.rs:46-63`](../../src/services/registry/nics.rs#L46-L63 "Wired")). It then reads the MAC with the NIC op
`OP_MAC_ADDRESS` ([`userland/capsule_net_l2/src/setup/mod.rs:49-55`](src/setup/mod.rs#L49-L55 "run")). A failure yields 64 times and retries,
with no limit ([`userland/capsule_net_l2/src/main.rs:48-57`](src/main.rs#L48-L57 "wait_for_setup")). The card is fixed for the life of the process:
no second NIC and no failover. All state is in memory
([`userland/capsule_net_l2/src/state.rs:29-46`](src/state.rs#L29-L46 "State")); the IPv4 address starts as 0.0.0.0.

## Wire

One 20-byte little-endian header carries magic `NL2\0`, version 1, op,
errno, 2 reserved bytes, request id and payload length
([`userland/capsule_net_l2/src/protocol/header.rs:31-34`](src/protocol/header.rs#L31-L34 "MAGIC"), [`userland/capsule_net_l2/src/protocol/encode.rs:22-40`](src/protocol/encode.rs#L22-L40 "write_header")). Buffers are
20 bytes plus `IPC_PAYLOAD_MAX`, a 1514-byte frame plus 64 bytes
([`userland/capsule_net_l2/src/protocol/limits.rs:22-25`](src/protocol/limits.rs#L22-L25 "IPC_PAYLOAD_MAX"), [`userland/capsule_net_l2/src/server/runner.rs:35-38`](src/server/runner.rs#L35-L38 "rx_len")). A frame that fails
header decode is answered under the op and request id it names, or zeros
([`userland/capsule_net_l2/src/protocol/decode.rs:23-56`](src/protocol/decode.rs#L23-L56 "refused")); an unknown op gets `E_BAD_OP`
([`userland/capsule_net_l2/src/server/runner.rs:71-73`](src/server/runner.rs#L71-L73 "E_BAD_OP")). Error codes 0 to 9 are in
[`userland/capsule_net_l2/src/protocol/errno.rs:20-29`](src/protocol/errno.rs#L20-L29 "E_OK").

| Op | Gate | Body | Reply |
|---|---|---|---|
| 1 `OP_HEALTHCHECK` | none | none | `E_OK` ([`userland/capsule_net_l2/src/server/handlers/health.rs:22-24`](src/server/handlers/health.rs#L22-L24 "handle")) |
| 2 `OP_GET_MAC` | none | none | 6-byte MAC ([`userland/capsule_net_l2/src/server/handlers/get_mac.rs:23-27`](src/server/handlers/get_mac.rs#L23-L27 "handle")) |
| 3 `OP_GET_LINK` | none | none | 1 byte, always 1 once a NIC was found; `E_NO_LINK` before ([`userland/capsule_net_l2/src/server/handlers/get_link.rs:24-31`](src/server/handlers/get_link.rs#L24-L31 "handle")) |
| 4 `OP_SEND_FRAME` | `net.ip` or `net.dhcp.client` | whole ethernet frame | status; a NIC refusal is `E_TX_BUSY` ([`userland/capsule_net_l2/src/server/handlers/send_frame.rs:27-49`](src/server/handlers/send_frame.rs#L27-L49 "handle")) |
| 5 `OP_POLL_FRAME` | `net.ip` or `net.dhcp.client` | none | one frame, `E_RX_EMPTY`, or `E_NO_LINK` on any NIC fault ([`userland/capsule_net_l2/src/server/handlers/poll_frame.rs:31-60`](src/server/handlers/poll_frame.rs#L31-L60 "handle")) |
| 6 `OP_ARP_RESOLVE` | none | 4-byte IPv4 | 6-byte MAC from the cache, else `E_NO_NEIGHBOUR` after a broadcast request ([`userland/capsule_net_l2/src/server/handlers/arp_resolve.rs:32-54`](src/server/handlers/arp_resolve.rs#L32-L54 "handle")) |
| 7 `OP_SET_IP` | `net.dhcp.client` | 4-byte IPv4 | status ([`userland/capsule_net_l2/src/server/handlers/set_ip.rs:28-41`](src/server/handlers/set_ip.rs#L28-L41 "handle")) |
| 8 `OP_LIST_SENT` | `app.settings`, `.1` or `.2` | 4-byte start index | one ledger page ([`userland/capsule_net_l2/src/server/handlers/list_sent.rs:27-40`](src/server/handlers/list_sent.rs#L27-L40 "READERS")) |

## NIC protocol

Requests to the card use the `NNET` header, version 1, with ops 3 (MAC),
4 (transmit) and 5 (receive) ([`userland/capsule_net_l2/src/nic_client/wire.rs:24-30`](src/nic_client/wire.rs#L24-L30 "NIC_MAGIC")). A transmit reply carries
a signed 4-byte status, negative meaning refused
([`userland/capsule_net_l2/src/nic_client/tx.rs:39-76`](src/nic_client/tx.rs#L39-L76 "send_frame")). A receive reply carries a status (non-zero
means empty), a 4-byte length and up to 1514 bytes of frame; a length past the
reply is refused as a bad response
([`userland/capsule_net_l2/src/nic_client/rx/constants.rs:22-24`](src/nic_client/rx/constants.rs#L22-L24 "MAX_FRAME"), [`userland/capsule_net_l2/src/nic_client/rx/parse_payload.rs:26-54`](src/nic_client/rx/parse_payload.rs#L26-L54 "parse_payload")).

## ARP

Every polled frame is shown to the ARP code before it goes up; non-ARP frames
pass untouched ([`userland/capsule_net_l2/src/ingress.rs:29-50`](src/ingress.rs#L29-L50 "observe")). Only requests and replies from a unicast,
non-zero MAC are read ([`userland/capsule_net_l2/src/arp/handle.rs:52-54`](src/arp/handle.rs#L52-L54 "is_station")). A sender address in 0/8, 127/8,
224 and up, or equal to the local address is not learned
([`userland/capsule_net_l2/src/arp/sender.rs:31-33`](src/arp/sender.rs#L31-L33 "is_neighbour_ip")). A new neighbour is learned only when solicited: its
address is pending from a resolve, or it asked for the local address; a known
neighbour is refreshed only with the same MAC, and a different MAC is rejected
([`userland/capsule_net_l2/src/arp/cache/learn.rs:27-34`](src/arp/cache/learn.rs#L27-L34 "decide")). A request for the local address is answered when that
address is set ([`userland/capsule_net_l2/src/arp/handle.rs:66-80`](src/arp/handle.rs#L66-L80 "OPER_REPLY")).

The cache holds 64 entries and up to 8 pending targets in a ring ([`userland/capsule_net_l2/src/arp/cache/constants.rs:19-20`](src/arp/cache/constants.rs#L19-L20 "ENTRY_CAP")). Entries do not age out; a full cache evicts the
entry written longest ago ([`userland/capsule_net_l2/src/arp/cache/insert.rs:25-45`](src/arp/cache/insert.rs#L25-L45 "evict_oldest")).

## Sent ledger

Each frame handed to the NIC is noted before transmit with its sender
(`net.ip`, `net.dhcp.client` or net.l2 itself), destination, size and uptime
([`userland/capsule_net_l2/src/nic_client/tx.rs:40`](src/nic_client/tx.rs#L40 "note"), [`userland/capsule_net_l2/src/sent/record.rs:29-33`](src/sent/record.rs#L29-L33 "note")). The shared `nonos_sent_ledger` holds 64
destinations and drops the oldest past that, counting drops
([`userland/sent_ledger/src/ledger.rs:26`](../sent_ledger/src/ledger.rs#L26 "CAP")); a page is a 12-byte head and up to 32 records of
40 bytes ([`userland/sent_ledger/src/wire.rs:28-31`](../sent_ledger/src/wire.rs#L28-L31 "RECORD")).

## Images

It is built into the `microkernel-net-l2`, `microkernel-net-ip`,
`microkernel-net-udp`, `microkernel-net-dhcp` and `microkernel-net-ntp`
profiles and the `microkernel-input-e2e-ps2` and `microkernel-input-e2e-xhci`
test images ([`Cargo.toml:1098`](../../Cargo.toml#L1098 "microkernel-net-l2"), [`Cargo.toml:375`](../../Cargo.toml#L375 "nonos-capsule-net-l2"), [`Cargo.toml:375`](../../Cargo.toml#L375 "nonos-capsule-net-l2")). The desktop image does not carry
it: there `net.core` holds the whole stack in one capsule ([`Cargo.toml:398`](../../Cargo.toml#L398 "nonos-capsule-net-core")).

## Explicit non-goals today

No IP, routing, TCP, UDP, DHCP or DNS (those are the capsules above it), no
Wi-Fi (only wired cards are candidates), no second NIC and no failover during
a boot, no socket policy and no hardware access of its own.

## Tests

`l2_proofs` includes `src/protocol/` and the reply path by `#[path]` and
checks that any request bytes are either accepted or answered with a refusal
([`userland/l2_proofs/src/lib.rs:24`](../l2_proofs/src/lib.rs#L24 "path")). `net_proofs` includes the ARP cache, handler and sender rules
and the ethernet frame code ([`userland/net_proofs/src/arp/mod.rs:9-17`](../net_proofs/src/arp/mod.rs#L9-L17 "path"), [`userland/net_proofs/src/ethernet.rs:5-8`](../net_proofs/src/ethernet.rs#L5-L8 "path")).

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist, verification and figures](docs/release.md)
