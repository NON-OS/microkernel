# nonos_usb_virt

`nonos_usb_virt` is the table by which every USB host controller driver lists devices below hubs: `driver.usb_hub0` parks each child it addresses (`OP_PARK`), the host lists it beside its root ports in PORT_STATUS as a virtual port, and a class driver claims it as it claims a root port ([`lib.rs:16`](src/lib.rs#L16 "hubs")). Its slot then stands for the parked one, the first claim wins, and a detach on the hub port reaches it as a root port detach does. It is pure: each host keeps one [`Virt`](src/table.rs#L48 "Virt"). Its users are the xHCI, EHCI, OHCI and UHCI drivers and their proofs, and `usb_hub_proofs` (their `Cargo.toml`).

## How it works

| Step | Rule |
|---|---|
| park | `OP_PARK` 0x22 from `driver.usb_hub0` only, 12 bytes: slot, parent slot and port, speed, route, TT hub slot and port, EP0 size; E_INVAL for a body refused, E_BUSY when all [`VPORTS`](src/table.rs#L21 "VPORTS") 32 are used ([`park.rs:16`](src/park.rs#L16 "OP_PARK")) |
| report | virtual ports numbered from [`VPORT_BASE`](src/table.rs#L19 "VPORT_BASE") 0x80 follow the root ports in PORT_STATUS in xHCI PORTSC form, then 8-byte extensions; a parser that knows only root ports reads them as ports ([`report.rs:16`](src/report.rs#L16 "PORT_STATUS")) |
| claim | ADDRESS_DEVICE naming the virtual port with a slot the claimant enabled; first claim wins ([`claim`](src/claim.rs#L25 "claim")) |
| disable | `driver.usb_hub0` gives the slot back when the child or its hub leaves; a claimant gives it back when it lets the child go ([`disable.rs:16`](src/disable.rs#L16 "OP_DISABLE_SLOT")) |

## What it holds

| File | Holds |
|---|---|
| [`src/table.rs`](src/table.rs#L24 "Parked") | `Parked`, `Virt`, virtual port numbering |
| [`src/park.rs`](src/park.rs#L33 "parse_park") | the `OP_PARK` body and `park` |
| [`src/report.rs`](src/report.rs#L34 "port_entry") | PORT_STATUS entries and extensions |
| [`src/claim.rs`](src/claim.rs#L25 "claim"), [`src/disable.rs`](src/disable.rs#L23 "Disable") | claims and slot release |

## Run it

```
cargo test --manifest-path userland/nonos_usb_virt/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; its rules are held in `userland/usb_hub_proofs` and the host controller proofs (not run here).

## Limits

- At most 32 virtual ports per host.
- It records and answers; addressing the child is the hub class in [nonos_usb_hub](../nonos_usb_hub/README.md).
