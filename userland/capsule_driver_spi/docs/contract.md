# capsule_driver_spi: contracts and lifecycle

This page covers the microkernel contract, the interface contract, the wire
format, authority, privacy and persistence, the runtime lifecycle, the
failure model, state ownership, operating rules, and the current implemented
surface.

## Microkernel contract

- The device list (MkDeviceList) gives the candidates ([`discover.rs:27`](../src/discover.rs#L27 "device_list")); a claim and an MMIO map
  take one function and its BAR 0 ([`claim.rs:20`](../src/setup/claim.rs#L20 "mk_device_claim"), [`sequence.rs:21`](../src/setup/sequence.rs#L21 "mmio_map_into")).
- `ipc_recv_from` serves `service:4528:driver.spi0`; `ipc_reply` answers ([`run.rs:21`](../src/run.rs#L21 "ipc_recv_from"),
  [Capsule.mk](../Capsule.mk#L14 "CAPSULE_SERVICE_ENDPOINT")).
- `mk_pid_alive` asks whether the holder is still there ([`ops.rs:16-20`](../src/ops.rs#L16-L20 "OPEN")).

## Interface contract

NSPI version 1: the 20-byte host wire header with magic `NSPI`; the payload of a
reply starts with a 4-byte status ([`wire.rs:16-22`](../src/wire.rs#L16-L22 "NSPI")). TRANSFER, CLOSE and DOORBELL are the
holder alone (-1 otherwise, [`ops.rs:44`](../src/ops.rs#L44 "own")).

- `HEALTHCHECK` (1): 0 ([`ops.rs:39`](../src/ops.rs#L39 "OP_HEALTHCHECK")).
- `OPEN` (2): the reply is `device u16, 0, 0, input_clock u32, key u64` ([`doorbell.rs:25-31`](../src/doorbell.rs#L25-L31 "device")), the key
  being the broker device id of the claimed function with bit 63 set: the key the
  firmware serial-bus record and driver.gpio0 name this host by ([`sequence.rs:33`](../src/setup/sequence.rs#L33 "bit")). -16
  while a live client holds it ([`owner.rs:30-33`](../../capsule_driver_cdc_acm/src/acm/owner.rs#L30-L33 "OPEN")).
- `CLOSE` (3): 0 ([`ops.rs:45-48`](../src/ops.rs#L45-L48 "OP_CLOSE")).
- `TRANSFER` (4): `mode u8, 0, 0, 0, hz u32`, then 1 to 4000 bytes out:
  as many bytes in ([`ops.rs:49-55`](../src/ops.rs#L49-L55 "OP_TRANSFER"), [`bounds.rs:22`](../src/facts/bounds.rs#L22 "TRANSFER_MAX")). Mode 0 to 3 (bit 1 CPOL,
  bit 0 CPHA, [`settings.rs:16-18`](../src/core/settings.rs#L16-L18 "settings")). The bit clock is
  the fastest not above `hz`; a `hz` slower than the divider reaches is
  refused (-22), never run faster ([`transfer.rs:35-36`](../src/transfer.rs#L35-L36 "clock")). -110 when the core stops answering,
  -5 on an overrun or a chip select that would not move ([`exchange.rs:25-26`](../src/core/exchange.rs#L25-L26 "E_TIMEDOUT"),
  [`transfer.rs:42`](../src/transfer.rs#L42 "chip_select")).
- `DOORBELL` (5): `uid u16, pin u16`, the GpioInt line of the holder device; the reply is
  `present u32, rang u32` ([`ops.rs:56-59`](../src/ops.rs#L56-L59 "OP_DOORBELL"), [`doorbell.rs:34`](../src/doorbell.rs#L34 "present")). driver.gpio0 reports a line only to the
  claimant of its bus controller, so this driver drains gpio0 EVENTS
  (op 1) under its own key for the holder ([`doorbell.rs:17-20`](../src/doorbell.rs#L17-L20 "OPEN")), with the gpio0 client of
  driver.i2c_pci0, mounted ([`main.rs:33-35`](../src/main.rs#L33-L35 "gpio0")). `present` is 0 while gpio0 is absent or
  refuses; the holder then reads on its timer ([`events.rs:19-20`](../../capsule_driver_i2c_pci/src/gpio0/events.rs#L19-L20 "looked")).

## Wire format

As above; every field little-endian. To the hardware (as recalled,
unverified): SSCR0 0x00, SSCR1 0x04, SSSR 0x08,
SSDR 0x10 ([`ssp.rs:16-20`](../src/facts/ssp.rs#L16-L20 "SSP"), [`ssp.rs:54`](../src/facts/ssp.rs#L54 "SSDR")); the LPSS private block at 0x200 with RESETS +0x04,
chip-select control +0x24 and capabilities +0xFC ([`lpss.rs:24-38`](../src/facts/lpss.rs#L24-L38 "PRIV")). RESETS is written 0, then 0x3 ([`prove.rs:37-38`](../src/setup/prove.rs#L37-L38 "PRIV_RESETS")): the
function released and the integrated DMA (bit 2) kept in reset ([`lpss.rs:26-29`](../src/facts/lpss.rs#L26-L29 "function")).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x38018`: IPC, Memory, DeviceEnum, Driver, Mmio ([Capsule.mk](../Capsule.mk#L16-L18 "IPC")).
`CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build only ([Capsule.mk](../Capsule.mk#L19-L21 "Debug")). No Irq (polled),
Dma or Pio. The broker refuses every capsule the PCH flash controller (bus 0, device 31, function 5, whatever its id), any
device with a window in the decode window of the flash (the top 16 MiB below 4 GiB), and any map of that window
([`firmware_flash.rs:16-27`](../../../src/hardware/broker/firmware_flash.rs#L16-L27 "firmware")).

## Privacy and persistence

Bytes pass through unread ([`ops.rs:18`](../src/ops.rs#L18 "unread")).

## Runtime lifecycle

Spawned once, after the I2C host, and only where the broker lists a
function on the SPI id list; otherwise the kernel notes driver.spi and driver.spi_hid as not spawned
([`drivers_spi.rs:19-31`](../../../src/userspace/init/spawn_plan/drivers_spi.rs#L19-L31 "SPI"), [`spi_host.rs:17-21`](../../../src/hardware/inventory/spi_host.rs#L17-L21 "LPSS")).
It lists the Intel functions of the LPSS classes whose id is one of the SPI entries of Linux v6.12
intel-lpss-pci.c, Sunrise Point on, where the private block sits at 0x200 ([`ids.rs:17-22`](../src/ids.rs#L17-L22 "Intel")), skipping
those the driver.i2c_pci0 table names as I2C ([`main.rs:36-39`](../src/main.rs#L36-L39 "driver")); no other function of those classes is
ever claimed, reset or has its chip select written ([`discover.rs:16-21`](../src/discover.rs#L16-L21 "functions")). It claims each listed one
in turn, maps BAR 0, and keeps the first whose LPSS capabilities say SPI, giving the rest back
([`sequence.rs:16-17`](../src/setup/sequence.rs#L16-L17 "Bring")). A refused claim is tried again, three times a second apart
([`sequence.rs:40-48`](../src/setup/sequence.rs#L40-L48 "TRIES")). With no listed function it leaves as absent ([`main.rs:16-19`](../src/main.rs#L16-L19 "driver")).

## Failure model

A function whose capabilities do not say SPI, or whose chip select will
not hold, is given back ([`prove.rs:16-20`](../src/setup/prove.rs#L16-L20 "LPSS"), [`claim.rs:17-18`](../src/setup/claim.rs#L17-L18 "claim")). A transfer that
stalls ends with -110; chip select is deasserted and the core disabled after every transfer whatever happened
([`transfer.rs:16-19`](../src/transfer.rs#L16-L19 "transfer")). A holder the kernel says is gone is let go ([`run.rs:16-17`](../src/run.rs#L16-L17 "loop")).

## State ownership

The capsule owns its function claim and BAR mapping and the holder ([`claim.rs:17`](../src/setup/claim.rs#L17 "claim"), [`ops.rs:16-17`](../src/ops.rs#L16-L17 "OPEN")).

## Operating rules

The core is enabled only during a transfer. Chip select is in software
control, deasserted between transfers ([`transfer.rs:16-19`](../src/transfer.rs#L16-L19 "transfer"), [`prove.rs:18-20`](../src/setup/prove.rs#L18-L20 "chip")).
Frames move in lock step, one out for one in, so no FIFO can overrun ([`exchange.rs:16-18`](../src/core/exchange.rs#L16-L18 "full")).

## Current implemented surface

One SPI host, chip select 0, 8-bit Motorola frames, modes 0 to 3, up to
4000 bytes a transfer, polled ([`settings.rs:30-33`](../src/core/settings.rs#L30-L33 "Motorola"), [`bounds.rs:16-22`](../src/facts/bounds.rs#L16-L22 "polled")).
