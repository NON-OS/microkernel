# I2C-HID touchpads: finding the pad

How the touchpads ACPI declares are registered, which controller and which
addresses `driver.i2c_pci0` settles on, and how `driver.i2c_hid0` finds the pad.
Which controllers are driven: [controllers](i2c-hid-controllers.md).

## Finding the touchpad

The kernel walks the ACPI tables for HID-over-I2C devices: a `_HID` or `_CID` of
PNP0C50 or ACPI0C50, or a `_HID` that starts with the prefix of a touchpad vendor
(`parse_hid_devices`, [`src/arch/x86_64/acpi/devices/i2c/parse.rs:35`](../../../src/arch/x86_64/acpi/devices/i2c/parse.rs#L35 "parse_hid_devices")). It
registers touchpads first and leaves touchscreens out (`register_acpi_i2c`,
[`src/hardware/broker/acpi_i2c/register.rs:41-56`](../../../src/hardware/broker/acpi_i2c/register.rs#L41-L56 "register_acpi_i2c")). Known touchpad and
touchscreen ids are listed in `TOUCHPAD_HIDS` and `TOUCHSCREEN_HIDS`
([`src/arch/x86_64/acpi/devices/i2c/hids.rs:54-81`](../../../src/arch/x86_64/acpi/devices/i2c/hids.rs#L54-L81 "TOUCHSCREEN_HIDS")). For each touchpad the kernel
writes one line to the boot console with its id, bus, address, speed and
interrupt, and a warning when the pad uses 10-bit addressing, which NONOS does
not support (`report`, [`src/hardware/broker/acpi_i2c/report.rs:32-74`](../../../src/hardware/broker/acpi_i2c/report.rs#L32-L74 "report")).

`driver.i2c_pci0` then picks the controller and the reach (`run`,
[`userland/capsule_driver_i2c_pci/src/setup/sequence/run.rs:36-91`](../../../userland/capsule_driver_i2c_pci/src/setup/sequence/run.rs#L36-L91 "run")):

1. Controllers that a declared touchpad names are tried first (`probe_order`,
   [`userland/capsule_driver_i2c_pci/src/setup/sequence/order.rs:33-49`](../../../userland/capsule_driver_i2c_pci/src/setup/sequence/order.rs#L33-L49 "probe_order")).
2. On each, every declared 7-bit address is asked for its HID descriptor, at the
   declared register, then 0x0001 and 0x0020 (`probe_hid`,
   [`userland/capsule_driver_i2c_pci/src/transaction/engine/probe_hid.rs:43`](../../../userland/capsule_driver_i2c_pci/src/transaction/engine/probe_hid.rs#L43 "probe_hid")).
   The first controller whose bus returns one is kept, with that address in
   reach and each other declared there that returns its descriptor too.
3. Failing that, a controller where a declared device only acknowledged, then
   the controller the firmware named, then the first that comes up. Until a
   device returns its descriptor, every pad declared on that controller, or on
   none, stays in reach, so the pad multi-SKU firmware declares second is
   reachable once it wakes; an address declared twice carries the register of
   the declaration bound, which `OP_ACPI_HID` answers (`settle`,
   [`userland/capsule_driver_i2c_pci/src/setup/sequence/settle.rs:55-92`](../../../userland/capsule_driver_i2c_pci/src/setup/sequence/settle.rs#L55-L92 "settle")). On
   the last resort, the first controller that comes up when none the firmware
   named does, nothing is bound and every declared address is in reach,
   whichever controller its declaration names (`declared`,
   [`userland/capsule_driver_i2c_pci/src/setup/sequence/order.rs:26-28`](../../../userland/capsule_driver_i2c_pci/src/setup/sequence/order.rs#L26-L28 "declared");
   [`userland/capsule_driver_i2c_pci/src/setup/sequence/run.rs:85-86`](../../../userland/capsule_driver_i2c_pci/src/setup/sequence/run.rs#L85-L86 "declared")). The
   first time a client then writes exactly the HID descriptor register declared
   for one of those addresses and reads a valid HID descriptor back
   (wHIDDescLength 30, bcdVersion 1.00) through `OP_TRANSFER`, that client
   holds that address alone; a read never widens its reach
   (`answered`,
   [`userland/capsule_driver_i2c_pci/src/transaction/types/narrow.rs:35-40`](../../../userland/capsule_driver_i2c_pci/src/transaction/types/narrow.rs#L35-L40 "answered")).
   Each client has a seat of its own on the bus, so a touchpad driver and a
   keyboard driver never reach each other's device (`reach`,
   [`userland/capsule_driver_i2c_pci/src/transaction/types/seat.rs:95`](../../../userland/capsule_driver_i2c_pci/src/transaction/types/seat.rs#L95 "reach")).
   A device the HID driver will not drive, a sensor hub, it gives back with
   `OP_REFUSE_HID`: that address leaves the reach for the session, and the
   devices declared on the controller at the bind that are left come back in
   reach, so a touchpad beside it is still named (`without`,
   [`userland/capsule_driver_i2c_pci/src/transaction/types/refuse.rs:28`](../../../userland/capsule_driver_i2c_pci/src/transaction/types/refuse.rs#L28 "without")).
4. A declaration with address 0, as the Intel reference firmware writes its
   TPD0, names its controller and nothing else. There, and only there, the
   sweep reads 0x15, 0x2C and 0x10, those three alone, one byte each, and binds
   the first device that answers even if it is not a pad. Once the kernel
   evaluates `_CRS` for the pad, the sweep goes: [a pad with no
   address](i2c-hid-sweep.md).
5. With nothing declared, nothing on the bus is probed and nothing is in reach.
6. Every other controller that a declared device with an address names is
   brought up and bound the same way, up to four in all (`also_named`,
   [`userland/capsule_driver_i2c_pci/src/setup/sequence/order.rs:56`](../../../userland/capsule_driver_i2c_pci/src/setup/sequence/order.rs#L56 "also_named")).
   A client's requests go to the bus it sits on while it reaches something
   there, else to the bus where it would reach a device, the one with the
   fewest clients first, so a touchpad and a keyboard on two controllers are
   each driven on their own (`bus_for`,
   [`userland/capsule_driver_i2c_pci/src/server/route.rs:31`](../../../userland/capsule_driver_i2c_pci/src/server/route.rs#L31 "bus_for")).

The bus runs in fast mode unless a device on it declared a lower speed
(`standard_mode`,
[`userland/capsule_driver_i2c_pci/src/setup/sequence/order.rs:50-52`](../../../userland/capsule_driver_i2c_pci/src/setup/sequence/order.rs#L50-L52 "standard_mode")).

`driver.i2c_hid0` asks for the address setup bound (`OP_ACPI_HID`, `handle`,
[`userland/capsule_driver_i2c_pci/src/server/handlers/acpi_hid.rs:35-48`](../../../userland/capsule_driver_i2c_pci/src/server/handlers/acpi_hid.rs#L35-L48 "handle")) and
probes it (`reprobe`, [`userland/capsule_driver_i2c_hid/src/setup/run.rs:45-53`](../../../userland/capsule_driver_i2c_hid/src/setup/run.rs#L45-L53 "reprobe")).
When there is none, or no descriptor answers there, it scans the addresses in
reach ([a pad with no address](i2c-hid-sweep.md#the-scan-of-the-hid-driver)).

## See also

- [I2C-HID touchpads](i2c-hid.md)
- [I2C-HID touchpads: controllers](i2c-hid-controllers.md)
- [I2C-HID touchpads: a pad with no address](i2c-hid-sweep.md)
- [I2C-HID touchpads: the pad](i2c-hid-pad.md)
