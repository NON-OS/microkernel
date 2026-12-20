# capsule_net_udp

## Role

`capsule_net_udp` is the UDP layer of the split network stack, the handle
`net.udp`. it sits above `net.ip`, gives each client the ports it binds, builds
and checks UDP headers, and queues inbound datagrams per port. `net.dns` and
`net.ntp.client` use it, and `net.sockets` uses it for datagram sockets. the
kernel holds no UDP state.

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

the desktop image does not carry it: there `net.core` registers the `net.udp`
name itself. it is built into the `microkernel-net-udp` through
`microkernel-net-ntp` profiles and the `microkernel-input-e2e-ps2` test image.
the capsule catalog is
[docs/using/apps.md](../../docs/using/apps.md).

## Parts

- [The microkernel and interface contracts, and authority](docs/contracts.md)
- [Privacy and persistence, the runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [The wire format, state ownership, operating rules and the release](docs/release.md)

## Explicit non-goals today

- no retries, ordering or delivery guarantees: that is UDP.
- no broadcast or multicast group membership.
- no IPv6.
- it holds no network route: a caller that follows the person network choice
  decides before it sends here.

## Verification

`Capsule.mk` carries the mask and endpoints. the 20 byte header is fixed by
`src/protocol/header.rs`, the ops by `src/protocol/ops.rs`, the limits by
`src/protocol/limits.rs`, and the bind table bounds by `src/state/table.rs`.
`udp_proofs` and `net_proofs` check the behavior end to end.
