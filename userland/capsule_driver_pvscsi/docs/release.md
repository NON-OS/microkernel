# capsule_driver_pvscsi: release

This page covers the release target, the release evidence, the release
checklist, explicit non-goals today, and verification.

## Release target

Disks and CD drives on VMware PVSCSI controller and QEMU `pvscsi`,
read and written through the block layer.

## Release evidence

`pvscsi_proofs` runs the shipping source and `nonos_scsi_serve` against a
PVSCSI model (the command of QEMU register with its data words, SETUP_RINGS
writing the ring sizes, each doorbell walking the request ring and
answering on the completion ring from `nonos_scsi` simulated units):
the reset and the rings handed over word for word, every refusal, the scan
across 64 targets, discovery of both BAR layouts, what each descriptor
carries and which doorbell rings, contexts and ring wrap, a full transfer,
every host status, sense and a short transfer, a grant that starts as
garbage, a lost request and the adapter brought back once, the adapter
given up on. A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_pvscsi` keys).
- `pvscsi_proofs` and `nonos_scsi` tests pass.
- The block layer row of the kernel for `driver.pvscsi0` (the maintainers').
- VMware with a PVSCSI controller, and QEMU `-device pvscsi`, install to
  and boot from the disk.

## Explicit non-goals today

No scatter-gather lists (one 64 KiB buffer), no message ring (hot plug),
no interrupts, no request call threshold, no task management beyond the
adapter reset on a lost request.

## Verification

- Build: `make -B nonos-mk-driver-pvscsi`
- Proofs: `cd userland/pvscsi_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
