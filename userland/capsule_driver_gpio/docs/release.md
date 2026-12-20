# capsule_driver_gpio: surface, wire, state and release

This page covers what the capsule implements today, its wire format and
state, the rules it runs by, its release target, evidence and checklist,
what it does not do, and how it is verified.

## Current implemented surface

- Claim and map of every ACPI GPIO controller record.
- The AMD FCH bank: arming, masking, pending pins with end of interrupt,
  levels and outputs (`nonos_gpio::amd`).
- Intel PCH controllers held with every pin refused until a published layout
  places their pads (F 46).
- `_AEI` pins listed and signalled through capsule_acpi GPIO_EVENT, a level
  pin masked while its method runs.
- Serial-bus devices' GpioInt pins queued for the holder of their bus
  controller, named by its broker device id (no capsule sees a PCI
  function numbers).
- EVENTS, WRITE and REARM, each answered only for the holder of the device.

## Wire format

Requests are an op byte and its arguments; replies begin with a 4-byte signed
status word, then the body. All multi-byte integers are little-endian.

## State ownership

`driver.gpio0` owns the GPIO controllers' pad interrupt configuration and the
routing of their pins. capsule_acpi owns the `_AEI` event methods; each
the driver of the device owns what its pin means.

## Operating rules

- Never guess where a pin is: refuse what the register model cannot place.
- Leave the mode of a pad and routing as firmware set them.
- Never write a status bit back as one by accident.
- Give a device events and outputs only to its holder.

## Release target

```text
GPIO controller -> driver.gpio0 -> capsule_acpi (_AEI) / device holders
```

## Release evidence

Release evidence requires signed capsule spawn on an AMD laptop, the lid or
power `_AEI` event running through capsule_acpi, and a touchpad GpioInt
delivered to the I2C driver as an event rather than read as a level.

## Release checklist

- Capsule builds with zero warnings; `gpio_proofs` pass.
- HELD lines admit `driver.gpio0` to capsule_acpi and its holders to it.
- The I2C driver gives up its own claim of the controller.

## Explicit non-goals today

Binding the interrupt line of the controller (the IOAPIC mode must honour the
`_CRS` polarity first), Intel pad placement, pin multiplexing, and GpioIo
outputs until a GpioIo record names their devices.

## Verification

- Build: `make -B nonos-mk-driver-gpio`
- Proofs: `userland/gpio_proofs`.
- Static gate: `bash nonos-ci/run-static-checks.sh`
