# capsule_driver_storvsc: wire, state and release

This page covers the wire format, the state the capsule owns, its operating
rules, its release target, the release evidence and the release checklist.

## Wire format

The block wire as `nonos_scsi_serve/src/wire` defines it; the storage
the packet of protocol (`struct vstor_packet`, `struct vmscsi_request`) as
Linux `drivers/scsi/storvsc_drv.c` lays it out
(`userland/capsule_driver_storvsc/src/constants/vstor.rs`); the rings and packets as QEMU
`hw/hyperv/vmbus.c` and Linux `include/linux/hyperv.h` (`nonos_vmbus`).

## State ownership

The capsule owns the channel while it is open, its rings and the buffer.
The VMBus core owns the bus; the kernel owns the channel table and takes a
channel pages back from the host when a driver leaves without. The
the block layer of kernel owns what is read and written, and when.

## Operating rules

- One request out at a time; nothing is sent once the host stopped
  answering.
- The buffer is the driver again only once its request completed or the
  bus was reset.
- Never log a serial number.

## Release target

Disks and CD drives on a Hyper-V Generation 2 guest SCSI controller (and
those of Azure), read and written through the block layer.

## Release evidence

`storvsc_proofs` runs the shipping source and `nonos_scsi_serve` against a
Hyper-V storage host model: `nonos_vmbus` host model (written from QEMU
vmbus.c) for the GPADL, the open and the close, and a storage server on the
the rings of channel, written from the host side Microsoft publishes (OpenVMM
storvsp, storvsp_protocol and scsidisk, cited line by line). It answers
from `nonos_scsi` simulated units through the pages of the buffer, and checks
apart what the storvsc_drv.c of Linux sends. It covers the GPADL over the rings alone; the start, the
version fallback and every refusal; the transfer limit of the host; the scan over
both targets; reads and writes page by page; commands with no data in band;
request ids; every SRB status, sense and a short transfer; Hyper-V
mishandled commands; stale completions, the packets of the host and an
oversized one; a lost request and the bus reset; a host given up on; a ring
the host broke; a guest ring that stays full. QEMU has no storage VSP, so a
boot is on Hyper-V, and those of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_storvsc` keys); the
  capsule is in no release profile until then.
- `storvsc_proofs`, `nonos_vmbus` and `nonos_scsi` tests pass.
- The block layer row of the kernel for `driver.storvsc0` (the maintainers').
- A Hyper-V Generation 2 guest installs to and boots from its SCSI disk.
