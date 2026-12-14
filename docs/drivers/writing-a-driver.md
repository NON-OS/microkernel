# Writing a driver

A [driver capsule](../overview/glossary-dma-pool.md#driver-capsule) from scratch, built step by step on the real `capsule_driver_virtio_rng`, from its [manifest](../overview/glossary-linux-personality.md#manifest) to its [proof crate](../overview/glossary-peer-list.md#proof-crate) and the build.

## What you build

The example drives the virtio entropy device: PCI vendor 0x1AF4, device 0x1005 (transitional) or 0x1044 (modern), as `VIRTIO_RNG_TRANSITIONAL` and `VIRTIO_RNG_MODERN` say ([`userland/capsule_driver_virtio_rng/src/constants/pci.rs:24`](../../userland/capsule_driver_virtio_rng/src/constants/pci.rs#L24 "VIRTIO_RNG_MODERN")). It is small, it maps registers by MMIO or port I/O, it takes two DMA buffers, and it answers two requests, a fill and a health check. It polls and binds no interrupt, so the interrupt step below borrows the virtio-blk code. Read [Broker API](broker-api.md) first for what each call checks.

A new driver adds these pieces. Every path is a copy of the virtio-rng one.

| Piece | Where | What it is |
|---|---|---|
| Crate | `userland/capsule_driver_virtio_rng/` | the `no_std` program |
| Manifest | `userland/capsule_driver_virtio_rng/Capsule.mk` | identity, endpoints, [capability word](../overview/glossary-boot-root-record.md#capability-word) |
| Contract | `userland/capsule_driver_virtio_rng/README.md` | the sections the static checks require |
| [Kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror) | `src/hardware/virtio_rng_capsule/` | embed, spawn and the kernel client |
| Spawn | `src/userspace/init/spawn_plan/drivers_virtio_io.rs` | when the kernel starts it |
| Who may send | `src/services/registry/held_table.rs` | the allowed callers of the [endpoint](../overview/glossary-dma-pool.md#endpoint) |
| Proof crate | `userland/virtio_rng_proofs/` | host tests on the shipping source |

```mermaid
flowchart TD
    A[find_virtio_rng] -->|no device| X[EXIT_ABSENT]
    A --> B[bring_up]
    B -->|seven failures| Y[EXIT_GAVE_UP]
    B --> C[setup::run]
    C --> D[fill]
    D --> E[server::run]
```

The program starts in `_start`: `find_virtio_rng` looks for the device, `bring_up` runs `setup::run` until it succeeds or gives up, a first `fill` checks the device, and `server::run` serves requests for good.

## 1. The crate

The crate is a `no_std`, `no_main` binary named `driver_virtio_rng` with `_start` as its entry ([`userland/capsule_driver_virtio_rng/src/main.rs:42-61`](../../userland/capsule_driver_virtio_rng/src/main.rs#L42-L61 "_start")). It depends on `nonos_libc` for every system call and on `nonos_virtio` for the virtio 1.0 transport ([`userland/capsule_driver_virtio_rng/Cargo.toml:23-29`](../../userland/capsule_driver_virtio_rng/Cargo.toml#L23-L29 "nonos_virtio")). It reaches hardware only through the [hardware broker](../overview/glossary-hardware-broker.md#hardware-broker); the static checks refuse a `crate::drivers` import in this crate, through `capsule_kernel_drivers` ([`nonos-ci/run-static-checks.sh:554-561`](../../nonos-ci/run-static-checks.sh#L554-L561 "capsule_kernel_drivers")).

## 2. The manifest

`Capsule.mk` declares who the capsule is. This is the whole of the virtio-rng one below its four-line header comment, as the build reads it to fill `CAPSULE_SLUG` and the rest:

```make
CAPSULE_SLUG             := driver-virtio-rng
CAPSULE_HANDLE           := driver.virtio_rng
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_virtio_rng
CAPSULE_BIN_NAME         := driver_virtio_rng
CAPSULE_FEATURE          := nonos-capsule-driver-virtio-rng
CAPSULE_NAMESPACE        := systems.nonos.driver.virtio_rng
CAPSULE_SERVICE_ENDPOINT := service:4200:driver.virtio_rng
CAPSULE_REPLY_ENDPOINT   := reply:4201:endpoint.4294967302
# IPC|Memory|Driver|DeviceEnum|Mmio|Dma|Pio
# = 0x08|0x10|0x10000|0x8000|0x20000|0x80000|0x100000 = 0x1B8018
# No Irq: the driver polls its rings and makes no MkIrq* call (and posts
# no input), the only calls Irq admits. A driver moved to interrupts
# takes the bit back.
CAPSULE_REQUIRED_CAPS    := 0x1B8018
CAPSULE_KERNEL_MIRROR    := src/hardware/virtio_rng_capsule

include nonos-mk/capsule.mk
```

What each line means:

- `CAPSULE_SLUG` names the make targets. The include turns it into `NONOS_CAPSULE_RULES`: `nonos-mk-driver-virtio-rng` builds the ELF, `nonos-mk-driver-virtio-rng-sign` signs it ([`nonos-mk/capsule.mk:174-176`](../../nonos-mk/capsule.mk#L174-L176 "CAPSULE_SLUG")). The include refuses a manifest that leaves out `CAPSULE_SLUG` or any other required variable ([`nonos-mk/capsule.mk:28-55`](../../nonos-mk/capsule.mk#L28-L55 "CAPSULE_SLUG")).
- `CAPSULE_HANDLE` is the service name clients look up, and `CAPSULE_SERVICE_ENDPOINT` gives it a port. `check_capsule_ports.py` fails when `clashes` finds two capsules on one port ([`scripts/check_capsule_ports.py:34-41`](../../scripts/check_capsule_ports.py#L34-L41 "clashes")).
- `CAPSULE_REPLY_ENDPOINT` names the inbox the client of the kernel reads replies from; its name must equal `REPLY_INBOX` in the mirror ([`src/hardware/virtio_rng_capsule/client/transport.rs:27-29`](../../src/hardware/virtio_rng_capsule/client/transport.rs#L27-L29 "REPLY_INBOX")).
- `CAPSULE_NAMESPACE` under `systems.nonos.` puts the capsule in the enrolled tier, which `classify` decides ([`src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs:22-28`](../../src/kernel_core/process_spawn/capsule_spawn/runner/tier.rs#L22-L28 "classify")) and `attest_gate` checks at every spawn ([`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:82-87`](../../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L82-L87 "attest_gate")).
- `CAPSULE_REQUIRED_CAPS` is the capability word: `0x1B8018` is IPC, Memory, Driver, DeviceEnum, Mmio, Dma and Pio, and no Irq because the driver polls. The capsule runs with these bits plus any optional bit the spawn grants, as `install_caps` computes ([`src/security/capsule_manifest/verify/caps_bits.rs:45-47`](../../src/security/capsule_manifest/verify/caps_bits.rs#L45-L47 "install_caps")). On a boot mode without network, `caps` in the profile gate then takes the Network bit away (`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:48-55`).

A driver that prints to the serial console adds `CAPSULE_OPTIONAL_CAPS := 0x100`, the `Debug` bit, and its mirror asks for it with `serial_debug_cap`, which returns it only in a kernel built with `capsule-serial-debug` ([`src/capabilities/serial_debug.rs:41-50`](../../src/capabilities/serial_debug.rs#L41-L50 "serial_debug_cap")). Hardened and Air-Gapped images leave that feature out through `debugFeatures` ([`tools/nix/config.nix:76-91`](../../tools/nix/config.nix#L76-L91 "debugFeatures")). The shared start code prints its lines, such as those of `say_absent`, with `mk_debug` ([`userland/libc/src/debug.rs:24-32`](../../userland/libc/src/debug.rs#L24-L32 "mk_debug")), and the contract table admits `MkDebug` only with `Debug` ([`src/syscall/contract/cap_table/mk_device.rs:45`](../../src/syscall/contract/cap_table/mk_device.rs#L45 "MkDebug")), so a driver without the bit gives up without a line of its own on the console.

## 3. Finding the device

The id table is the two constants above, and `is_match` is the whole test: a PCI record with vendor 0x1AF4 and one of the two device ids ([`userland/capsule_driver_virtio_rng/src/discover/is_match.rs:19-23`](../../userland/capsule_driver_virtio_rng/src/discover/is_match.rs#L19-L23 "is_match")). `find_virtio_rng` asks for every class with `mk_device_list(0, ...)` into a buffer of `MAX_DEVICES` (128) records, and keeps the first match that has a usable register BAR ([`userland/capsule_driver_virtio_rng/src/discover/find.rs:24-52`](../../userland/capsule_driver_virtio_rng/src/discover/find.rs#L24-L52 "MAX_DEVICES")). A driver for a PCI class, such as NVMe, matches on `pci_class`, `pci_subclass` and `pci_progif` instead.

## 4. The start

`_start` checks for the device before it claims anything, then hands the attempts to the shared schedule ([`userland/capsule_driver_virtio_rng/src/main.rs:42-64`](../../userland/capsule_driver_virtio_rng/src/main.rs#L42-L64 "_start")):

```rust
#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    if heap_init().is_err() {
        mk_exit(1);
    }

    /*
     * The broker lists every PCI function before the first capsule starts:
     * with no virtio-rng there is nothing to wait for. Discovery used to be
     * retried with everything else for ten seconds of yields.
     */
    if discover::find_virtio_rng().is_none() {
        mk_exit(EXIT_ABSENT);
    }

    /*
     * A present device that will not come up is tried a bounded number of
     * times with a sleep between tries, each failed try releasing what it
     * claimed, and then given up on once, by name.
     */
    let Ok(mut driver) = bring_up(b"driver.virtio_rng", setup::run) else {
        mk_exit(EXIT_GAVE_UP);
    };
```

No device means `EXIT_ABSENT` (2) at once. A device that fails seven attempts means `EXIT_GAVE_UP` (6). After bring-up the driver asks for one `fill`; when it fails or returns only zero bytes, the driver resets the device with `quiesce` and exits 3 or 4 ([`userland/capsule_driver_virtio_rng/src/main.rs:63-68`](../../userland/capsule_driver_virtio_rng/src/main.rs#L63-L68 "fill")). Thirteen of the 27 driver capsules call `start_driver` instead, which does the discovery check and the schedule in one call ([`userland/libc/src/bringup/start.rs:27-33`](../../userland/libc/src/bringup/start.rs#L27-L33 "start_driver")).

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

## See also

- [Drivers](README.md)
- [Broker API](broker-api.md)
- [Manifests and capabilities](../userland/manifests-and-capabilities.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Make targets](../build/make-targets.md)
- [The hardware broker](../kernel/hardware-broker.md)
