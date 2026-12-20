# usb_proofs

Host-runnable proofs for the USB HID driver over the bytes a device chooses:
the configuration descriptor, the report descriptor, every interrupt-IN
report, and the port status of a hub. The shipping driver source is included
through `#[path]` and run on the host. `nonos_libc` is a shim
(`libc_shim/`) whose input ring is a list the tests read back and whose
clock moves only when a test moves it; `driver.xhci0` is played in
`src/xhci/` (a scripted hub, a report descriptor, queued interrupt reports),
and its own endpoint Interval rule is included to check the poll pace
against. Only the poll loop itself and the layout policy lookup make system
calls and stay out.

A malicious or malfunctioning USB device is inside the threat model for any
machine with an exposed port, so all of this runs on data the system does not
control.

## Parts

- [The configuration descriptor walk, the report descriptor walk and interrupt reads](docs/descriptors.md)
- [Keyboard, mouse and pointer reports, unplug, hub ports, hostile devices, and what changed in the driver](docs/reports.md)

## Run

```sh
cd userland/usb_proofs
cargo test --release
```

See [drivers](../../docs/drivers/README.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
