# capsule_net_dhcp: wire, state, rules and release

This page gives the wire format, the state the capsule owns, its operating rules, and its release target, evidence and checklist.

## Wire format

On its own endpoint, the 20-byte v1 envelope: `u32` magic (`0x4E444843`), `u16`
version (1), `u16` op, `u16` flags (errno on a response), `u16` reserved, `u32`
request_id, `u32` payload_len, then the lease payload ([`header.rs:19`](../src/protocol/header.rs#L19 "MAGIC"),
[`errno.rs:19-27`](../src/protocol/errno.rs#L19-L27 "E_OK")). On the link it builds and reads DHCPv4 over UDP over IPv4 over Ethernet
and moves those frames through `net.l2` with `ipc_call` ([`tx.rs:22`](../src/l2_client/tx.rs#L22 "ipc_call"), [Capsule.mk](../Capsule.mk#L1-L3 "net_dhcp")).

## State ownership

The capsule owns the resolved `net.l2` and `net.ip` ports, the MAC, the client state, the current lease and
the active transaction id, all in memory for the life of the process ([`global.rs:17-18`](../src/state/global.rs#L17-L18 "STATE")).

## Operating rules

- One interface, the one `net.l2` bound ([`acquire.rs:40`](../src/dora/acquire.rs#L40 "new_request")).
- The transaction id comes from `random_fill`, never a counter, and replies are matched
  to the request that drew it ([`global.rs:17-18`](../src/state/global.rs#L17-L18 "xid"), [`wait_reply.rs:40-42`](../src/dora/wait_reply.rs#L40-L42 "wait_for")).
- Only Settings may force a re-acquire, renew or release; everyone else may read
  status ([`lease_admin.rs:30`](../src/server/lease_admin.rs#L30 "LEASE_ADMINS")).
- It frames the whole bootp exchange itself and does not depend on `net.ip`
  being configured ([`dhcp_frame_tests.rs:17-18`](../../net_proofs/src/dhcp_frame_tests.rs#L17-L18 "DHCP")).

## Release target

A DHCPv4 lease installed into `net.ip` at boot ([Capsule.mk](../Capsule.mk#L1-L4 "net_dhcp")).

## Release evidence

`userland/dhcp_proofs` runs the request header decode and the reply a refused
frame gets ([`lib.rs:17-20`](../../dhcp_proofs/src/lib.rs#L17-L20 "net")). `userland/net_proofs` runs the DHCP frame checks
([`dhcp_frame_tests.rs:17-18`](../../net_proofs/src/dhcp_frame_tests.rs#L17-L18 "DHCP")) and `may_change_lease` ([`lease_admin_tests.rs:17-18`](../../net_proofs/src/lease_admin_tests.rs#L17-L18 "Settings")). The
`microkernel-net-dhcp`, `microkernel-net-ntp`, `microkernel-input-e2e-ps2` and `microkernel-input-e2e-xhci` feature sets carry the
capsule ([`Cargo.toml:1116-1124`](../../../Cargo.toml#L1116-L1124 "microkernel"), [`Cargo.toml:1127-1135`](../../../Cargo.toml#L1127-L1135 "microkernel"),
[`Cargo.toml:1437-1458`](../../../Cargo.toml#L1437-L1458 "microkernel"), [`Cargo.toml:1475-1497`](../../../Cargo.toml#L1475-L1497 "microkernel")).

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0001c`, optional Debug `0x100`,
      kernel mirror requests the same three caps and `serial_debug_cap()` ([`spawn.rs:56-58`](../../../src/userspace/capsule_net_dhcp/spawn.rs#L56-L58 "requested_caps")).
- [ ] A boot over QEMU user net shows the `[DHCP] lease` line ([`lease_line.rs:17-19`](../src/dora/lease_line.rs#L17-L19 "lease")).
- [ ] The five ops answer, and authz refuses request, renew and release to any
      sender but Settings ([`runner.rs:17-18`](../src/server/runner.rs#L17-L18 "net")).
- [ ] The transaction id is drawn from `random_fill` and replies are matched to it ([`global.rs:17-18`](../src/state/global.rs#L17-L18 "STATE")).
- [ ] Frame intake applies the IPv4 and UDP checks before accepting a reply ([`ipv4.rs:17-18`](../src/frame/ipv4.rs#L17-L18 "IPv4"), [`udp.rs:17-18`](../src/frame/udp.rs#L17-L18 "UDP")).
- [ ] `dhcp_proofs` and `net_proofs` pass ([Cargo.toml](../../dhcp_proofs/Cargo.toml#L9 "dhcp_proofs"), [Cargo.toml](../../net_proofs/Cargo.toml#L8 "net_proofs")).
