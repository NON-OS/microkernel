# capsule_driver_ufs: surface, wire, operation and release

What the capsule implements today, its wire format, state ownership,
operating rules, release target and evidence, checklists and verification.

## Current implemented surface

Host table for 12 IDs; UFSHCI 1.x and 2.0+ command types; one slot, polled
completion with UTRLCLR on timeout; NOP OUT and fDeviceInit; REPORT LUNS,
TEST UNIT READY, READ CAPACITY (10, 16), INQUIRY (standard, VPD 0x80),
READ and WRITE (10, 16), SYNCHRONIZE CACHE; up to eight units.

## Wire format

As `driver.sdhci0` (`nonos_blk_wire`): 20-byte NBW1 header carrying the
unit, 4-byte status, per-op data.

## State ownership

The capsule owns the lists, the command descriptor and the data region; the
kernel owns the grants; the filesystems above own what the sectors mean.

## Operating rules

One request at a time, in slot 0. Every wait is on the uptime clock,
bounded as `ufs/facts/bounds.rs` sets out with the source of each bound. Every
step that can fail logs one `driver.ufs:` line saying what the host or
device answered.
A response is taken only when its transaction type, unit, tag and (for a
query) opcode and IDN match what was asked; the data region is zeroed
before every read, so a device that answers GOOD without data hands back
zeroes, not the bytes of the last request; a request longer than the data
region is refused before its PRDT is written, so the host is never handed
memory past it; a unit whose block count times block size overflows 64
bits is refused.

## Release target

A signed, spawned block driver for the UFS storage of Intel UFS laptops and
tablets (Elkhart Lake to Panther Lake) and for QEMU `ufs` device.

## Release evidence

A boot with QEMU `ufs` and `ufs-lu` showing the `LU 0:` line, the
installer listing the unit, and a write read back; then one UFS machine.

## Release checklist

- Signed as a separate step and added to the features of the desktop image.
- A QEMU UFS lane, and one machine photographed with the `driver.ufs:` lines.

## Verification

- Build: `cargo build --release --target ../x86_64-nonos-user.json
  -Zbuild-std=core,alloc -Zbuild-std-features=compiler-builtins-mem`
- Proofs: `cd userland/ufs_proofs && cargo test`
- Booted in QEMU on 2026-10-26 (`ufs`, `ufs-lu`): the installer listed the UFS
  disk ([screenshot](../../../docs/hardware/evidence/2026-10-26/reruns/ufs/06-disks.png)).
  Not run on any physical UFS host.
