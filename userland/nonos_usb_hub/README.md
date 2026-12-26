# nonos_usb_hub

`nonos_usb_hub` is the USB hub class (USB 2.0 chapter 11, USB 3.2 chapter 10): the hub descriptor and ports, bringing a port device up one step at a time, where a device below a hub sits, and the walk that brings up and forgets the devices on hub ports ([`lib.rs:16`](src/lib.rs#L16 "hub")). It reaches the controller, clock and log only through [`Host`](src/host.rs#L39 "Host"), and leaves binding to the caller through [`Classes`](src/classes.rs#L25 "Classes"). Its user is `driver.usb_hub0` (`capsule_driver_usb_hub`), with `usb_hub_proofs`, `uhci_proofs`, `ehci_proofs` and `ohci_proofs` on the host (their `Cargo.toml`).

## How it works

- Every wait is a deadline, not a sleep, so other hubs are looked at between steps: debounce [`DEBOUNCE_MS`](src/timing.rs#L22 "DEBOUNCE_MS") 100, reset timeout 800 ms, recovery 10 ms ([`bringup.rs:19`](src/bringup.rs#L19 "debounce")). The power-good wait, up to 510 ms, is a deadline too ([`power.rs:18`](src/power.rs#L18 "ready_ms")).
- A port is tried at most [`TRIES_PER_MINUTE`](src/budget.rs#L22 "TRIES_PER_MINUTE") 3 in any minute, counted across disconnects, so a flapping or hostile hub cannot make the driver reset without end ([`budget.rs:18`](src/budget.rs#L18 "TRIES_PER_MINUTE")).
- One port of a host is reset at a time, since a device fresh off reset answers at address 0 ([`step_port.rs:19`](src/step_port.rs#L19 "reset")).
- [`child_route`](src/route.rs#L39 "child_route") builds the route string up to [`MAX_HUB_DEPTH`](src/route.rs#L26 "MAX_HUB_DEPTH") 5, and [`child_tt`](src/route.rs#L51 "child_tt") the transaction translator for a low or full speed device.
- `driver.usb_hub0` configures a hub below a hub and parks every other device with the host through `OP_PARK` for the class drivers to claim ([`parker.rs:17`](src/parker.rs#L17 "parked")); see [nonos_usb_virt](../nonos_usb_virt/README.md).
- Configuring the status change endpoint claims the root port, so the storage driver does not take the hub ([`status_endpoint.rs:18`](src/status_endpoint.rs#L18 "claims")).

## What it holds

| File | Holds |
|---|---|
| [`src/host.rs`](src/host.rs#L39 "Host"), [`src/classes.rs`](src/classes.rs#L25 "Classes") | what the class needs of the host and the caller |
| [`src/descriptor.rs`](src/descriptor.rs#L48 "parse_hub_descriptor"), [`src/port_status.rs`](src/port_status.rs#L53 "decode_port_status") | hub descriptor and port status decode |
| [`src/read.rs`](src/read.rs#L29 "hub_descriptor"), [`src/request.rs`](src/request.rs#L39 "set_port_feature"), `power.rs` | class reads and writes |
| [`src/attach.rs`](src/attach.rs#L32 "attach"), `attach_child.rs`, `status_endpoint.rs` | hub and child bring-up |
| [`src/bringup.rs`](src/bringup.rs#L31 "Bringup"), `stage.rs`, `step.rs`, `step_port.rs`, `timing.rs`, `budget.rs`, `budget_left.rs` | one port, one step at a time |
| [`src/scan_hubs.rs`](src/scan_hubs.rs#L30 "scan_hubs"), `scan_hub.rs`, [`userland/nonos_usb_hub/src/roots.rs:44`](src/roots.rs#L44 "roots") | the walk over hubs and root ports |
| [`src/route.rs`](src/route.rs#L31 "Tt"), [`src/place.rs`](src/place.rs#L25 "Place"), `ep0_size.rs` | where a device sits; its EP0 size |
| [`src/park.rs`](src/park.rs#L25 "park_body"), `parker.rs`, [`src/forget_slot.rs`](src/forget_slot.rs#L26 "forget_slot") | parking and forgetting children |
| [`src/node.rs`](src/node.rs#L27 "Hub"), `error.rs`, `line.rs` | kept hub state, errors, `[usb-hub]` log lines |

## Run it

```
cargo test --manifest-path userland/nonos_usb_hub/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; the properties are in `userland/usb_hub_proofs` (not run here). The crate declares a `kani` cfg in `Cargo.toml`.

## Limits

- Timings, the EP0 size rule and the TT rule are recalled from the USB and xHCI specifications and marked unverified ([`timing.rs:18`](src/timing.rs#L18 "unverified"), [`route.rs:20`](src/route.rs#L20 "unverified")).
- At most [`MAX_HUB_PORTS`](src/descriptor.rs#L29 "MAX_HUB_PORTS") 15 ports per hub are handled.
