# capsule_net_dns: wire, state, operating rules and release

This page covers the frames the capsule carries, the state it owns, the
rules it runs by, its release target, evidence and checklist, what it does
not do, and how it is verified.

## Wire format

on its own endpoint, the 20-byte v1 envelope: `u32` magic (`0x4E444E53`), `u16`
version (1), `u16` op, `u16` flags (errno on a response), `u16` reserved, `u32`
request_id, `u32` payload_len, then the name in the request and the address in
the reply. on the link it builds and parses standard DNS messages (`src/dns`)
and carries them over `net.udp` socket envelope with `MkIpcCall`.

## State ownership

the capsule owns the resolved `net.udp` port, the current upstream resolver
address and port, and the A-record cache (`userland/capsule_net_dns/src/state.rs`, `src/dns/cache`). all
of it lives in memory for the life of the process. there is no on-disk or shared
state.

## Operating rules

- one upstream at a time, and it cannot be changed while nothing holds
  `net.admin`.
- the query id and source port come from `CryptoRandom`, so an off-path packet cannot
  be mistaken for the answer.
- only A records are cached; AAAA is resolved each time.
- the resolver does its own timing with `MkTimeMillis`; it never blocks the
  server loop past its deadline.

## Release target

0.9.2.

## Release evidence

`userland/dns_proofs` drives the real resolve handlers against an upstream
played on the host. `userland/net_proofs` runs the response parser, the name
reader and the answer selection. the `microkernel-input-e2e-ps2` image boots the
capsule against a real `net.udp`.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0003c`, kernel mirror requests the
      same four caps.
- [ ] the five ops answer, and authz refuses flush and set-upstream to everyone.
- [ ] the query id and source port are drawn from `CryptoRandom` and the answer is
      matched on source address, port, id and question.
- [ ] CNAME chains cap at `MAX_CHAIN` and the cache TTL never exceeds one day.
- [ ] `dns_proofs` and `net_proofs` pass.

## Explicit non-goals today

- no DNS over TLS or HTTPS, no DNSSEC.
- one upstream at a time, not changeable while nothing holds `net.admin`.
- no reverse lookups and no record types beyond A and AAAA.

## Verification

the magic, version and header layout are fixed in `src/protocol`; the op set in
`userland/capsule_net_dns/src/protocol/ops.rs`; the cap mask in `Capsule.mk` and
`src/userspace/capsule_net_dns/spawn.rs`. the `MkIpc*` calls are the only kernel
IPC surface the capsule touches (`mk_ipc_recv_from`, `mk_ipc_reply`,
`mk_ipc_call`, `mk_service_lookup`), alongside `mk_time_millis`, `mk_yield` and
`mk_exit`, and the query id comes from `CryptoRandom`. `dns_proofs` and `net_proofs`
check the behavior end to end. see
[the network stack](../../../docs/using/wifi-and-networking.md).
