# capsule_driver_usb_hub

Status: wired and signed. The kernel mirror (`src/hardware/usb_hub_capsule`)
embeds and spawns it under `nonos-capsule-driver-usb-hub` wherever the
inventory sees a USB host, after the host drivers. Its trust set is in
`nonos-data/trust/capsules`, and the Standard image carries it
(`microkernel-full-gui`).

## Role

`driver.usb_hub0` is the one walker of every USB hub. On every USB host
(`driver.xhci0`, `driver.ehci0`, `driver.ohci0`, `driver.uhci0`) it looks at
the root ports for hubs, brings each hub up, and walks its ports. A hub below
a hub is brought up the same way. Every other device below a hub is addressed
through the host and parked with it (OP_PARK). The host then lists it beside
its root ports as a virtual port, and a class driver claims it as it claims a
root port.

```text
hub port --reset by usb_hub0--> OP_ADDRESS_ROUTED --> OP_PARK --> host
class driver --ENABLE_SLOT, ADDRESS_DEVICE(virtual port)--> host
```

The hub class, the walk, the root-port pass and the parking are
`nonos_usb_hub`. This capsule holds the host wire client (`src/wire.rs`,
`src/control.rs`, `src/host.rs`, `src/link.rs`), the root port list
(`src/ports.rs`) and the loop (`src/run.rs`, `src/serve.rs`).

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
