# Driver capsules: USB, buses and platform

The 16 driver capsules that carry other drivers or serve the platform: the four USB host controllers, the USB hub walker and USB class drivers that are neither network, storage, input nor audio, the I2C, SPI and SMBus hosts, GPIO, the virtio entropy device, and the guest devices of Hyper-V and VirtualBox. A bus driver moves raw transfers to any device behind it, so the kernel holds each one to the drivers above it ([`src/services/registry/held_table.rs:30`](../../src/services/registry/held_table.rs#L30 "HELD")). Part of [Driver capsules and images](driver-capsules.md).

## The drivers

| Capsule | Device class | Feature | In `microkernel-full-gui` | README |
|---|---|---|---|---|
| `capsule_driver_xhci` | USB host: xHCI, USB 3 | [`nonos-capsule-driver-xhci`](../../Cargo.toml#L300 "nonos-capsule-driver-xhci") | [yes, from `microkernel-desktop-offline`](../../Cargo.toml#L1183 "nonos-capsule-driver-xhci") | [README](../../userland/capsule_driver_xhci/README.md) |
| `capsule_driver_ehci` | USB host: EHCI, USB 2.0 | [`nonos-capsule-driver-ehci`](../../Cargo.toml#L348 "nonos-capsule-driver-ehci") | [yes](../../Cargo.toml#L1291 "nonos-capsule-driver-ehci") | [README](../../userland/capsule_driver_ehci/README.md) |
| `capsule_driver_ohci` | USB host: OHCI, USB 1.1 | [`nonos-capsule-driver-ohci`](../../Cargo.toml#L347 "nonos-capsule-driver-ohci") | [yes](../../Cargo.toml#L1290 "nonos-capsule-driver-ohci") | [README](../../userland/capsule_driver_ohci/README.md) |
| `capsule_driver_uhci` | USB host: UHCI, USB 1.1 | [`nonos-capsule-driver-uhci`](../../Cargo.toml#L346 "nonos-capsule-driver-uhci") | [yes](../../Cargo.toml#L1289 "nonos-capsule-driver-uhci") | [README](../../userland/capsule_driver_uhci/README.md) |
| `capsule_driver_usb_hub` | USB hubs | [`nonos-capsule-driver-usb-hub`](../../Cargo.toml#L328 "nonos-capsule-driver-usb-hub") | [yes](../../Cargo.toml#L1292 "nonos-capsule-driver-usb-hub") | [README](../../userland/capsule_driver_usb_hub/README.md) |
| `capsule_driver_ccid` | USB smart-card reader (CCID) | [`nonos-capsule-driver-ccid`](../../Cargo.toml#L332 "nonos-capsule-driver-ccid") | no | [README](../../userland/capsule_driver_ccid/README.md) |
| `capsule_driver_fido` | FIDO2 security key (CTAPHID) | [`nonos-capsule-driver-fido`](../../Cargo.toml#L333 "nonos-capsule-driver-fido") | no | [README](../../userland/capsule_driver_fido/README.md) |
| `capsule_driver_cdc_acm` | USB modem or serial (CDC ACM) | [`nonos-capsule-driver-cdc-acm`](../../Cargo.toml#L330 "nonos-capsule-driver-cdc-acm") | no | [README](../../userland/capsule_driver_cdc_acm/README.md) |
| `capsule_driver_uvc` | USB camera (UVC) | [`nonos-capsule-driver-uvc`](../../Cargo.toml#L329 "nonos-capsule-driver-uvc") | no | [README](../../userland/capsule_driver_uvc/README.md) |
| `capsule_driver_i2c_pci` | Bus: DesignWare I2C controller | [`nonos-capsule-driver-i2c-pci`](../../Cargo.toml#L308 "nonos-capsule-driver-i2c-pci") | [yes](../../Cargo.toml#L1318 "nonos-capsule-driver-i2c-pci") | [README](../../userland/capsule_driver_i2c_pci/README.md) |
| `capsule_driver_spi` | Bus: Intel LPSS SPI host | [`nonos-capsule-driver-spi`](../../Cargo.toml#L334 "nonos-capsule-driver-spi") | no | [README](../../userland/capsule_driver_spi/README.md) |
| `capsule_driver_smbus` | Bus: Intel ICH and PCH SMBus host | [`nonos-capsule-driver-smbus`](../../Cargo.toml#L345 "nonos-capsule-driver-smbus") | [yes](../../Cargo.toml#L1286 "nonos-capsule-driver-smbus") | [README](../../userland/capsule_driver_smbus/README.md) |
| `capsule_driver_gpio` | Platform: x86 GPIO controller | [`nonos-capsule-driver-gpio`](../../Cargo.toml#L309 "nonos-capsule-driver-gpio") | no | [README](../../userland/capsule_driver_gpio/README.md) |
| `capsule_driver_virtio_rng` | Entropy: virtio | [`nonos-capsule-driver-virtio-rng`](../../Cargo.toml#L294 "nonos-capsule-driver-virtio-rng") | [yes, from `microkernel-desktop-offline`](../../Cargo.toml#L1176 "nonos-capsule-driver-virtio-rng") | [README](../../userland/capsule_driver_virtio_rng/README.md) |
| `capsule_driver_vmbus` | Platform: Hyper-V VMBus | [`nonos-capsule-driver-vmbus`](../../Cargo.toml#L353 "nonos-capsule-driver-vmbus") | [yes](../../Cargo.toml#L1311 "nonos-capsule-driver-vmbus") | [README](../../userland/capsule_driver_vmbus/README.md) |
| `capsule_driver_vmmdev` | Platform: VirtualBox guest device | [`nonos-capsule-driver-vmmdev`](../../Cargo.toml#L351 "nonos-capsule-driver-vmmdev") | [yes](../../Cargo.toml#L1309 "nonos-capsule-driver-vmmdev") | [README](../../userland/capsule_driver_vmmdev/README.md) |

Ten of the 16 are in `microkernel-full-gui`. `capsule_driver_gpio` has a feature that no profile names and sets `CAPSULE_NOT_IN_IMAGE` ([`userland/capsule_driver_gpio/Capsule.mk:28`](../../userland/capsule_driver_gpio/Capsule.mk#L28 "CAPSULE_NOT_IN_IMAGE")). CCID, FIDO, CDC ACM, UVC and the SPI host build only through their own profiles ([`Cargo.toml:910`](../../Cargo.toml#L910 "microkernel-driver-ccid"), [`Cargo.toml:920`](../../Cargo.toml#L920 "microkernel-driver-fido"), [`Cargo.toml:890`](../../Cargo.toml#L890 "microkernel-driver-cdc-acm"), [`Cargo.toml:880`](../../Cargo.toml#L880 "microkernel-driver-uvc"), [`Cargo.toml:930`](../../Cargo.toml#L930 "microkernel-driver-spi")).

## Who may reach them

| Endpoint | Who may send | Where |
|---|---|---|
| `driver.xhci0` | every USB class driver and the Bluetooth host | [`held_table.rs:47`](../../src/services/registry/held_table.rs#L47 "XHCI_CLIENTS"), [`held_lists.rs:55`](../../src/services/registry/held_lists.rs#L55 "XHCI_CLIENTS") |
| `driver.ehci0`, `driver.ohci0`, `driver.uhci0` | the hub walker and every USB class driver | [`held_table.rs:54-56`](../../src/services/registry/held_table.rs#L54-L56 "USB_CLIENTS") |
| `driver.i2c_pci0` | `driver.i2c_hid0` | [`held_table.rs:48`](../../src/services/registry/held_table.rs#L48 "driver.i2c_pci0") |
| `driver.spi0` | `driver.spi_hid0` | [`held_table.rs:45`](../../src/services/registry/held_table.rs#L45 "driver.spi0") |
| `driver.gpio0` | `driver.i2c_pci0`, `driver.spi0` | [`held_table.rs:59`](../../src/services/registry/held_table.rs#L59 "driver.gpio0") |
| `driver.cdc_acm0` | `app.terminal` | [`held_table.rs:53`](../../src/services/registry/held_table.rs#L53 "driver.cdc_acm0") |
| hub walker, CCID, FIDO, SMBus, VMBus, VMMDev, virtio-rng | no capsule | [`held_table.rs:36-44`](../../src/services/registry/held_table.rs#L36-L44 "KERNEL_ONLY") |

The class drivers look the hosts up in the order of `USB_HOSTS`, xHCI first, and keep the first that answers ([`src/services/registry/usb_hosts.rs:29-30`](../../src/services/registry/usb_hosts.rs#L29-L30 "USB_HOSTS")). The camera is not held; it gates capture in the driver, as the host test records in `GATED_IN_USB` ([`userland/kernel_proofs/src/ipc_held_tests/classified.rs:30`](../../userland/kernel_proofs/src/ipc_held_tests/classified.rs#L30 "GATED_IN_USB")). The EHCI, OHCI and UHCI spawns start only when the boot scan found that controller ([`drivers_usb_hosts.rs:46`](../../src/userspace/init/spawn_plan/drivers_usb_hosts.rs#L46 "UsbEhci"), [`drivers_usb_companions.rs:31`](../../src/userspace/init/spawn_plan/drivers_usb_companions.rs#L31 "UsbOhci"), [`drivers_usb_companions.rs:47`](../../src/userspace/init/spawn_plan/drivers_usb_companions.rs#L47 "UsbUhci")). [USB and the xHCI host controller](usb/README.md) and [Platform](platform.md) cover these drivers.

## Limits

- CCID and FIDO are held to no capsule: a smart card or security key signs for whoever reaches it, and the project has not named who may ([`src/services/registry/held_lists.rs:23-25`](../../src/services/registry/held_lists.rs#L23-L25 "names")).
- The SMBus host has no driver above it yet, so it too is held to no capsule ([`held_lists.rs:21-23`](../../src/services/registry/held_lists.rs#L21-L23 "SMBus")).
- [Drivers](README.md#what-is-not-supported) says NONOS has no EHCI, OHCI or UHCI host driver; the three capsules above are in `microkernel-full-gui`.

## Check it yourself

```
grep -n 'USB_HOSTS\|XHCI_CLIENTS\|USB_CLIENTS\|KERNEL_ONLY' src/services/registry/held_table.rs
grep -n 'driver\.' src/services/registry/usb_hosts.rs
sed -n '/^microkernel-full-gui = \[/,/^\]/p' Cargo.toml | grep -E 'hci|usb-hub|smbus|vmbus|vmmdev|i2c-pci'
```
