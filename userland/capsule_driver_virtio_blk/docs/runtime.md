# capsule_driver_virtio_blk: runtime and release

How the driver starts and runs, how it fails, what it implements, its wire and state, its operating rules and its release gates.

## Runtime lifecycle

The capsule claims the virtio block device, maps its registers, binds IRQ,
allocates queue/request/data DMA, initializes the queue, probes capacity, and
serves IPC. Teardown releases DMA, IRQ, register, and claim grants.

A transitional disk that still has its legacy I/O BAR is driven over the legacy
registers. A modern-only one (what QEMU builds once the device sits behind its
IOMMU) is driven over the virtio 1.0 structures its vendor capabilities place in
a memory BAR, through the shared transport in `userland/nonos_virtio`, with
VERSION_1 and ACCESS_PLATFORM negotiated, the ISR read to lower INTx, and with
MSI-X bound the request queue pointed at table entry 0 and read back.

## Failure model

Setup failure rolls back grants, and a failed attempt releases the claim, which
takes every grant with it. Bring-up is tried a bounded number of times with a
sleep between tries (`nonos_libc::bring_up`), each failure logged; the capsule
exits 2 when no usable disk is listed and 6 when one is present but never comes
up. Runtime request failures return block errors without retry loops in the
kernel. Capacity and request-size bounds are checked
before DMA is submitted.

## Current implemented surface

- Discovers and claims the virtio block device.
- Legacy and virtio 1.0 (modern) PCI transports, chosen per function.
- Initializes the virtqueue.
- Probes device capacity.
- Handles read, write, and flush requests over IPC.
- Waits on the interrupt in bounded slices, with a used-ring check after each.
- Answers the medium only to the kernel or a `StoreWrite` holder.
- Unwinds broker grants on setup failure and shutdown.

## Wire format

Requests use the `NBLK` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte status word. Capacity replies
return 8 bytes. Read/write requests use a 12-byte block header and data bounded
by `MAX_RW_PAYLOAD_BYTES`.

## State ownership

The capsule owns the virtqueue, request headers, data buffers, device capacity,
register grant, IRQ grant, and DMA grants. Filesystem and partition capsules own
all interpretation above sector reads and writes.

## Operating rules

- Validate sector range and payload length before submitting DMA.
- Keep reads/writes sector-oriented.
- Never cache filesystem contents here.
- Roll back DMA, IRQ, register, and claim grants on setup failure.

## Release target

The finished virtio-blk capsule is a signed block-device service with stable
capacity reporting, read/write/flush semantics, queue reset recovery,
teardown-safe DMA handling, QEMU validation, and hardware-equivalent virtio proof.
It exposes sectors only; all filesystems and storage policy remain above it.

## Release evidence

Release requires QEMU read/write/flush validation, bounds tests for request length,
teardown DMA revocation proof, and a filesystem capsule test mounted above it.

## Release checklist

- Signed manifest and kernel mirror present.
- QEMU read/write/flush validation passes.
- Request length and capacity bounds are tested.
- Teardown proof shows all DMA grants are revoked.
- VFS/filesystem test works above the block endpoint.
