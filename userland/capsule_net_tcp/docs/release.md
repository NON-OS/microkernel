# capsule_net_tcp: wire, state, operating rules and release

This page covers the frames the capsule carries, the state it owns, the
rules it runs by, its release target, evidence and checklist, what it does
not do, and how it is verified.

## Wire format

the 20 byte little-endian request/reply header, from `userland/capsule_net_tcp/src/protocol/header.rs`,
is the one the stack shares:

```text
offset  size  field
0       4     magic = 0x4E544350 ("NTCP")
4       2     version = 1
6       2     op
8       2     errno (reply only; zero in a request)
10      2     reserved
12      4     request_id
16      4     payload_len
20      ...   payload
```

on the wire to `net.ip` the segments are RFC 9293 TCP: the ISS is `iss_for`,
SipHash-2-4 over the four tuple under a key from `crypto_random`, added to the
clock. `peer_mss` reads the MSS option of the peer and `send_mss` never sends a
larger segment, 536 bytes when the SYN named none. window scaling (RFC 7323) is
offered on every SYN with a shift of 0, answered on a SYN-ACK only when the SYN
offered it, and once both did `peer_wscale` shift is applied to every later
window the peer sends (`SendVars::window_of`). SACK and timestamps are not
negotiated.

## State ownership

the connection table (`src/state/table/`) holds every TCB, keyed by four tuple,
owned by the pid that opened it. the kernel owns none of it. a listener holds at
most `HALF_OPEN_MAX` (8) connections a SYN opened and the peer has not finished,
the oldest giving way to a new SYN, each ending `HALF_OPEN_MS` (30 s) after its
SYN. TIME-WAIT entries count against no owner. an owner holds at most
`MAX_CONN_PER_PID`, 32, connections. the reassembly buffer holds
`REASM_MAX_SEGS`, 32, segments and drains in sequence order across the 2^32
wrap.

## Operating rules

- scope every connection to the project pid; a connection answers only its owner.
- hold a listener to `HALF_OPEN_MAX` half-open connections so a forged SYN
  cannot hold a place past its listener few (`userland/capsule_net_tcp/src/state/table/half_open.rs`).
- end a FIN-WAIT-2 entry `FIN_WAIT_2_MS` (60 s) after the FIN of net.tcp was acknowledged
  if the peer never sends its own (`userland/capsule_net_tcp/src/state/table/linger.rs`).
- reset and free the connections of an owner that ended without closing them,
  looked for every two seconds while the stack is busy
  (`userland/capsule_net_tcp/src/state/table/orphans.rs`, `userland/capsule_net_tcp/src/server/orphans.rs`); TIME-WAIT ends by
  itself.
- follow RFC 6298 for retransmission, RTO between 200 ms and 60 s, `MAX_RETX`,
  8, tries; Reno from `INIT_CWND` of three segments.
- answer unknown ops with `E_BAD_OP`.

## Release target

0.9.2.

## Release evidence

`userland/tcp_proofs` drives the real request handlers against a peer played on
the host. `userland/net_proofs` runs the segment parser and the reassembly
buffer.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0003c`.
- [ ] the server answers unknown ops with `E_BAD_OP` (`userland/capsule_net_tcp/src/server/runner.rs`).
- [ ] `tcp_proofs` and `net_proofs` pass.
- [ ] the kernel mirror `src/userspace/capsule_net_tcp` requests the same mask.

## Explicit non-goals today

- `OP_CONNECT` blocks the whole server, for up to eight seconds, while the
  handshake runs.
- no SACK or timestamps; the windows of this end are never scaled (shift 0).
- no TLS, DNS or socket handles: those belong to the callers and `net.sockets`.
- no fault injection in this capsule; the `tcp-chaos` feature of `net.ip` is the
  only one, and nothing here drops segments on purpose.

## Verification

`Capsule.mk` carries the mask and endpoints. the 20 byte header is fixed by
`userland/capsule_net_tcp/src/protocol/header.rs`, the ops by `userland/capsule_net_tcp/src/protocol/ops.rs`. the ISS, MSS and
timer rules are in `src/tcp/` and `src/state/`, the table bounds in
`src/state/table/`. `tcp_proofs` and `net_proofs` check the behavior end to end.
