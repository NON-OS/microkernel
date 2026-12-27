# I2C-HID touchpads: a pad with no address

What happens when the firmware does not say where the touchpad is: the
sweep of the controller, and the probe of the HID driver, which reaches only
the address the controller bound. The rest of the search is in [finding the
pad](i2c-hid-finding.md).

## The sweep of the controller

The Intel reference firmware declares its pad as TPD0 with
I2cSerialBusV2(0x0000, ...) and patches the address in from NVS in its `_INI`
method, which the kernel cannot run, so the record names the controller and
no more. On that controller alone, `driver.i2c_pci0` reads the three
addresses touchpads commonly ship at, 0x15 (ELAN), 0x2C (Synaptics) and 0x10
(ALPS), one byte each and in that order, which writes nothing to the device,
not even a register pointer (`sweep`,
[`userland/capsule_driver_i2c_pci/src/setup/sequence/sweep.rs:44-51`](../../../userland/capsule_driver_i2c_pci/src/setup/sequence/sweep.rs#L44-L51 "sweep")). A bus
that faults ends the sweep there.

The first device that answers is bound and joins the reach whether it is a
pad or not: one byte cannot tell, `OP_ACPI_HID` names it, and
`driver.i2c_hid0` writes its descriptor register and reads it back on every
probe until a pad answers. No address after it is touched, and the sweep
tries none where boards put something else: GPIO expanders of the PCA9555
kind (0x20, 0x24), whose interrupt latch a read clears and whose lines a
write can turn into outputs; thermal sensors of the LM75 kind (0x4B, 0x4C),
whose configuration register the HID register pointer 01 00 would write; and
0x38, where FocalTech touchscreens sit with their address declared.

A pad at any other address, or one that does not acknowledge a plain read
(the notes of the descriptor probe say some ELAN parts do not), is not found this
way. Once the kernel evaluates the `_CRS` I2cSerialBus resource of the pad (K13 in
the plan), the declaration carries the real address and
the sweep goes. `sweep_tests` and `sweep_neighbour_tests` in
`i2c_transfer_proofs`, and `bystander_tests` in `i2c_hid_proofs`, prove it.

## The scan of the HID driver

`driver.i2c_hid0` scans no address. It asks the controller through
`OP_ACPI_HID` which device it bound and probes that address alone, at the
declared descriptor register and then at 0x0001 and 0x0020
(`FALLBACK_DESC_REGS`,
[`userland/capsule_driver_i2c_hid/src/hid/probe/direct.rs:23-39`](../../../userland/capsule_driver_i2c_hid/src/hid/probe/direct.rs#L23-L39 "FALLBACK_DESC_REGS"));
the controller refuses every address it has not put in reach. When
`PROBE_WINDOW_MS` (30 s) has passed from the first probe with no pad to drive,
the driver puts a device that answered back to sleep, writes one console line
saying that no touchpad came up on the I2C bus yet, and goes on asking, less
often each time and once a minute at the least (`reprobe`,
[`userland/capsule_driver_i2c_hid/src/setup/run.rs:45-63`](../../../userland/capsule_driver_i2c_hid/src/setup/run.rs#L45-L63 "reprobe")).

## See also

- [I2C-HID touchpads](i2c-hid.md)
- [I2C-HID touchpads: finding the pad](i2c-hid-finding.md)
- [I2C-HID touchpads: authority, limits and checks](i2c-hid-limits.md)
