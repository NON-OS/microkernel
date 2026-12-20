# capsule_driver_vmmdev

## Role

`capsule_driver_vmmdev` drives the guest device of VirtualBox (PCI 80ee:cafe)
for one thing: mouse integration. With it on, the pointer of the guest follows
the host without a capture, the way the virtio tablet does in QEMU. It
introduces the guest, asks the host for the mouse events alone, offers
the host no capability, and posts each new host pointer position onto the
kernel input ring in the shared absolute range.

```text
host pointer --VMMDev event--> driver.vmmdev0 --INPUT_KIND_POINTER_ABS--> kernel ring --> input_router
host buttons, wheel --PS/2 mouse--> driver.ps2_kbd0 --> kernel ring --> input_router
```

## Parts

- [The microkernel contract, the interface, authority and privacy](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire format, state and release](docs/lifecycle.md)

## Explicit non-goals today

No display change hints (the compositor takes its size once), no guest
windows on the host desktop, no HGCM services, no ballooning, no host time, no heartbeat.

## Verification

- Build: `make -B nonos-mk-driver-vmmdev`
- Proofs: `cd userland/vmmdev_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
