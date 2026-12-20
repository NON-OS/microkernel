# Writing a driver: steps 5 to 8

This page covers one bring-up attempt, register access, DMA memory, and the
choice between polling and interrupts.

## 5. One attempt

`setup::run` is one bring-up attempt, and the rule written above `run` is that a failed attempt holds nothing afterwards (`userland/capsule_driver_virtio_rng/src/setup/sequence.rs:27-46`):

```rust
/// One bring-up attempt. A failed one holds nothing afterwards.
pub fn run() -> Result<Driver, &'static str> {
    let dev = find_virtio_rng().ok_or("no virtio-rng device")?;

    let claim_epoch = claim::claim(dev.device_id)?;

    let attempt = claimed(dev, claim_epoch);
    if attempt.is_err() {
        /*
         * Whichever step failed, the claim goes, and every MMIO, PIO and
         * DMA grant with it, so the next attempt can claim afresh. Steps
         * that roll back on their own have released it already and this
         * answers "not claimed". A register BAR the driver cannot map and a refused
         * handshake never did, and every attempt after one of them failed
         * at claim.
         */
        let _ = mk_device_release(dev.device_id);
    }
    attempt
}
```

`claim` keeps the [claim epoch](../overview/glossary-claim-epoch.md#claim-epoch) that `mk_device_claim` returns, and every later call passes it ([`userland/capsule_driver_virtio_rng/src/setup/claim.rs:25-30`](../../userland/capsule_driver_virtio_rng/src/setup/claim.rs#L25-L30 "mk_device_claim")). `transport::probe` then picks legacy or modern virtio from configuration space, which only the holder may read ([`userland/capsule_driver_virtio_rng/src/transport/probe.rs:36-39`](../../userland/capsule_driver_virtio_rng/src/transport/probe.rs#L36-L39 "probe")). When any later step fails, `mk_device_release` takes every grant with the claim, so the next attempt can claim afresh.

## 6. Registers

On the legacy path, `grant` looks at the kind of the register BAR and calls `grant_mmio` or `grant_pio` ([`userland/capsule_driver_virtio_rng/src/setup/registers/grant.rs:18-24`](../../userland/capsule_driver_virtio_rng/src/setup/registers/grant.rs#L18-L24 "grant_pio")). `grant_mmio` rounds the BAR size up to whole pages and calls `mk_mmio_map`; on failure it releases the device before it returns ([`userland/capsule_driver_virtio_rng/src/setup/registers/grant_mmio.rs:24-33`](../../userland/capsule_driver_virtio_rng/src/setup/registers/grant_mmio.rs#L24-L33 "grant_mmio")). `Regs` then reads and writes through the mapping with volatile accesses, or through `mk_pio_read` and `mk_pio_write` for a port BAR ([`userland/capsule_driver_virtio_rng/src/regs/state.rs:22-37`](../../userland/capsule_driver_virtio_rng/src/regs/state.rs#L22-L37 "grant")).

Both paths write the PCI command through `command`: first `DECODE`, Memory Space with Interrupt Disable, and only once the device is reset and on the ring of the driver `MASTER`, which adds Bus Master, because a device left live by an earlier instance still holds ring addresses in frames since freed ([`userland/capsule_driver_virtio_rng/src/setup/pci.rs:38-47`](../../userland/capsule_driver_virtio_rng/src/setup/pci.rs#L38-L47 "DECODE")). On the modern path, `map_window` from `nonos_virtio` then maps the common and notify structures ([`userland/capsule_driver_virtio_rng/src/setup/modern/run.rs:38-43`](../../userland/capsule_driver_virtio_rng/src/setup/modern/run.rs#L38-L43 "map_window")).

## 7. DMA memory

The driver takes two grants: two pages for the virtqueue and one page for the entropy, `VQ_REGION_SIZE` and `ENTROPY_BUF_LEN` ([`userland/capsule_driver_virtio_rng/src/constants/queue.rs:36-39`](../../userland/capsule_driver_virtio_rng/src/constants/queue.rs#L36-L39 "ENTROPY_BUF_LEN")). `map_queue` maps the queue coherent because both sides write it while it runs ([`userland/capsule_driver_virtio_rng/src/constants/queue.rs:36-39`](../../userland/capsule_driver_virtio_rng/src/constants/queue.rs#L36-L39 "ENTROPY_BUF_LEN")):

```rust
pub fn map_queue(
    device_id: u64,
    claim_epoch: u64,
    regs: RegisterGrant,
) -> Result<DmaMapOut, &'static str> {
    let mut out = DmaMapOut { user_va: 0, device_addr: 0, length: 0, grant_id: 0 };
    // The virtqueue is read and written by both sides while it runs: mapped
    // uncached, so neither needs a cache flush (virtio 1.2, 2.7.13).
    let r =
        mk_dma_map(device_id, claim_epoch, VQ_REGION_SIZE as u64, MK_DMA_MAP_COHERENT, &mut out);
    if r < 0 {
        let _ = regs.release();
        let _ = mk_device_release(device_id);
        return Err("dma map failed (queue)");
    }
    Ok(out)
}
```

The device is given `device_addr`, never `user_va`: the driver writes through `user_va`, and the device reaches the same frames at `device_addr`, an IOVA inside the [IOMMU domain](../overview/glossary-hardware-broker.md#iommu-domain) of the capsule or the physical address when there is none ([`src/hardware/broker/dma/map/transaction.rs:60-78`](../../src/hardware/broker/dma/map/transaction.rs#L60-L78 "device_addr")).

## 8. Polling, or interrupts

virtio-rng polls. `DECODE` sets Interrupt Disable so the device never holds a shared line up ([`userland/capsule_driver_virtio_rng/src/setup/pci.rs:38-39`](../../userland/capsule_driver_virtio_rng/src/setup/pci.rs#L38-L39 "DECODE")), and `fill` posts a request, rings the doorbell and checks the used ring until its deadline passes, `FILL_MS` (500 ms) for the first fill; a request that times out stalls the queue until the device is reset ([`userland/capsule_driver_virtio_rng/src/fill.rs:31-48`](../../userland/capsule_driver_virtio_rng/src/fill.rs#L31-L48 "fill"), [`userland/capsule_driver_virtio_rng/src/constants/timing.rs:21`](../../userland/capsule_driver_virtio_rng/src/constants/timing.rs#L21 "FILL_MS")).

A driver that takes interrupts adds `Irq` (bit 18) to its manifest and binds one. The virtio-blk `bind` calls `mk_irq_bind` for the legacy line first, falls back to one vector with `MK_IRQ_BIND_MSIX`, and releases what it holds if both fail ([`userland/capsule_driver_virtio_blk/src/setup/irq.rs:23-44`](../../userland/capsule_driver_virtio_blk/src/setup/irq.rs#L23-L44 "MK_IRQ_BIND_MSIX")). It then waits in slices of `WAIT_SLICE_MS` (100 ms) with `mk_irq_wait`, telling a timeout from a wake by `MK_IRQ_WAIT_TIMED_OUT` ([`userland/capsule_driver_virtio_blk/src/constants/timing.rs:30-32`](../../userland/capsule_driver_virtio_blk/src/constants/timing.rs#L30-L32 "WAIT_SLICE_MS")). After a wake, `rearm` reads the interrupt status of the device, which lowers its line, and only then calls `mk_irq_ack` to unmask it ([`userland/capsule_driver_virtio_blk/src/io/rearm.rs:31-39`](../../userland/capsule_driver_virtio_blk/src/io/rearm.rs#L31-L39 "mk_irq_ack")). Ack before the status read and a level-triggered line fires again at once.

The service, teardown, the kernel side, the build and the proof crate
continue in [Writing a driver: the service and the build](writing-a-driver-service.md).
