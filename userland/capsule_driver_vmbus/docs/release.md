# capsule_driver_vmbus: release and verification

This page covers the release target, the release evidence and checklist, and how the capsule is verified.

## Release target

On Hyper-V (generation 1 or 2) and on QEMU with `-device vmbus-bridge` and
`-cpu ...,hv-vpindex,hv-synic`, the boot lists the channels of the host.

## Release evidence

`vmbus_proofs` runs the shipping source against a model of a VMBus host
(QEMU `hw/hyperv/vmbus.c`), with the check of the kernel included by path in
the shim and the caller grants as the pages it holds. It covers:
- the root found by its record, and claim, grant, contact and offers in
  order;
- what the contact names in both forms, and versions walked down;
- 2.4 as the oldest asked, the named connection, and one the kernel
  refuses;
the versions of - QEMU;
- refusals that give everything back, a silent host, offers never ended
  (unloaded), a busy host and one busy too long;
- withdrawals during and after the offers, and offers added and replaced;
- the per-look bound and the table bound;
- the console, with no instance GUID;
- messages short, cut, or of another type;
- storage and network channels given records, others not, a channel
  offered later given and a withdrawn one given afresh, a refusal said;
- a given channel answers never reaching the core;
- every message number the core uses pinned to QEMU vmbus-proto.h.

A boot is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_vmbus` keys).
- `vmbus_proofs` passes.
- Hyper-V or QEMU vmbus lane: the boot lists the channels.

## Verification

- Build: `make -B nonos-mk-driver-vmbus`
- Proofs: `cd userland/vmbus_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
