# capsule_driver_mpt: wire, state, rules and release

This page gives the wire format, the state the driver owns, its operating rules, and its release target, evidence and checklist.

## Wire format

The block wire as `nonos_scsi_serve/src/wire` defines it; the MPI 1.x
system interface, the handshake and the IOC FACTS, IOC INIT, PORT ENABLE
and SCSI IO messages and replies as LSI MPI specification and Linux
`mpi*.h` lay them out (`userland/capsule_driver_mpt/src/constants/regs.rs`, `userland/capsule_driver_mpt/src/constants/msg.rs`).

## State ownership

The capsule owns the IOC, its frames and the buffer. The kernel block
layer owns what is read and written, and when.

## Operating rules

- One request out at a time; nothing is sent to an IOC that did not come
  back.
- Every reply frame read is given back to the IOC.
- Never unmask an interrupt; never ask for events, config pages or
  firmware.
- Never log a serial number.

## Release target

Disks and CD drives on VMware and the LSI Logic controllers of VirtualBox and
QEMU `mptsas1068`, read and written through the block layer.

## Release evidence

`mpt_proofs` runs the shipping source and `nonos_scsi_serve` against an
MPI 1.x IOC model (the doorbell and its handshake, the message unit reset,
IOC FACTS and IOC INIT, the request FIFO, the reply post and free FIFOs,
each SCSI IO request run on `nonos_scsi` simulated units): the bring-up
in order with every field of IOC INIT, an operational IOC reset first,
every refusal, the shorter facts of an older IOC, port enable answered in a
frame, the scan across the devices of the IOC, discovery of both parts, what
each frame carries, context and address replies, every reply frame given
back, every IOC status, sense, an underrun and a recovered error, a lost
request and the IOC brought back once, the IOC given up on. A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_mpt` keys).
- `mpt_proofs` and `nonos_scsi` tests pass.
- The block layer row of the kernel for `driver.mpt0` (the maintainers').
- VMware with LSI Logic Parallel and LSI Logic SAS, VirtualBox with
  LsiLogic and LsiLogic SAS, and QEMU `-device mptsas1068` install to and
  boot from the disk.
