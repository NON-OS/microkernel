# capsule_net_udp

## Role

`capsule_net_udp` is the UDP layer of the split network stack, the handle `net.udp`
([Capsule.mk](Capsule.mk#L6 "CAPSULE_HANDLE")). It sits above `net.ip`
([`mod.rs:17`](src/ip_client/mod.rs#L17 "net")), gives each client the ports it binds
([`bind.rs:17-18`](src/server/handlers/bind.rs#L17-L18 "BIND")), builds and checks UDP headers,
and queues inbound datagrams per port ([`bind.rs:17`](src/state/bind.rs#L17 "BindEntry")).
`net.dns` and `net.ntp.client` use it ([`state.rs:17`](../capsule_net_dns/src/state.rs#L17 "net"),
[`state.rs:17`](../capsule_net_ntp/src/state.rs#L17 "net")), and `net.sockets` uses it for
datagram sockets ([`userland/capsule_net_sockets/src/state.rs:106`](../capsule_net_sockets/src/state.rs#L106 "lookup")). The kernel
holds no UDP state.

```text
net.dns / net.ntp.client / net.sockets
    |
    | NUDP requests over IPC (MkIpcRecvFrom -> MkIpcReply)
    v
net.udp -- UDP build/parse + per-port rx ring --> net.ip (MkIpcCall)
    |
    v
net.ip -> net.l2 -> NIC driver
```

The desktop image does not carry it: there `net.core` registers the `net.udp` name itself
([`register.rs:23`](../capsule_net_core/src/register.rs#L23 "NET_UDP")). It is built into the
`microkernel-net-udp`, `microkernel-net-dhcp` and `microkernel-net-ntp` profiles and the
`microkernel-input-e2e-ps2` and `microkernel-input-e2e-xhci` test images
([`Cargo.toml:1111`](../../Cargo.toml#L1111 "nonos"), [`Cargo.toml:1121`](../../Cargo.toml#L1121 "nonos"),
[`Cargo.toml:1132`](../../Cargo.toml#L1132 "nonos"), [`Cargo.toml:1461`](../../Cargo.toml#L1461 "nonos"),
[`Cargo.toml:1491`](../../Cargo.toml#L1491 "nonos")). The capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md).

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [Privacy and persistence, the runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

- No retries, ordering or delivery guarantees: that is UDP.
- No broadcast or multicast group membership.
- No IPv6: it reads an IPv4 address from `net.ip`
  ([`config.rs:17-18`](src/ip_client/config.rs#L17-L18 "read_ipv4")).
- it holds no network route: a caller that follows the person network choice
  decides before it sends here.

## Verification

`Capsule.mk` carries the mask and endpoints ([Capsule.mk](Capsule.mk#L12-L14 "CAPSULE_SERVICE_ENDPOINT")).
The 20 byte header is fixed by `src/protocol/header.rs`
([`header.rs:19`](src/protocol/header.rs#L19 "MAGIC"),
[`parse_req.rs:17`](src/server/parse_req.rs#L17 "parse")), the ops by `src/protocol/ops.rs`
([`ops.rs:19-23`](src/protocol/ops.rs#L19-L23 "OP_HEALTHCHECK")), the limits by
`src/protocol/limits.rs` ([`limits.rs:20-25`](src/protocol/limits.rs#L20-L25 "UDP_PAYLOAD_MAX")),
and the bind table bounds by `src/state/table.rs`
([`table.rs:24-27`](src/state/table.rs#L24-L27 "MAX_BINDS")). `udp_proofs` and `net_proofs` mount
its protocol and UDP code ([`lib.rs:23`](../udp_proofs/src/lib.rs#L23 "path"),
[`lib.rs:45`](../net_proofs/src/lib.rs#L45 "path")).
