# Driver capsules: USB, buses and platform

The 16 driver capsules that carry other drivers or serve the platform: the four USB host controllers, the USB hub walker and USB class drivers that are neither network, storage, input nor audio, the I2C, SPI and SMBus hosts, GPIO, the virtio entropy device, and the guest devices of Hyper-V and VirtualBox. A bus driver moves raw transfers to any device behind it, so the kernel holds each one to the drivers above it ([`src/services/registry/held_table.rs:32`](../../src/services/registry/held_table.rs#L32 "HELD")). Part of [Driver capsules and images](driver-capsules.md).

## The drivers

| Capsule | Device class | Feature | In `microkernel-full-gui` | README |
|---|---|---|---|---|
| `capsule_driver_xhci` | USB host: xHCI, USB 3 | [`Cargo.toml:310`](../../Cargo.toml#L310 "nonos-capsule-driver-xhci") | [`Cargo.toml:310`](../../Cargo.toml#L310 "nonos-capsule-driver-xhci") | [README](../../userland/capsule_driver_xhci/README.md) |
| `capsule_driver_ehci` | USB host: EHCI, USB 2.0 | [`Cargo.toml:360`](../../Cargo.toml#L360 "nonos-capsule-driver-ehci") | [`Cargo.toml:360`](../../Cargo.toml#L360 "nonos-capsule-driver-ehci") | [README](../../userland/capsule_driver_ehci/README.md) |
| `capsule_driver_ohci` | USB host: OHCI, USB 1.1 | [`Cargo.toml:359`](../../Cargo.toml#L359 "nonos-capsule-driver-ohci") | [`Cargo.toml:359`](../../Cargo.toml#L359 "nonos-capsule-driver-ohci") | [README](../../userland/capsule_driver_ohci/README.md) |
| `capsule_driver_uhci` | USB host: UHCI, USB 1.1 | [`Cargo.toml:358`](../../Cargo.toml#L358 "nonos-capsule-driver-uhci") | [`Cargo.toml:358`](../../Cargo.toml#L358 "nonos-capsule-driver-uhci") | [README](../../userland/capsule_driver_uhci/README.md) |
| `capsule_driver_usb_hub` | USB hubs | [`Cargo.toml:338`](../../Cargo.toml#L338 "nonos-capsule-driver-usb-hub") | [`Cargo.toml:338`](../../Cargo.toml#L338 "nonos-capsule-driver-usb-hub") | [README](../../userland/capsule_driver_usb_hub/README.md) |
| `capsule_driver_ccid` | USB smart-card reader (CCID) | [`Cargo.toml:342`](../../Cargo.toml#L342 "nonos-capsule-driver-ccid") | no | [README](../../userland/capsule_driver_ccid/README.md) |
| `capsule_driver_fido` | FIDO2 security key (CTAPHID) | [`Cargo.toml:343`](../../Cargo.toml#L343 "nonos-capsule-driver-fido") | no | [README](../../userland/capsule_driver_fido/README.md) |
| `capsule_driver_cdc_acm` | USB modem or serial (CDC ACM) | [`Cargo.toml:340`](../../Cargo.toml#L340 "nonos-capsule-driver-cdc-acm") | no | [README](../../userland/capsule_driver_cdc_acm/README.md) |
| `capsule_driver_uvc` | USB camera (UVC) | [`Cargo.toml:339`](../../Cargo.toml#L339 "nonos-capsule-driver-uvc") | no | [README](../../userland/capsule_driver_uvc/README.md) |
| `capsule_driver_i2c_pci` | Bus: DesignWare I2C controller | [`Cargo.toml:318`](../../Cargo.toml#L318 "nonos-capsule-driver-i2c-pci") | [`Cargo.toml:318`](../../Cargo.toml#L318 "nonos-capsule-driver-i2c-pci") | [README](../../userland/capsule_driver_i2c_pci/README.md) |
| `capsule_driver_spi` | Bus: Intel LPSS SPI host | [`Cargo.toml:344`](../../Cargo.toml#L344 "nonos-capsule-driver-spi") | no | [README](../../userland/capsule_driver_spi/README.md) |
| `capsule_driver_smbus` | Bus: Intel ICH and PCH SMBus host | [`Cargo.toml:357`](../../Cargo.toml#L357 "nonos-capsule-driver-smbus") | [`Cargo.toml:357`](../../Cargo.toml#L357 "nonos-capsule-driver-smbus") | [README](../../userland/capsule_driver_smbus/README.md) |
| `capsule_driver_gpio` | Platform: x86 GPIO controller | [`Cargo.toml:319`](../../Cargo.toml#L319 "nonos-capsule-driver-gpio") | no | [README](../../userland/capsule_driver_gpio/README.md) |
| `capsule_driver_virtio_rng` | Entropy: virtio | [`Cargo.toml:304`](../../Cargo.toml#L304 "nonos-capsule-driver-virtio-rng") | [`Cargo.toml:304`](../../Cargo.toml#L304 "nonos-capsule-driver-virtio-rng") | [README](../../userland/capsule_driver_virtio_rng/README.md) |
| `capsule_driver_vmbus` | Platform: Hyper-V VMBus | [`Cargo.toml:365`](../../Cargo.toml#L365 "nonos-capsule-driver-vmbus") | [`Cargo.toml:365`](../../Cargo.toml#L365 "nonos-capsule-driver-vmbus") | [README](../../userland/capsule_driver_vmbus/README.md) |
| `capsule_driver_vmmdev` | Platform: VirtualBox guest device | [`Cargo.toml:363`](../../Cargo.toml#L363 "nonos-capsule-driver-vmmdev") | [`Cargo.toml:363`](../../Cargo.toml#L363 "nonos-capsule-driver-vmmdev") | [README](../../userland/capsule_driver_vmmdev/README.md) |

Ten of the 16 are in `microkernel-full-gui`. `capsule_driver_gpio` has a feature that no profile names and sets `CAPSULE_NOT_IN_IMAGE` ([`userland/capsule_driver_gpio/Capsule.mk:30`](../../userland/capsule_driver_gpio/Capsule.mk#L30 "CAPSULE_NOT_IN_IMAGE")). CCID, FIDO, CDC ACM, UVC and the SPI host build only through their own profiles ([`Cargo.toml:935`](../../Cargo.toml#L935 "microkernel-driver-ccid"), [`Cargo.toml:945`](../../Cargo.toml#L945 "microkernel-driver-fido"), [`Cargo.toml:915`](../../Cargo.toml#L915 "microkernel-driver-cdc-acm"), [`Cargo.toml:905`](../../Cargo.toml#L905 "microkernel-driver-uvc"), [`Cargo.toml:955`](../../Cargo.toml#L955 "microkernel-driver-spi")).

## Who may reach them

| Endpoint | Who may send | Where |
|---|---|---|
| `driver.xhci0` | every USB class driver and the Bluetooth host | [`src/services/registry/held_table.rs:53`](../../src/services/registry/held_table.rs#L53 "XHCI_CLIENTS"), [`held_lists.rs:55`](../../src/services/registry/held_lists.rs#L55 "XHCI_CLIENTS") |
| `driver.ehci0`, `driver.ohci0`, `driver.uhci0` | the hub walker and every USB class driver | [`src/services/registry/held_table.rs:60-62`](../../src/services/registry/held_table.rs#L60-L62 "USB_CLIENTS") |
| `driver.i2c_pci0` | `driver.i2c_hid0`, `driver.i2c_hid1` | [`src/services/registry/held_table.rs:54`](../../src/services/registry/held_table.rs#L54 "driver.i2c_pci0") |
| `driver.spi0` | `driver.spi_hid0` | [`src/services/registry/held_table.rs:50`](../../src/services/registry/held_table.rs#L50 "driver.spi0") |
| `driver.gpio0` | `driver.i2c_pci0`, `driver.spi0` | [`src/services/registry/held_table.rs:66`](../../src/services/registry/held_table.rs#L66 "driver.gpio0") |
| `driver.cdc_acm0` | `app.terminal` | [`src/services/registry/held_table.rs:60`](../../src/services/registry/held_table.rs#L60 "driver.cdc_acm0") |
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
