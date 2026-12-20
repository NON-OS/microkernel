# capsule_acpi: SERIAL and DEVICE_POWER

This page continues [the interface contract](interface.md) with the ops for
serial-bus devices and device power states.

- SERIAL (9, index): one device on an I2C, SPI or UART bus, from the
  evaluated tables (_STA, then _CRS, _DSM and _DSD, after _INI): bus kind,
  address or chip select, speed, the HID-over-I2C descriptor register from
  _DSM function 1, the GpioInt pin or GSI with its trigger, polarity and
  wake, the bus and GPIO controllers' _UID and paths, the bus
  the key of the controller (1 << 63 | its broker device id, for a PCI function
  and a platform controller alike; the `_ADR` slot is all ones, since no
  capsule is given a function numbers), the SPI connection data
  bits, clock phase and polarity and wire mode (SpiSerialBusV2; one with
  a reserved value is refused), for a PNP0C51 device HID over SPI _DSM
  facts (report addresses, opcodes, flags; only the documented functions
  its function 0 offers), and the count of such devices. Layout in
  `userland/capsule_acpi/src/serial/wire.rs` and `userland/capsule_acpi/src/serial/wire_spi.rs`. Answered to
  `driver.i2c_pci0`, `driver.i2c_hid0`, `driver.gpio0` and
  `driver.spi_hid0`. Each device is
  logged at start on one `[ACPI] serial` line. The HID-over-SPI bytes are
  zero for any reader but `driver.spi_hid0`.
- DEVICE_POWER (10, verb, state, device id): a device D-state (ACPI
  6.5, chapter 7), a PCI function or an ACPI-bus device. Any caller the
  port admits may read it; only the pid holding the claim of the device (asked
  of the kernel through `MkAcpiFunctionOf`, or `MkAcpiDeviceName` for an
  ACPI-bus device, found by its path or its `_HID` and `_UID`) may move it. A move turns the new state power
  resources on in ResourceOrder, runs _PSx, then gives the old state
  back; a fault undoes the move. D1 and D2 need _PSx or _PRx; a device in
  a low-power state goes back to D0 first. The fans and the devices
  share one power-resource count. A driver sets D0 after its claim, which
  powers up a device firmware left off. A PCI function moved to D0 from
  D3hot or D3cold is answered only once it may be touched: 10 ms from
  D3hot, 100 ms from D3cold (a reset), or less when its host bridge
  function 9 says so; never more (`userland/capsule_acpi/src/dpower/ready.rs`). The same
  selector covers D1 (none) and D2 (200 us). A PCI function is moved only
  for the holder of its claim. D3cold is refused (ELOSES, -95) until the bridge
  and the link above it are handled too. D3hot without No_Soft_Reset is
  allowed only while the kernel offers `MkAcpiRestoreFunction` (asked once
  at the first move), which puts a claimed function BARs back
  after any move into D0 from D3, before the holder is answered; ELOSES if
  a BAR would not stick and the kernel released the claim. Without the call such a D3hot is refused too. Decoding and bus
  mastering are the driver to turn back on after the reset
  (`userland/capsule_acpi/src/dpower/keep.rs`). Layout in `userland/capsule_acpi/src/dpower/wire.rs`.
  Its holder may also arm the device to wake while the system runs
  (verbs 2 and 3, runtime wake): `_PRW` power resources taken through
  the shared pool, `_DSW(1, 0, D)` or `_PSW(1)`, then the wake GPE
  enabled, served by firmware `_Lxx` or `_Exx`. A target deeper than
  `_S0W` (D3hot when there is no `_S0W`) is refused, and so is an event
  firmware gave no method. Nothing is armed by default. Each
  Notify(device, 2) is counted, and only the holder that armed it is
  told the count, after the path in its replies. A device whose claim
  is released, or whose holder exits, has its wake disarmed within 2 s,
  newest armed first; one that departs has it dropped at once, with no
  method run on the device that left.
  Verb 4, a get like verb 0, adds the sleep facts of the device, read and
  never armed: `_S0W`, `_S3D`, `_S4D`, `_S3W`, `_S4W` and `_PRW`
  deepest sleeping state, one byte each, 0xFF where it has none.
  At boot, a device the tables describe under a PCI root (present and
  enabled by _STA, with _PS0 or _PR0, its _ADR reached only through real
  PCI-to-PCI bridges) whose function reads all ones gets its D0 and one
  `MkPciProbeFunction`: the kernel reads that function and adds it to the
  device table if it answers. One that does not is put back to D3cold at
  once; one no driver has claimed a minute after start is too.
