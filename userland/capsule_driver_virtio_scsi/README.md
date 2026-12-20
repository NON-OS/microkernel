# capsule_driver_virtio_scsi

## Role

`capsule_driver_virtio_scsi` drives the SCSI host adapter of the virtio (PCI
1af4:1048, and 1af4:1004 where it carries the modern capabilities, as
QEMU `virtio-scsi-pci` does) and serves the disks and CD/DVD drives on
its targets on the block wire (`NBW1`) the kernel block layer and the
installer read. The SCSI commands are `nonos_scsi` and the block wire
is `nonos_scsi_serve`, shared with every SCSI host driver; this capsule
only moves a command and its data down the request queue.

```text
kernel block layer / installer --NBW1 (unit)--> driver.virtio_scsi0
       nonos_scsi_serve -> nonos_scsi (CDB, sense, retries) -> VirtioHba
             request queue: header | data out | response | data in
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state, rules and release](docs/runtime.md)

## Explicit non-goals today

No multiple request queues, no hot plug or event queue, no task management
(abort, reset) beyond the device reset on a lost request, no protection
information, no tape or other device types, no legacy-only transport.

## Verification

- Build: `make -B nonos-mk-driver-virtio-scsi`
- Proofs: `cd userland/virtio_scsi_proofs && cargo test --release`
- Library: `cd userland/nonos_scsi && cargo test`
- Static gate: `bash nonos-ci/run-static-checks.sh`
