# capsule_net_ip: runtime and release

How the IP layer starts and runs, how it fails, what it implements, its wire and state, its operating rules and its release gates.

## Runtime lifecycle

`_start` ([`src/main.rs`](../src/main.rs)) initialises the heap, then loops `setup::run` behind
`MkYield` until `net.l2` is registered (resolved by `MkServiceLookup`,
[`src/setup.rs`](../src/setup.rs)). it then serves inbox 0 forever ([`src/server/runner.rs`](../src/server/runner.rs)), one
request at a time. it is not restarted.

## Failure model

a frame that fails header parsing is still answered, under the op and request id
it names, or under zeros when it is too short. a caller that is not the bound
owner of the named service gets `E_PERM`, which is every caller for the two
`net.admin` ops. egress with no address configured is refused. on ingress,
`parse` rejects a bad version, length or checksum and any fragment, and
`from_frame` drops a packet whose source no host can have or one addressed to
someone else; a malformed frame is dropped and the poll goes on. if the heap
cannot initialise at start, `_start` calls `mk_exit(1)`.

## Current implemented surface

the seven ops above, each with a handler in `src/server/handlers`. egress
(`src/egress`): `send` takes the next hop from the longest matching route
(prefix 0 is the default), resolves it through `net.l2` and sends the frame; the
table holds `TABLE_CAP`, 16 routes. ingress happens inside `OP_POLL_PACKET`: up
to `POLL_BUDGET`, eight, frames are pulled from `net.l2` per call; options are
carried but not decoded. an echo request to the address of the machine is answered by
`try_reply` (`src/icmp`) and never reaches a caller; one to the broadcast
address is not answered. the `tcp-chaos` cargo feature, off in every shipped
build, drops inbound TCP segments 3 and 6 to exercise retransmission.

## Wire format

the 20-byte v1 envelope ([`src/protocol/header.rs`](../src/protocol/header.rs)): `u32` magic
(`0x4E495034`), `u16` version (1), `u16` op, `u16` flags (unused on a request,
errno on a response), `u16` reserved, `u32` request_id, `u32` payload_len, then
the payload. the payload of `OP_SET_CONFIG` carries the lease fields; of
`OP_SEND_PACKET` and `OP_POLL_PACKET`, one IPv4 packet. downstream it wraps the
same-shape `net.l2` "NL2\0" envelope, reached with `MkIpcCall`.

## State ownership

the capsule owns the interface address, prefix and gateway ([`src/state/iface.rs`](../src/state/iface.rs)),
the route table of up to `TABLE_CAP` entries (`src/route`), and the inbound
packet queue ([`src/state/rx_queue.rs`](../src/state/rx_queue.rs), [`src/state/packet.rs`](../src/state/packet.rs)). all of it lives
in memory for the life of the process. the route table changes only through
`OP_SET_CONFIG`, since nothing holds `net.admin`.

## Operating rules

- it reads `net.l2` only when a caller polls: nothing is received while no one
  asks.
- the default route is installed by `OP_SET_CONFIG` from `net.dhcp.client`; the
  `net.admin` route ops are inert until something registers that name.
- ICMP echo to the address of the machine is handled in-capsule and never surfaces to a
  caller.
- one interface, the one `net.l2` bound.

## Release target

0.9.2.

## Release evidence

`userland/ip_proofs` drives the real ingress and ICMP echo path against frames
played from the host. `userland/net_proofs` runs the IPv4 and ICMP parsers. the
`microkernel-net-ip` through `microkernel-net-ntp` profiles and the
`microkernel-input-e2e-ps2` image boot the capsule above a real `net.l2`.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` unchanged at `0x0001c`, kernel mirror requests the
      same three caps.
- [ ] the seven ops answer, and authz refuses `OP_SET_CONFIG` to any sender but
      `net.dhcp.client` and both route ops to everyone.
- [ ] ingress rejects bad version, length, checksum, fragments and spoofed or
      misaddressed sources; ICMP echo to the address of the machine is answered.
- [ ] `tcp-chaos` is off in the shipped build.
- [ ] `ip_proofs` and `net_proofs` pass.
