# capsule_net_dhcp: wire, state, rules and release

This page gives the wire format, the state the capsule owns, its operating rules, and its release target, evidence and checklist.

## Wire format

on its own endpoint, the 20-byte v1 envelope: `u32` magic (`0x4E444843`), `u16`
version (1), `u16` op, `u16` flags (errno on a response), `u16` reserved, `u32`
request_id, `u32` payload_len, then the lease payload. on the link it builds and
reads standard DHCPv4 over UDP over IPv4 over ethernet (`userland/capsule_net_dhcp/src/dhcp`, `userland/capsule_net_dhcp/src/frame`)
and moves those frames through `net.l2` "NL2\0" envelope with `MkIpcCall`.

## State ownership

the capsule owns the resolved `net.l2` and `net.ip` ports, the current lease and
the active transaction id (`userland/capsule_net_dhcp/src/state`). all of it lives in memory for the life
of the process. there is no on-disk or shared state.

## Operating rules

- one interface, the one `net.l2` bound.
- the transaction id comes from `CryptoRandom`, never a counter, so replies are matched
  to the request that drew it.
- only Settings may force a re-acquire, renew or release; everyone else may read
  status.
- it frames the whole bootp exchange itself and does not depend on `net.ip`
  being configured.

## Release target

0.9.2.

## Release evidence

`userland/dhcp_proofs` runs the request header decode and the reply a refused
frame gets. `userland/net_proofs` runs the DHCP parser, the frame checks and
`may_change_lease`. the `microkernel-net-dhcp` and `microkernel-net-ntp`
profiles and the `microkernel-input-e2e-ps2` image boot the capsule against a
real `net.l2` and `net.ip`.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0003c`, optional Debug `0x100`,
      kernel mirror requests the same four caps and `serial_debug_cap()`.
- [ ] a boot over QEMU user net shows
      `[DHCP] lease 10.0.2.15/24 gw 10.0.2.2 from 10.0.2.2`.
- [ ] the five ops answer, and authz refuses request, renew and release to any
      sender but Settings.
- [ ] the transaction id is drawn from `CryptoRandom` and replies are matched to it.
- [ ] frame intake applies the IPv4 and UDP checks before accepting a reply.
- [ ] `dhcp_proofs` and `net_proofs` pass.
