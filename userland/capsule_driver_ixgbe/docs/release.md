# capsule_driver_ixgbe: the wire format, state, operating rules, release and verification

The wire format of `capsule_driver_ixgbe`, the state it owns, its operating rules, and what a release must show; part of [capsule_driver_ixgbe](../README.md).

## Wire format

As `capsule_driver_e1000`: 20-byte NNET header, 4-byte status, per-op data.

## State ownership

The capsule owns the rings, buffers, register state and station address;
`net.core` and `net.l2` own protocol interpretation; the kernel owns grants.

## Operating rules

Frames only; no ARP, IP or socket logic here. Every wait is on the uptime
clock. Every step that can fail logs one `ixgbe:` line.

## Release target

A signed, spawned raw-frame NIC service for X520, X540 and X550 cards in
servers and workstations.

## Release evidence

A real boot on one X520 (SFP+ with a DA cable), one X540 or X550 machine,
each with `log ixgbe` showing the `up` line and a `link up` line, and DHCP
completing through `net.core`.

## Release checklist

- Signed as a separate step and added to the features of the image, with net.core,
  net.l2, the setup wizard and capsule_attack re-signed for the NIC table.
- One machine of each MAC photographed with those lines.

## Verification

- Build: `cargo build --release --target ../x86_64-nonos-user.json
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem`
- Proofs: `cd userland/ixgbe_proofs && cargo test`
- Not verified on any hardware.
