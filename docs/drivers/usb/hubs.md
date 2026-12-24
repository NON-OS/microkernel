# USB hubs

What NONOS does with a USB hub: one capsule, `driver.usb_hub0`, brings every hub up on every USB host, and each device behind a hub is offered to all the class drivers as if it sat on a root port. [`src/run.rs:41`](../../../userland/capsule_driver_usb_hub/src/run.rs#L41 "USB_HOSTS")

## In short

Keyboards, mice, sticks, network adapters and other devices work behind a hub: any device the hub driver does not bring up as a hub is parked for the class drivers. [`src/parker.rs:33`](../../../userland/nonos_usb_hub/src/parker.rs#L33 "Parker") None of this has run on hardware or under QEMU yet; the proofs below drive it against models.

## What happens with a hub

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant W as driver.usb_hub0
    participant X as USB host driver
    participant B as hub
    participant C as class driver
    W->>X: OP_ADDRESS_DEVICE on the root port
    W->>X: op 0x21, configure hub
    W->>B: port power, then port reset
    W->>X: op 0x20, address routed
    W->>X: op 0x22, park
    C->>X: OP_PORT_STATUS lists port 0x80
    C->>X: ENABLE_SLOT, OP_ADDRESS_DEVICE on port 0x80
    X-->>C: its slot, standing for the parked one
```

The hub class lives in the `nonos_usb_hub` library. It reaches the host, the clock and the log only through its `Host` trait. [`src/host.rs:39`](../../../userland/nonos_usb_hub/src/host.rs#L39 "Host") `driver.usb_hub0` (`userland/capsule_driver_usb_hub`) runs it over every host: [`src/run.rs:40`](../../../userland/capsule_driver_usb_hub/src/run.rs#L40 "run")

1. Root ports. A device on a root port is addressed. A hub is configured, told to the host with op 0x21, has its status endpoint claimed and its ports powered; anything else is given back at once for the class drivers. [`userland/nonos_usb_hub/src/roots.rs:44`](../../../userland/nonos_usb_hub/src/roots.rs#L44 "roots") [`src/parker.rs:42`](../../../userland/nonos_usb_hub/src/parker.rs#L42 "as_hub") [`src/attach.rs:32`](../../../userland/nonos_usb_hub/src/attach.rs#L32 "attach") [`src/wire.rs:37`](../../../userland/capsule_driver_usb_hub/src/wire.rs#L37 "OP_CONFIGURE_HUB")
2. Hub ports. A new device waits 100 ms, is reset through the hub (at most 800 ms), and is addressed with op 0x20 at its route: one 4-bit hub port per tier, at most five hubs deep. [`src/scan_hub.rs:37`](../../../userland/nonos_usb_hub/src/scan_hub.rs#L37 "scan_hub") [`src/timing.rs:22`](../../../userland/nonos_usb_hub/src/timing.rs#L22 "DEBOUNCE_MS") [`src/timing.rs:28`](../../../userland/nonos_usb_hub/src/timing.rs#L28 "RESET_TIMEOUT_MS") [`src/wire.rs:36`](../../../userland/capsule_driver_usb_hub/src/wire.rs#L36 "OP_ADDRESS_ROUTED") [`src/route.rs:39`](../../../userland/nonos_usb_hub/src/route.rs#L39 "child_route") [`src/route.rs:26`](../../../userland/nonos_usb_hub/src/route.rs#L26 "MAX_HUB_DEPTH") A full or low speed device below a high-speed hub also carries the TT of that hub. [`src/route.rs:51`](../../../userland/nonos_usb_hub/src/route.rs#L51 "child_tt")
3. Parking. A hub below a hub is brought up the same way. Any other device is parked with the host by op 0x22, and the host lists it as a virtual port (below). [`src/parker.rs:33`](../../../userland/nonos_usb_hub/src/parker.rs#L33 "Parker") [`src/host.rs:27`](../../../userland/nonos_usb_hub/src/host.rs#L27 "OP_PARK")
4. A device that leaves has its slot given back. A hub that leaves, from a hub port or a root port, takes every device below it along. [`src/forget_slot.rs:17`](../../../userland/nonos_usb_hub/src/forget_slot.rs#L17 "every")

## Virtual ports

Each host keeps a table of parked children (`userland/nonos_usb_virt`). [`src/table.rs:21`](../../../userland/nonos_usb_virt/src/table.rs#L21 "VPORTS") Every host shares it: UHCI, OHCI and EHCI through their front [`many/mod.rs:21`](../../../userland/capsule_driver_uhci/src/server/many/mod.rs#L21 "driver"), and xHCI through its multiplexer. [`server/mux_virt.rs:16`](../../../userland/capsule_driver_xhci/src/server/mux_virt.rs#L16 "nonos_usb_virt")

- **Listing.** OP_PORT_STATUS lists the parked children after the root ports. The head of the reply is `ports u8, virtual u8, 0, 0`. Then come `ports` 8-byte entries, root ports first: `port u8, owner u8, kind u8 (0 root, 1 virtual), 0, PORTSC u32 le`, in the xHCI form (connected bit 0, enabled bit 1, speed bits 13:10, connect change bit 17). After them come `virtual` 8-byte extensions: `port u8, parent slot u8, TT hub slot u8, TT port u8, route u32 le`. A parser that knows only root ports reads them as ports. [`src/report.rs:34`](../../../userland/nonos_usb_virt/src/report.rs#L34 "port_entry") [`src/report.rs:48`](../../../userland/nonos_usb_virt/src/report.rs#L48 "ext") Virtual ports are numbered from 0x80. [`src/table.rs:19`](../../../userland/nonos_usb_virt/src/table.rs#L19 "VPORT_BASE")
- **Claiming.** A class driver claims a virtual port exactly as a root port: ENABLE_SLOT, then OP_ADDRESS_DEVICE naming it. The first claim wins; a second is answered E_BUSY. [`src/claim.rs:25`](../../../userland/nonos_usb_virt/src/claim.rs#L25 "claim") [`many/park.rs:42`](../../../userland/capsule_driver_uhci/src/server/many/park.rs#L42 "E_BUSY") The reply is the address reply with the slot of the claimant itself. [`many/address.rs:20`](../../../userland/capsule_driver_uhci/src/server/many/address.rs#L20 "claimant")
- **Detaching.** When the child leaves, usb_hub0 gives its slot back. Unclaimed, the port goes at once. Claimed, the port reads disconnected with its connect change set, as a root port does, until the claimant gives its slot back; then both slots go. [`src/disable.rs:40`](../../../userland/nonos_usb_virt/src/disable.rs#L40 "disable") [`src/report.rs:29`](../../../userland/nonos_usb_virt/src/report.rs#L29 "CONNECT_CHANGE")
- **Letting go.** A claimant that lets a child go that is still there leaves it parked for the next claim. [`src/disable.rs:31`](../../../userland/nonos_usb_virt/src/disable.rs#L31 "still")
- **Holding.** A slot serves only the client that enabled it; any other is answered E_PERM. A holder that exits is replaced by the next client that asks, and once a second its slots are given back, all but a child parked below a hub [`many/owners.rs:18`](../../../userland/capsule_driver_uhci/src/server/many/owners.rs#L18 "E_PERM") [`src/run.rs:32`](../../../userland/capsule_driver_uhci/src/run.rs#L32 "SWEEP_MS"), as the xHCI multiplexer does. [`slots/holders.rs:45`](../../../userland/capsule_driver_xhci/src/slots/holders.rs#L45 "admits")

## What each host does with op 0x20 and op 0x21

| Host | Below which hubs | How a device below a hub is reached |
|---|---|---|
| xHCI (`driver.xhci0`) | any | The route string, the speed and the TT go into the Slot Context before Address Device, and the root port is not reset [`contexts/route.rs:31`](../../../userland/capsule_driver_xhci/src/contexts/route.rs#L31 "route") [`address_routed/handle.rs:19`](../../../userland/capsule_driver_xhci/src/server/handlers/address_routed/handle.rs#L19 "reset"). Op 0x21 sets the hub fields through Configure Endpoint. [`contexts/hub.rs:32`](../../../userland/capsule_driver_xhci/src/contexts/hub.rs#L32 "write_configure_hub_input") |
| EHCI (`driver.ehci0`) | high-speed | Each slot keeps its speed and TT. The QHs of a full or low speed device name the hub and port of the TT and use split transactions [`sched/link.rs:51`](../../../userland/capsule_driver_ehci/src/sched/link.rs#L51 "caps"); an interrupt QH completes in micro-frames 2 to 4. [`facts/qh.rs:47`](../../../userland/capsule_driver_ehci/src/facts/qh.rs#L47 "CAP_CMASK_SPLIT") |
| UHCI (`driver.uhci0`), OHCI (`driver.ohci0`) | full-speed | A full-speed hub has no TT. The TDs (UHCI) or EDs (OHCI) of a low-speed device are marked low speed, so the controller sends the preamble. [`sched/td.rs:34`](../../../userland/capsule_driver_uhci/src/sched/td.rs#L34 "low_speed") [`sched/ed.rs:27`](../../../userland/capsule_driver_ohci/src/sched/ed.rs#L27 "low_speed") |

On xHCI a routed request is refused with E_INVAL when the route names no hub that Configure Hub set up on that root port, goes more than five tiers down, carries a speed that hub does not, or names a TT other than the one the place of the hub implies. [`address_routed/place.rs:30`](../../../userland/capsule_driver_xhci/src/server/handlers/address_routed/place.rs#L30 "place_below_hub") [`address_routed/handle.rs:32`](../../../userland/capsule_driver_xhci/src/server/handlers/address_routed/handle.rs#L32 "E_INVAL")

## Limits

- The walk looks at each hub port every 250 ms. [`src/run.rs:36`](../../../userland/capsule_driver_usb_hub/src/run.rs#L36 "PASS_MS")
- 32 virtual ports a host. [`src/table.rs:21`](../../../userland/nonos_usb_virt/src/table.rs#L21 "VPORTS")
- The `[usb-hub]` log lines go through the debug line, which only a serial-debug build grants `driver.usb_hub0`. [`src/host.rs:62`](../../../userland/capsule_driver_usb_hub/src/host.rs#L62 "debug_line") [`capsule_driver_usb_hub/Capsule.mk:20`](../../../userland/capsule_driver_usb_hub/Capsule.mk#L20 "CAPSULE_OPTIONAL_CAPS")

## How it was verified

All of it on the host, none on hardware or under QEMU:

- `userland/usb_hub_proofs` (42 tests) covers the descriptor, port status, route and TT rules, the walk and the parking over a modelled hub and clock, and the virtual port table. [`src/lib.rs:20`](../../../userland/usb_hub_proofs/src/lib.rs#L20 "mod") It also covers the capsule wire to its host: a reply whose header names more payload than arrived, or too little to hold the status, is an I/O error and nothing of it is read. [`src/wire.rs:18`](../../../userland/capsule_driver_usb_hub/src/wire.rs#L18 "payload")
- In the proof crate of each host, the walk of `nonos_usb_hub` itself runs over the request dispatch of that driver against its model controller, with a model hub on root port 1 (`userland/uhci_proofs/src/hub_lane.rs`, shared by the UHCI, EHCI and OHCI proofs). [`src/hub_lane.rs:36`](../../../userland/uhci_proofs/src/hub_lane.rs#L36 "configure_hub") [`src/lib.rs:46`](../../../userland/ehci_proofs/src/lib.rs#L46 "hub_lane") [`src/lib.rs:43`](../../../userland/ohci_proofs/src/lib.rs#L43 "hub_lane")
  - The model halts any transaction whose speed, TT, completion mask or low-speed mark does not match where the device sits [`model/reach.rs:3`](../../../userland/ehci_proofs/src/model/reach.rs#L3 "QH") [`model/bus.rs:19`](../../../userland/uhci_proofs/src/model/bus.rs#L19 "locate")
  - In `uhci_proofs`, the walk of usb_hub0 itself and root-port pass run over the real host front. Children are parked, listed and claimed, and their bulk data reaches them; detaches and give-backs follow the table, and the requests of another client on a slot are refused. [`src/owner_tests.rs:27`](../../../userland/uhci_proofs/src/owner_tests.rs#L27 "another_client_is_refused_every_request_on_a_slot_it_did_not_enable")
  - Counts: `uhci_proofs` 57, `ehci_proofs` 56, `ohci_proofs` 52, `xhci_proofs` 152.

## See also


- [USB and the xHCI host controller](README.md)
- [USB keyboards and mice](hid.md)
- [USB mass storage](../storage/usb-mass-storage.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
