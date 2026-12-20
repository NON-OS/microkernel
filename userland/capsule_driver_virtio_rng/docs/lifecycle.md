# capsule_driver_virtio_rng: lifecycle and failures

How the capsule starts and runs, how it fails, and what it implements today.

## Runtime lifecycle

The capsule claims the virtio RNG, sets Interrupt Disable, maps its registers,
resets the device (status 0, read back by the clock, on either transport),
allocates queue and entropy DMA, initializes the virtqueue, only then turns
bus mastering on, performs a sanity fill (exit 3 if it fails, exit 4
if every byte is zero), and serves IPC. Teardown resets the device (status 0,
read back by the clock) and then releases the claim; the broker turns bus
mastering off before it tears down the DMA and register grants.

The modern transport is taken whenever the function presents the virtio 1.0
structures it maps, common and notify (virtio-rng has no device
configuration), a transitional 0x1005 beside its legacy I/O BAR included
(`nonos_virtio::modern_caps`): only the modern transport can take
ACCESS_PLATFORM, which is accepted whenever it is offered. A modern-only
0x1044 missing either is refused by name. The legacy registers are left for
a transitional function that does not present them; there the
the QUEUE_NUM of the device is taken as offered, or refused when the two-page ring
region cannot hold it (above 227 entries). Whether the claim is confined to
an IOMMU domain is the kernel to enforce at claim time; the capsule does
not guess.

## Failure model

Setup failure aborts the attempt and releases the claim, which takes every
grant with it. Bring-up is tried a bounded number of times with a sleep
between tries (`nonos_libc::bring_up`); the capsule exits 2 when no device is
present and 6 when one is present but never comes up. Fill failure returns an
error and never falls back to a fake software source. Request lengths are
bounded by `MAX_FILL_BYTES`.

One request is in flight at most. A request the device has not answered
within `FILL_MS` (500 ms, by the uptime clock) is answered `E_IO`, and the
queue stalls with it still posted: its buffer is never read and nothing is
posted over it, so a late completion cannot pass for those of a later request. The
server then resets the device, releases the claim and brings the device up
again on fresh grants (`server::recover`), or exits 6 if it does not come
back. A used element naming a descriptor that was never posted, or a used
index that moves by more than the request in flight, is handled the same
way.

## Current implemented surface

- Discovers and claims the virtio RNG device.
- Legacy and virtio 1.0 (modern) PCI transports, chosen per function.
- Maps the register BAR by kind (MMIO or PIO) and binds no interrupt.
- Allocates DMA for virtqueue and entropy buffers.
- Initializes the queue and performs a sanity fill.
- Serves fill requests by submitting descriptors and waiting for used-ring
  completion.
- Fails closed if the hardware path cannot be established.
