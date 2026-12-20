# capsule_driver_buslogic: the wire format, state, operating rules, release and verification

The wire format of `capsule_driver_buslogic`, the state it owns, its operating rules, and what a release must show; part of [capsule_driver_buslogic](../README.md).

## Wire format

The block wire as `nonos_scsi_serve/src/wire` defines it; the 32-bit
mailboxes and CCB as the MultiMaster technical reference and Linux
`BusLogic.h` lay them out ([`src/constants/regs.rs`](../src/constants/regs.rs)).

## State ownership

The capsule owns the adapter, its mailboxes and the buffer. The kernel
block layer owns what is read and written, and when.

## Operating rules

- One CCB out at a time; nothing is sent to an adapter that did not come
  back.
- Never select the SCSI ID of the adapter.
- Never log a serial number.

## Release target

Disks and CD drives on VirtualBox and the BusLogic controllers of VMware, read
and written through the block layer.

## Release evidence

`buslogic_proofs` runs the shipping source, the setup included, and
`nonos_scsi_serve` against a MultiMaster model (the register of VirtualBox and
command protocol, the hard reset, the extended mailboxes, each CCB run on
`nonos_scsi` simulated units), the broker port I/O routed into the
model and its DMA grant on host memory: the broker calls and the adapter
commands in order, every refusal and what it gives back, an adapter without
the interrupt command, the ID of the adapter left out of the scan wherever
it is, a disk past 2 TiB refused, what each CCB carries, many requests
through one mailbox pair, every completion and adapter status, sense,
residuals and an underrun status, a lost request and the adapter brought
back once, the adapter given up on, discovery. A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_buslogic` keys).
- `buslogic_proofs` and `nonos_scsi` tests pass.
- The block layer row of the kernel for `driver.buslogic0` (the maintainers').
- VirtualBox and VMware with a BusLogic controller install to and boot
  from the disk.

## Verification

- Build: `make -B nonos-mk-driver-buslogic`
- Proofs: `cd userland/buslogic_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
