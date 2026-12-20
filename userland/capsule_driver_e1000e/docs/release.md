# capsule_driver_e1000e: wire, state and release

This page covers the wire format, the state the capsule owns, its operating
rules, its release target, the release evidence and the release checklist.

## Wire format

As `capsule_driver_e1000`: 20-byte NNET header, 4-byte status, per-op data.
The twelfth stats word is CTRL_EXT here (e1000 sends zero).

## State ownership

The capsule owns the rings, buffers, register state and station address;
`net.core` and `net.l2` own protocol interpretation; the kernel owns grants.

## Operating rules

Frames only; no ARP, IP or socket logic here. Every wait is on the uptime
clock. Every step that can fail logs one `e1000e:` line.

## Release target

A signed, spawned raw-frame NIC service for the 82574 (QEMU) and the
I217/I218/I219 laptops and desktops of 2013 onward.

## Release evidence

A real boot on at least one I219 machine with `log e1000e` showing the `up`
line and a `link up` line, and DHCP completing through `net.core`.

## Release checklist

- Signed as a separate step and added to the features of the image, with net.core,
  net.l2, the setup wizard and capsule_attack re-signed for the NIC table.
- QEMU `-device e1000e` frame round trip.
- One I219 boot photographed with the lines in `docs/drivers/ethernet/intel-e1000e.md`.
