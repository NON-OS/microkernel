# nonos_gpio

`nonos_gpio` is the engine of the x86 GPIO controller driver: it arms firmware-named interrupt pins, splits the one shared interrupt of the controller into a delivery per owning device, masks a storming pin alone, and drives an output pin only for the holder of its device ([`lib.rs:18`](src/lib.rs#L18 "Controller")). `capsule_driver_gpio` maps the MMIO window and uses it; `gpio_proofs` drives register models of the AMD bank and Intel communities (their `Cargo.toml`). Pure: registers are reached only through a [`Window`](src/window.rs#L22 "Window") the caller gives.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Acpi["capsule_acpi SERIAL"] -->|pins and keys| Router["Router"]
    Irq["shared interrupt"] -->|pending pins| Router
    Router -->|one delivery| Owner["owning driver"]
    Router -->|over LIMIT| Masked["pin masked"]
    Router -->|reads and writes| Win["Window"]
    class Acpi ring3
    class Router ring3
    class Owner ring3
    class Irq ring0
    class Win ring0
    class Masked refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## How it works

- Pins come from the GpioInt and GpioIo descriptors in the SERIAL records of `capsule_acpi`; a pin bound to one owner is refused to another ([`router.rs:17`](src/router.rs#L17 "GpioInt")).
- The owner key is `DEVICE | broker device id`; a capsule never sees bus, device or function numbers ([`device_key.rs:17`](src/device_key.rs#L17 "key")).
- [`interrupt`](src/demux.rs#L41 "interrupt") clears each pending pin and delivers it to its owner; more than [`LIMIT`](src/storm.rs#L23 "LIMIT") 500 events in [`WINDOW_MS`](src/storm.rs#L22 "WINDOW_MS") 1000 ms masks that pin only, and only its owner unmasks it ([`rearm`](src/access.rs#L60 "rearm")).
- Intel arming leaves pad mode and routing as firmware set them and refuses a native-function pad or one with input disabled ([`intel.rs:21`](src/intel.rs#L21 "Arming")).

## What it holds

| File | Holds |
|---|---|
| [`src/controller.rs`](src/controller.rs#L35 "Controller") | the `Controller` trait every model implements |
| [`src/router.rs`](src/router.rs#L51 "Router") | pin ownership and binding |
| [`src/demux.rs`](src/demux.rs#L26 "Delivery") | the shared interrupt split into deliveries |
| [`src/access.rs`](src/access.rs#L33 "bind_output") | output binding, driving and unmasking |
| [`src/storm.rs`](src/storm.rs#L26 "Storm") | the storm counter |
| [`src/trigger.rs`](src/trigger.rs#L29 "Trigger") | edge or level, polarity (ACPI 6.5, 6.4.3.8.1) |
| [`src/amd.rs`](src/amd.rs#L27 "AmdBank"), `amd_io.rs`, `amd_bits.rs` | the AMD FCH bank |
| [`src/intel.rs`](src/intel.rs#L17 "Intel"), `intel_io.rs`, `intel_bits.rs`, `intel_layout.rs` | Intel PCH communities |
| [`src/serial_key.rs`](src/serial_key.rs#L44 "bus_key"), `device_key.rs` | the SERIAL record key |
| [`src/window.rs`](src/window.rs#L28 "update") | register window and masked update |

## Run it

```
cargo test --manifest-path userland/nonos_gpio/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; the controller models and properties are in `userland/gpio_proofs` (not run here).

## Limits

- The AMD and Intel register bits were recalled from vendor documents that could not be read and are marked unverified in the code ([`amd_bits.rs:21`](src/amd_bits.rs#L21 "unverified"), [`intel_bits.rs:19`](src/intel_bits.rs#L19 "unverified")).
- Intel pad placement comes from the caller; a pin it cannot place is refused.
