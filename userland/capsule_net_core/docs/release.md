# capsule_net_core: wire, state and release

This page covers the state the capsule owns, its operating rules, the release
evidence, the wire format, its release target and the release checklist.

## State ownership

The capsule owns the smoltcp interface, socket tables, DHCP state, DNS resolver
state, and the selected network device client. Driver capsules own hardware
rings and broker grants. Applications own their own navigation or socket call
intent, not network-global state.

## Operating rules

- Never move TCP, DHCP, DNS, or socket state into the kernel.
- Keep all request and response buffers bounded.
- Return explicit protocol errors for malformed or unsupported operations.
- Keep packet captures and persistent network telemetry out of this capsule.
- A connection or bound port answers only the client that opened it (`userland/capsule_net_core/src/handles/table.rs`,
  `userland/capsule_net_core/src/udp_ports/table.rs`).
- Hold one client to half the connections and half the bound ports (`PER_OWNER`), so no
  client, net.sockets included, can refuse every other program a connection or a port.
- Let go of the connections and ports of a client that ended without closing them, as its own
  close and unbind would have: looked for every two seconds, and at once when a connect or bind
  finds no room (`userland/capsule_net_core/src/server/reap.rs`).
- A rebuilt stack forgets every client connections and ports with the old socket set
  (`userland/capsule_net_core/src/state/store.rs`): their handles name sockets in a set that no longer exists, and the
  the next call of the client is told the socket is gone.

## Release evidence

Release evidence for this capsule is a signed and attested `net.core`, static
proof that it has no hardware authority, DHCP lease evidence, DNS A-resolution
evidence, TCP connect/send/recv/close evidence, UDP bind/send/recv evidence,
and a browser fetch that reaches the GUI through the NØNOS network path.

## Wire format

Every request and reply starts with the 20 byte little endian header the stack
capsules share: magic, version 1, op, errno (in a reply), reserved, request id,
body length. A receive body may be up to `RECV_PAYLOAD_MAX`, 32 KiB. Socket
operations carry caller-owned handles; the capsule owns the backing socket
state.

## Release target

The capsule is built and signed with `make nonos-mk-net-core`,
`nonos-mk-net-core-sign` and `nonos-mk-net-core-verify`, and booted alone with
the `microkernel-net-core` kernel profile. It must boot, acquire or report DHCP
state, resolve DNS, open TCP, move bytes, close sockets, and keep all hardware
access below brokered driver capsules.

## Release checklist

- Root build includes `userland/capsule_net_core/Capsule.mk`.
- `microkernel-net-core` embeds and spawns `net_core`.
- DHCP status returns explicit lease or no-lease state.
- DNS A resolution returns bounded replies.
- TCP connect/send/recv/state/close works through IPC.
- Unknown operations return protocol errors.
- Static gate confirms no kernel packet stack.
