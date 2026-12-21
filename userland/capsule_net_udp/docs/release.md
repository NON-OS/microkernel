# capsule_net_udp: wire, state, rules and release

This page gives the wire format, the state the capsule owns, its operating rules, and its release target, evidence and checklist.

## Wire format

The 20-byte little-endian request and reply header ([`header.rs:19`](../src/protocol/header.rs#L19 "MAGIC"),
[`respond.rs:17-18`](../src/server/respond.rs#L17-L18 "write_header")):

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

A payload is at most `UDP_PAYLOAD_MAX`, 1472 bytes; the IPC body cap is
`IPC_PAYLOAD_MAX`, 1536 ([`limits.rs:20-25`](../src/protocol/limits.rs#L20-L25 "UDP_PAYLOAD_MAX")). The `net.ip` leg carries the destination,
protocol 17 and the UDP segment ([`send.rs:17-18`](../src/ip_client/send.rs#L17-L18 "send_segment")).

## State ownership

The bind table holds each port owner pid and its receive ring ([`table.rs:17-18`](../src/state/table.rs#L17-L18 "BindTable")). A port has one
owner; the table holds `MAX_BINDS`, 64, with at most `BINDS_PER_PID`, 32, per client ([`table.rs:24-27`](../src/state/table.rs#L24-L27 "MAX_BINDS")).
Each port queues up to `RX_RING_DEPTH`, 32, datagrams ([`bind.rs:23`](../src/state/bind.rs#L23 "RX_RING_DEPTH")).

## Operating rules

- One owner per port; `OP_SEND` and `OP_RECV` act on a port the caller holds
  ([`send.rs:17`](../src/server/handlers/send.rs#L17 "SEND"), [`handle.rs:17`](../src/server/handlers/recv/handle.rs#L17 "RECV")).
- Hold one client to `BINDS_PER_PID`, 32, half the table ([`table.rs:27`](../src/state/table.rs#L27 "BINDS_PER_PID")).
- Free the ports of a client that ended without unbinding them, looked for when
  a bind is refused (`take_dead`, [`bind.rs:17-18`](../src/server/handlers/bind.rs#L17-L18 "BIND")).
- `OP_RECV` serves from the ring of the port and otherwise pulls one segment from
  `net.ip`, filing it under its destination port ([`handle.rs:17-18`](../src/server/handlers/recv/handle.rs#L17-L18 "RECV"),
  [`drain.rs:17-18`](../src/server/handlers/recv/drain.rs#L17-L18 "drain_one")).
- Answer unknown ops with `E_BAD_OP` ([`runner.rs:61`](../src/server/runner.rs#L61 "E_BAD_OP")).

## Release target

UDP for the stack, served on `net.udp` over `net.ip` ([Capsule.mk](../Capsule.mk#L1-L3 "net_udp")).

## Release evidence

`userland/udp_proofs` runs the request header decode and the reply a refused
frame gets ([`lib.rs:17-19`](../../udp_proofs/src/lib.rs#L17-L19 "net")). `userland/net_proofs` runs the UDP builder and parser
([`udp_tests.rs:17`](../../net_proofs/src/udp_tests.rs#L17 "net")) and the bind table, its per-client share and the freeing of the ports of
ended clients ([`udp_bind_tests.rs:17-18`](../../net_proofs/src/udp_bind_tests.rs#L17-L18 "ports")).

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0001c` ([Capsule.mk](../Capsule.mk#L14 "CAPSULE_REQUIRED_CAPS")).
- [ ] The server answers unknown ops with `E_BAD_OP` ([`runner.rs:61`](../src/server/runner.rs#L61 "E_BAD_OP")).
- [ ] `udp_proofs` and `net_proofs` pass ([Cargo.toml](../../udp_proofs/Cargo.toml#L9 "udp_proofs"), [Cargo.toml](../../net_proofs/Cargo.toml#L8 "net_proofs")).
- [ ] The kernel mirror requests the same mask ([`spawn.rs:55-57`](../../../src/userspace/capsule_net_udp/spawn.rs#L55-L57 "requested_caps")).
