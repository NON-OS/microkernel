# capsule_net_ip

## Role

`capsule_net_ip` is the IPv4 layer of the split network stack. It owns the
interface address and the route table, builds outbound IPv4 packets and hands
them to `net.l2`, and checks inbound packets before passing them up to
`net.udp` and `net.tcp`. It answers ICMP echo requests itself and holds no
hardware authority: the NIC-side authority lives one layer down at `net.l2`.

```text
net.udp / net.tcp / net.dhcp.client --(20-byte "NIP4" envelope over MkIpc)-->
net.ip -- IPv4 parse/build + route table + ICMP echo --> net.l2 ("NL2" envelope)
```

## Endpoint and authority

| Item | Value |
|---|---|
| Service endpoint | `service:4402:net.ip` ([`userland/capsule_net_ip/Capsule.mk:14`](Capsule.mk#L14 "CAPSULE_SERVICE_ENDPOINT")) |
| Reply endpoint | `reply:4403:endpoint.net.ip.reply` ([`userland/capsule_net_ip/Capsule.mk:15`](Capsule.mk#L15 "CAPSULE_REPLY_ENDPOINT")) |
| Capabilities | `0x0001c`, IPC, Memory and Network ([`userland/capsule_net_ip/Capsule.mk:17`](Capsule.mk#L17 "CAPSULE_REQUIRED_CAPS"), [`src/userspace/capsule_net_ip/spawn.rs:54-56`](../../src/userspace/capsule_net_ip/spawn.rs#L54-L56 "Capability")) |
| IPC peers | `app.browser`, `app.terminal`, `net.dhcp.client`, `net.dns`, `net.l2`, `net.sockets`, `net.tcp`, `net.udp`, `power`, `tool.tokei`, `vfs_pool` ([`userland/capsule_net_ip/Capsule.mk:20`](Capsule.mk#L20 "CAPSULE_IPC_PEERS")) |

The kernel spawns it from a verified spec under the name `NET-IP`
([`src/userspace/init/spawn_plan/network/spawn_ip.rs:21-24`](../../src/userspace/init/spawn_plan/network/spawn_ip.rs#L21-L24 "spawn_ip")). Per-op gates name the
caller by the process that owns a service name ([`userland/capsule_net_ip/src/server/authz.rs:34-36`](src/server/authz.rs#L34-L36 "authorized")):
`OP_SET_CONFIG` takes only the owner of `net.dhcp.client`, the route ops only
the owner of `net.admin`, and a send or poll for TCP or UDP only the owner of `net.tcp` or `net.udp`
([`userland/capsule_net_ip/src/server/carry.rs:33-41`](src/server/carry.rs#L33-L41 "may_carry")).

## Lifecycle

`_start` initialises the heap and exits with status 1 if that fails, then
waits for setup and enters the server loop ([`userland/capsule_net_ip/src/main.rs:42-48`](src/main.rs#L42-L48 "_start")). Setup looks up `net.l2`, stores its port and reads the MAC with `OP_GET_MAC`
([`userland/capsule_net_ip/src/setup.rs:35-52`](src/setup.rs#L35-L52 "run")); on failure it yields 64 times and tries again, with no limit
([`userland/capsule_net_ip/src/main.rs:50-59`](src/main.rs#L50-L59 "wait_for_setup")).
All state is in memory and starts empty: no address, prefix 0, MTU 1500 bytes, IP identification starting at 1
([`userland/capsule_net_ip/src/state/iface.rs:35-46`](src/state/iface.rs#L35-L46 "InterfaceConfig")). Nothing persists across a restart.

## Wire

Requests and replies share one 20-byte little-endian header: magic `NIP4`
([`userland/capsule_net_ip/src/protocol/header.rs:23`](src/protocol/header.rs#L23 "MAGIC")), version 1, op, errno, 2 reserved bytes, request id and payload length
([`userland/capsule_net_ip/src/server/respond.rs:37-43`](src/server/respond.rs#L37-L43 "copy_from_slice")). Each buffer is 20 bytes plus `IPC_PAYLOAD_MAX`, 1564 bytes (MTU 1500 plus 64)
([`userland/capsule_net_ip/src/protocol/limits.rs:22-23`](src/protocol/limits.rs#L22-L23 "IPC_PAYLOAD_MAX"), [`userland/capsule_net_ip/src/server/runner.rs:36-39`](src/server/runner.rs#L36-L39 "rx_len")).
A short frame, bad magic, a version other than 1 or a payload length past
the frame is answered with `E_BAD_LEN`, `E_BAD_MAGIC` or `E_BAD_VERSION`
([`userland/capsule_net_ip/src/server/parse_req.rs:30-48`](src/server/parse_req.rs#L30-L48 "parse")); an unknown op gets `E_BAD_OP`
([`userland/capsule_net_ip/src/server/runner.rs:63-65`](src/server/runner.rs#L63-L65 "E_BAD_OP")).

| Op | Gate | Request body | Reply |
|---|---|---|---|
| 1 `OP_HEALTHCHECK` | none | none | `E_OK` ([`userland/capsule_net_ip/src/server/handlers/health.rs:23-25`](src/server/handlers/health.rs#L23-L25 "handle")) |
| 2 `OP_GET_CONFIG` | none | none | 17 bytes: MAC, address, prefix, gateway, MTU ([`userland/capsule_net_ip/src/server/handlers/get_config.rs:27-46`](src/server/handlers/get_config.rs#L27-L46 "PAYLOAD_LEN")) |
| 3 `OP_SET_CONFIG` | `net.dhcp.client` | 9 bytes: address, prefix, gateway; a non-zero gateway also installs a default route ([`userland/capsule_net_ip/src/server/handlers/set_config.rs:31-52`](src/server/handlers/set_config.rs#L31-L52 "handle")) | status |
| 4 `OP_SEND_PACKET` | per protocol | destination (4), protocol (1), payload ([`userland/capsule_net_ip/src/server/handlers/send_packet.rs:29-50`](src/server/handlers/send_packet.rs#L29-L50 "handle")) | status |
| 5 `OP_POLL_PACKET` | per protocol | empty or 1 protocol byte; longer is `E_BAD_PACKET` ([`userland/capsule_net_ip/src/server/handlers/poll_packet/select.rs:23-29`](src/server/handlers/poll_packet/select.rs#L23-L29 "wanted_protocol")) | source, destination, protocol, payload ([`userland/capsule_net_ip/src/server/handlers/poll_packet/deliver.rs:27-42`](src/server/handlers/poll_packet/deliver.rs#L27-L42 "send")) |
| 6 `OP_ROUTE_ADD` | `net.admin` | 9 bytes: network, prefix, gateway (0.0.0.0 means on-link) ([`userland/capsule_net_ip/src/server/handlers/route_add.rs:29-47`](src/server/handlers/route_add.rs#L29-L47 "handle")) | status, `E_TABLE_FULL` when full |
| 7 `OP_ROUTE_CLEAR` | `net.admin` | none | status ([`userland/capsule_net_ip/src/server/handlers/route_clear.rs:25-32`](src/server/handlers/route_clear.rs#L25-L32 "handle")) |
 Error codes 0 to 12 are listed in
[`userland/capsule_net_ip/src/protocol/errno.rs:22-34`](src/protocol/errno.rs#L22-L34 "E_OK"). A poll that names
no protocol fails the carry check and is refused with `E_PERM`
([`userland/capsule_net_ip/src/server/carry.rs:40`](src/server/carry.rs#L40 "false")).

## Outbound path

A send needs a configured address and a `net.l2` port, else `E_NO_CONFIG`
([`userland/capsule_net_ip/src/egress/send.rs:29-50`](src/egress/send.rs#L29-L50 "configured_ip")). The route table holds 16 entries
([`userland/capsule_net_ip/src/route/table.rs:26`](src/route/table.rs#L26 "TABLE_CAP")); lookup takes the longest covering prefix, and of the prefix-0 routes the first installed
([`userland/capsule_net_ip/src/route/table.rs:56-71`](src/route/table.rs#L56-L71 "lookup")). No route is `E_NO_ROUTE`. The next hop is
resolved with `OP_ARP_RESOLVE` at `net.l2`; L2 errno 6 maps to
`E_NO_NEIGHBOUR` ([`userland/capsule_net_ip/src/l2_client/arp.rs:38-68`](src/l2_client/arp.rs#L38-L68 "resolve")). The frame gets a 20-byte header
with Don't Fragment set, TTL 64 and a fresh identification
([`userland/capsule_net_ip/src/ipv4/build.rs:43-70`](src/ipv4/build.rs#L43-L70 "build"), [`userland/capsule_net_ip/src/ipv4/header.rs:24`](src/ipv4/header.rs#L24 "DEFAULT_TTL")), and goes out with
`OP_SEND_FRAME`; any L2 or build failure is `E_L2_FAULT`
([`userland/capsule_net_ip/src/server/handlers/send_packet.rs:53-56`](src/server/handlers/send_packet.rs#L53-L56 "E_L2_FAULT")).

## Inbound path

A poll first takes a queued packet of the wanted protocol, else polls
`net.l2` up to 8 times (`POLL_BUDGET`) before answering `E_RX_EMPTY`
([`userland/capsule_net_ip/src/server/handlers/poll_packet/poll.rs:30-60`](src/server/handlers/poll_packet/poll.rs#L30-L60 "POLL_BUDGET")). Each frame of up to 1514 bytes
([`userland/capsule_net_ip/src/l2_client/rx.rs:29`](src/l2_client/rx.rs#L29 "MAX_FRAME")) must be IPv4 by ethertype, parse, come from a
source that is not 0/8, 127/8, 224 and up, or the local address, and be for the local address or broadcast
([`userland/capsule_net_ip/src/ingress.rs:47-75`](src/ingress.rs#L47-L75 "from_frame"), [`userland/capsule_net_ip/src/ipv4/addr.rs:34-36`](src/ipv4/addr.rs#L34-L36 "source_ok")).
Parsing checks version, IHL, total length and header checksum and drops any
fragment ([`userland/capsule_net_ip/src/ipv4/parse.rs:38-71`](src/ipv4/parse.rs#L38-L71 "parse")). A frame that fails is dropped and the poll goes
on ([`userland/capsule_net_ip/src/server/handlers/poll_packet/route.rs:47-51`](src/server/handlers/poll_packet/route.rs#L47-L51 "KeepPolling")). An echo request with a valid
checksum to a unicast address is answered in place and never queued; one to broadcast is not answered
([`userland/capsule_net_ip/src/icmp/responder.rs:37-55`](src/icmp/responder.rs#L37-L55 "try_reply")). The receive queue holds 64 packets and
refuses more ([`userland/capsule_net_ip/src/state/rx_queue.rs:25-36`](src/state/rx_queue.rs#L25-L36 "RX_DEPTH")).

## Images

It is built into the `microkernel-net-ip`, `microkernel-net-udp`,
`microkernel-net-dhcp` and `microkernel-net-ntp` profiles and the
`microkernel-input-e2e-ps2` and `microkernel-input-e2e-xhci` test images
([`Cargo.toml:1112-1118`](../../Cargo.toml#L1112-L1118 "microkernel-net-ip"), [`Cargo.toml:376`](../../Cargo.toml#L376 "nonos-capsule-net-ip")). The desktop image does not carry
it: there `net.core` registers the `net.ip` name itself and answers ICMP only
([`userland/capsule_net_core/src/register.rs:26`](../capsule_net_core/src/register.rs#L26 "NET_IP")).

## Explicit non-goals today

No IPv6, no fragmentation or reassembly, no forwarding between interfaces, no
socket layer (`net.udp` and `net.tcp` sit above), no dynamic routing (the
table changes only through `OP_SET_CONFIG` and the route ops) and no hardware access of its own.

## Verification

`ip_proofs` includes the capsule source by `#[path]`
([`userland/ip_proofs/src/lib.rs:27-48`](../ip_proofs/src/lib.rs#L27-L48 "path")) and plays `net.l2` on the host: echo
handling, dropped sources, malformed and random frames, route selection and
header refusals; see [the network stack](../../docs/using/wifi-and-networking.md). `net_proofs` includes the IPv4 parse and build files
([`userland/net_proofs/src/ipv4.rs:7-21`](../net_proofs/src/ipv4.rs#L7-L21 "path")) and runs them against adversarial input.

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state, rules and release](docs/runtime.md)
