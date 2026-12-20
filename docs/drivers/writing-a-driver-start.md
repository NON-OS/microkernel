# Writing a driver: steps 1 to 4

This page covers the crate, the manifest, finding the device and the start
of the driver.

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

- `CAPSULE_SLUG` names the make targets. The include turns it into `NONOS_CAPSULE_RULES`: `nonos-mk-driver-virtio-rng` builds the ELF, `nonos-mk-driver-virtio-rng-sign` signs it ([`nonos-mk/capsule.mk:221-223`](../../nonos-mk/capsule.mk#L221-L223 "NONOS_CAPSULE_RULES"), [`nonos-mk/capsule.mk:374`](../../nonos-mk/capsule.mk#L374 "CAPSULE_SLUG")). The include refuses a manifest that leaves out `CAPSULE_SLUG` or any other required variable ([`nonos-mk/capsule.mk:28-55`](../../nonos-mk/capsule.mk#L28-L55 "CAPSULE_SLUG")).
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

No device means `EXIT_ABSENT` (2) at once. A device that fails seven attempts means `EXIT_GAVE_UP` (6). After bring-up the driver asks for one `fill`; when it fails or returns only zero bytes, the driver resets the device with `quiesce` and exits 3 or 4 ([`userland/capsule_driver_virtio_rng/src/main.rs:63-68`](../../userland/capsule_driver_virtio_rng/src/main.rs#L63-L68 "fill")). 41 of the 67 driver capsules call `start_driver` instead, which does the discovery check and the schedule in one call ([`userland/libc/src/bringup/start.rs:27-33`](../../userland/libc/src/bringup/start.rs#L27-L33 "start_driver")).
