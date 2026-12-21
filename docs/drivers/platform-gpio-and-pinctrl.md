# Platform: GPIO and pinctrl

Part of [Platform](platform.md).

## GPIO and pinctrl

An I2C-HID touchpad signals a waiting report on its GpioInt line. `driver.gpio0`
owns the GPIO controller and arms the pin with the trigger and polarity the
firmware gives. The I2C controller driver drains the events of its own device
from `driver.gpio0` and learns whether the line rang since the last look; while
`driver.gpio0` is absent or refuses, the HID driver stays on its timer
([`userland/capsule_driver_i2c_pci/src/gpio0/events.rs:36-48`](../../userland/capsule_driver_i2c_pci/src/gpio0/events.rs#L36-L48 "look")).
The I2C controller driver writes no GPIO register.

The kernel registers each GPIO controller ACPI declares with
`register_acpi_gpio`, as a `GPIO_CTRL` record with one BAR per community window
([`src/hardware/broker/acpi_gpio/register.rs:31-49`](../../src/hardware/broker/acpi_gpio/register.rs#L31-L49 "register_acpi_gpio"),
`src/hardware/broker/class.rs:39-42`). When no fixed window can be read from
`_CRS`, as on Sunrise Point and later where firmware patches the windows in at
run time, `register_acpi_gpio` computes them with `community_window` from
SBREG_BAR and the port id of each community
(`src/hardware/broker/acpi_gpio/register.rs:36-47`,
[`src/hardware/broker/acpi_gpio/p2sb.rs:40-44`](../../src/hardware/broker/acpi_gpio/p2sb.rs#L40-L44 "sbreg_bar")). `sbreg_bar` reads
it from the P2SB bridge at 00:1f.1, unhiding the bridge and hiding it again,
before any capsule can reach configuration space
(`src/hardware/broker/acpi_gpio/p2sb.rs:17-66`).

The controllers whose pins are placed:

| Controllers | ACPI ids | Source |
|---|---|---|
| AMD FCH GPIO bank | AMD0030, AMDI0030, AMDI0031, AMDI0033 | `userland/nonos_pinctrl/src/controller.rs` |

No Intel PCH controller has placed pins, Broxton, Apollo Lake and Gemini Lake
included: `driver.gpio0` holds such a controller and refuses every pin on it
([`userland/capsule_driver_gpio/src/ctl.rs:37-48`](../../userland/capsule_driver_gpio/src/ctl.rs#L37-L48 "unplaced")).

The Intel pad layouts from Sunrise Point on were dropped in the originality
audit (F 46): every table had been transcribed from the
source of another operating system rather than from a published datasheet. `LAYOUTS` is empty until a
layout is derived from the Intel PCH datasheet and cited by section
(`userland/nonos_pinctrl/src/layouts.rs`), so on those chipsets a firmware pin
is refused, never guessed, and the touchpad driver reads on a timer. `AMD_IDS`
lists the AMD bank (`userland/nonos_pinctrl/src/controller.rs`). The register
facts the crate keeps are recalled from the Intel and the AMD published documents
and marked unverified. `nonos_pinctrl` itself touches no register: it turns a
firmware pin number into the place its level is read.

`driver.i2c_pci0` answers the touchpad driver doorbell request in `handle`
with two words, whether a line is mapped and whether it is asserted now
(`userland/capsule_driver_i2c_pci/src/server/handlers/doorbell.rs:17-52`).
Without a mapped layout, I2C-HID reads the pad on a timer. At this commit
On 2026-12-21 `pinctrl_proofs` passed 8 tests over the controller ids, pin resolution on a
synthetic layout and the register arithmetic, `acpi_aml_proofs` 104 and
`i2c_pci_proofs` 55. [I2C-HID
touchpads](input/i2c-hid.md) covers the touchpad.

## What is not supported

- An AML interpreter, and with it battery level, lid events, a control-method
  power button, thermal zones and backlight control through ACPI.
- Shutting down from the desktop.
- Routing a GPIO interrupt on a booted machine: `nonos_gpio` has a router, tested in `gpio_proofs` against register models only ([router_tests.rs](../../userland/gpio_proofs/src/router_tests.rs)).

## See also

- [Drivers](README.md)
- [Broker API](broker-api.md)
- [Input drivers](input/README.md)
- [Audio](audio.md)
- [IOMMU](../kernel/iommu.md)
- [Scheduler and SMP](../kernel/scheduler-and-smp.md)
- [PCI and ACPI](../kernel/pci-and-acpi.md)
- [Measured boot and the TPM](../security/measured-boot-and-tpm.md)
- [Support matrix](../hardware/MATRIX.md)
