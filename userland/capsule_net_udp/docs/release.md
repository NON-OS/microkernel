# capsule_net_udp: wire, state, rules and release

This page gives the wire format, the state the capsule owns, its operating rules, and its release target, evidence and checklist.

## Wire format

the 20 byte little-endian request/reply header, from `userland/capsule_net_udp/src/protocol/header.rs`:

```text
offset  size  field
0       4     magic = 0x4E554450 ("NUDP")
4       2     version = 1
6       2     op
8       2     errno (reply only; zero in a request)
10      2     reserved
12      4     request_id
16      4     payload_len
20      ...   payload
```

a payload is at most `UDP_PAYLOAD_MAX`, 1472 bytes; the IPC body cap is
`IPC_PAYLOAD_MAX`, 1536. the `net.ip` leg carries the IP four tuple and the UDP
datagram.

## State ownership

the bind table (`userland/capsule_net_udp/src/state/table.rs`) holds each port owner pid and its rx
ring. a port has one owner; `insert` refuses a port already bound and holds
`MAX_BINDS`, 64, with at most `BINDS_PER_PID`, 32, per client. each port queues
up to `RX_RING_DEPTH`, 32, datagrams. the kernel owns none of this.

## Operating rules

- one owner per port; refuse `OP_SEND` and `OP_RECV` from any other caller.
- hold one client to `BINDS_PER_PID`, 32, half the table, so no client can take
  every port on the machine.
- free the ports of a client that ended without unbinding them, looked for when
  a bind is refused (`take_dead`).
- `OP_RECV` serves from the ring of the port and otherwise pulls one segment from
  `net.ip`, filing it under its destination port.
- read `net.ip` only when a caller asks to receive.
- answer unknown ops with `E_BAD_OP`.

## Release target

0.9.2.

## Release evidence

`userland/udp_proofs` runs the request header decode and the reply a refused
frame gets. `userland/net_proofs` runs the UDP parser and the bind table, its
per-client share and the freeing of ended clients' ports.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0001c`.
- [ ] the server answers unknown ops with `E_BAD_OP` (`userland/capsule_net_udp/src/server/runner.rs`).
- [ ] `udp_proofs` and `net_proofs` pass.
- [ ] the kernel mirror `src/userspace/capsule_net_udp` requests the same mask.
