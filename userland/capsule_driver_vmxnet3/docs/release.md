# capsule_driver_vmxnet3: release and verification

This page covers the release target, the release evidence and checklist, and how the capsule is verified.

## Release target

A signed raw-frame NIC service that takes a DHCP lease through VMware
vmxnet3 and QEMU `vmxnet3`.

## Release evidence

`vmxnet3_proofs` holds the driver to a model of the device: the shared area
checked byte by byte against vmxnet3_defs.h, ACTIVATE_DEV refusing a bad
layout, both queues across many generation flips, dropped and stray
completions, the refusal paths and their cleanup, and DMA confined to the
grants. A boot under QEMU `-device vmxnet3` and in VMware is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_vmxnet3` keys enrolled).
- `vmxnet3_proofs` passes.
- QEMU `vmxnet3` and VMware take a DHCP lease.

## Verification

- Build: `make -B nonos-mk-driver-vmxnet3`
- Proofs: `cd userland/vmxnet3_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
