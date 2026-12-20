# capsule_driver_gpio

Status: not in the image. The capsule builds and its host proofs pass, but its wire was never checked against the client and it has no catalogue entry or seal yet, so no profile ships it.

## Role

`capsule_driver_gpio` is the x86 GPIO controller capsule (`driver.gpio0`).
It claims the GPIO controllers the kernel published from ACPI, maps their
windows, arms the `_AEI` pins and the serial-bus devices' `GpioInt` pins as
firmware describes them, and takes the controller pending pins apart:

```text
GPIO controller (AMD FCH bank; Intel PCH communities held, pins refused)
        |
        v
driver.gpio0 -- _AEI pin --> capsule_acpi (GPIO_EVENT SIGNAL)
             -- device pin --> queued for the holder of that device (EVENTS)
```

The engine (register models, router, storm masking) is `nonos_gpio`, proven
in `gpio_proofs` against controller models.

## Parts

- [The microkernel and interface contracts, authority, privacy, lifecycle and failures](docs/contract.md)
- [The implemented surface, wire format, state, operating rules, release and verification](docs/release.md)
