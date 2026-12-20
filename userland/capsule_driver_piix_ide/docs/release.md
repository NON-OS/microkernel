# capsule_driver_piix_ide: wire, operation and release

The wire format, state ownership, operating rules, release target and
evidence, checklists and verification.

## Wire format

```text
offset  size  request header        reply header
     0     4  magic 0x4E425731      magic
     4     2  version 1             version
     6     2  op                    op (echoed)
     8     2  flags                 flags (echoed)
    10     2  unit                  unit (echoed)
    12     4  request id            request id (echoed)
    16     4  payload length        4 + body length
    20        payload               i32 status, then the body
```

All fields little endian. The driver copy of the wire is [`src/wire`](../src/wire), the
same items under the same names as `nonos_blk_wire`; at integration it is
replaced by the crate.

## State ownership

The capsule owns the controller, its two channels and the buffer. The
the block layer of kernel owns what is read and written, and when.

## Operating rules

- Never let a channel raise its interrupt: nIEN stays set.
- Never write a command to a disk that is busy or holds data.
- Read the engine status before stopping it.
- Never log a serial number.

## Release target

Disks in QEMU `pc` machine (`-hda`, `-drive if=ide`), VirtualBox IDE
controller and Hyper-V Generation 1, read and written through the block
layer the other disk drivers serve.

## Release evidence

`piix_ide_proofs` runs the shipping source against a model of the PIIX bus
master function and the ATA and packet drives on its channels, as ATA, the
82371AB data sheet and the piix answer of QEMU: the order of the grants, the
resets with nIEN held, every slot probed, a CD drive and a disk without DMA
left by name, a floating channel and a channel stuck busy, every refusal
and what it gives back, reads and writes byte for byte through the engine,
the 64 KiB cut, LBA48 above and across 2^28, the slave of the secondary,
a slow transfer, a draining engine, a disk error mid-transfer and after it,
a short transfer, a hung disk timed out and its channel reset, the medium
rule, the units, every malformed request, and the kernel listing of
compatibility-mode channels. A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_piix_ide` keys).
- `piix_ide_proofs` passes.
- The block layer row of the kernel for `driver.piix_ide0` (the maintainers').
- QEMU `pc` with `-hda`, VirtualBox IDE and Hyper-V Gen 1 install to and
  boot from the disk.

## Verification

- Build: `make -B nonos-mk-driver-piix-ide`
- Proofs: `cd userland/piix_ide_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
