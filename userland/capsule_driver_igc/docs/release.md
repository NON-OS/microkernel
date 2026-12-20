# capsule_driver_igc: surface, wire, operation and release

What the capsule implements today, its wire format, state ownership,
operating rules, release target and evidence, checklists and verification.

## Current implemented surface

Device table for 16 IDs, polled RX/TX on advanced one-buffer descriptors
with 2048-byte buffers, CRC stripped, short frames padded, PHY power-up
over MDIC, autonegotiation restarted, link state lines with 2500 decoded.

## Wire format

As `capsule_driver_e1000`: 20-byte NNET header, 4-byte status, per-op data.

## State ownership

The capsule owns the rings, buffers, register state and station address;
`net.core` and `net.l2` own protocol interpretation; the kernel owns grants.

## Operating rules

Frames only; no ARP, IP or socket logic here. Every wait is on the uptime
clock. Every step that can fail logs one `igc:` line.

## Release target

A signed, spawned raw-frame NIC service for the I225/I226 desktops and
laptops of 2019 onward.

## Release evidence

A real boot on one I225 or I226 machine with `log igc` showing the `up`
line and a `link up` line, and DHCP completing through `net.core`.

## Release checklist

- Sealed: its trust set was written at the 0.9.3.5 seal (nonos-data/trust/capsules/driver_igc.*).
- One I225/I226 boot photographed with the lines in `docs/drivers/ethernet/intel-igc.md`.

## Verification

- Build: `cargo build --release --target ../x86_64-nonos-user.json
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem`
- Proofs: `cd userland/igc_proofs && cargo test`
- Not verified on any hardware. QEMU has no I225/I226 model.
