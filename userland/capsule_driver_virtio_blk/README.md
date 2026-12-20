# capsule_driver_virtio_blk

## Role

`capsule_driver_virtio_blk` is the virtio block-device capsule. It owns the
virtio block queue and exposes sector-oriented read/write/flush operations over
IPC. It deliberately does not own filesystems, partitions, encryption, or cache
policy.

```text
kernel block client / StoreWrite holders
    |
    | sector request IPC
    v
driver.virtio_blk0 -- virtqueue DMA --> virtio-blk device
    |
    `-- IRQ (INTx, else MSI-X) or used-ring polling
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle, failures, surface, wire, state, rules and release](docs/runtime.md)

## Explicit non-goals today

No partition table, filesystem, encryption layer, snapshotting, writeback
cache, allocator, volume manager, or fsck policy lives in this capsule.

## Verification

- Build: `make -B nonos-mk-driver-virtio-blk`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: virtio-blk must use broker MMIO/PIO/IRQ/DMA and must not
  import kernel memory or driver internals.
- Proofs: `userland/virtio_blk_proofs` (parsers, the modern capacity read and
  the medium rule) and `userland/virtio_transport_proofs`.
- Handbook: [drivers](../../docs/drivers/README.md),
  [storage](../../docs/drivers/storage/README.md).
- Documentation check: this README is required for the capsule to pass CI.

## Real bring-up checklist

Proved on the host, without a device: the transport choice, the capability
parse, feature negotiation, queue programming (with its MSI-X vector and the
read-back), the doorbell arithmetic (`userland/virtio_transport_proofs`), the
request parsers and the modern capacity read (`userland/virtio_blk_proofs`).
Only a boot shows the rest. Under QEMU q35, confirm both ways:

- Without an IOMMU (`-device virtio-blk-pci`, transitional 0x1001 with its
  legacy I/O BAR): `[BLK] step transport`, `regs`, `irq-bind`, `dma-*`,
  `bring-up`, `ready`; the capacity matches the image; vfs mounts; reads,
  writes and flushes complete.
- With the IOMMU lane (`-device intel-iommu` with `QEMU_IOMMU_OPTS`, and the
  device with `QEMU_IOMMU_VIRTIO`, i.e. `iommu_platform=on,disable-legacy=on`;
  see mk/10-qemu.mk) (modern-only 0x1042): `[BLK] step modern-pci`,
  `modern-regs`, `irq-bind`, `dma-*`, `bring-up`, `ready`; the capacity matches
  the image; with MSI-X bound there is no `device refused MSI-X entry 0` line
  and requests complete without the 100 ms wait slice (the interrupt reaches the
  driver through the interrupt path of the IOMMU, which is that of the kernel); with INTx
  the ISR read keeps the line from re-firing; the VT-d log shows no DMA fault.
- A disk that cannot come up: one `[BLK] setup stuck:` line per attempt, at
  most seven over about six seconds, one `driver.virtio_blk0: device present,
  bring-up failed` line, exit 6. No usable disk at all: exit 2 at once.
