# capsule_driver_xhci: contracts and authority

What the driver needs from the kernel, what it serves, the authority it holds and what it keeps.

## Microkernel contract

The capsule interacts with hardware only through broker grants:

- `MkDeviceList` locates the xHCI controller.
- `MkDeviceClaim` owns the controller claim.
- `MkMmioMap` maps the controller register window.
- `MkIrqBind` asks for one MSI-X vector, then for MSI on a controller without
  MSI-X (Intel PCH controllers). The event ring of each controller waits on its
  own grant. A refused bind leaves a zero grant and the driver polls the
  event ring; with a vector, the interrupt only parks it between polls
  ([`src/setup/irq_bind.rs`](../src/setup/irq_bind.rs)).
- `MkDmaMap` and `MkDmaUnmap` allocate DCBAA, scratchpads, command ring,
  event ring, and ERST storage.
- `MkIpcRecv` and `MkIpcSend` serve `driver.xhci0` on
  `service:4206:driver.xhci0`.

The kernel does not enumerate USB devices, parse descriptors, or implement USB
class behavior. It grants resources and revokes them.

Only the USB class drivers may send to `driver.xhci0` (`driver.usb_hid0`,
`driver.usb_msc0`, `driver.usb_audio0` and the USB network drivers): the
kernel holds the endpoint to them (`src/services/registry/held_table.rs`), by
name and by pid, because the controller carries raw transfers to every device
behind it.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | server liveness | status word |
| `OP_CONTROLLER_STATUS` | controller register/ring/slot state; the DCBAA and scratchpad fields say only whether each exists, never where | 56-byte status |
| `OP_PORT_STATUS` | port state list; byte 1 says 0 free, 1 addressed, 2 claimed; the ports of a failed controller show nothing attached | count plus 8-byte entries |
| `OP_ENABLE_SLOT` / `OP_DISABLE_SLOT` | issue xHCI Enable / Disable Slot | slot id / status word |
| `OP_ADDRESS_DEVICE` | reset a free root port and issue Address Device; `E_BUSY` if held | slot, port, speed, EP0 MPS |
| `OP_ADDRESS_ROUTED` (0x0020) | Address Device for a device below a hub: route string, speed and TT in the Slot Context, root port not reset; `E_INVAL` unless a hub holds the root port, the route is well formed and a TT names the port of a hub for a full or low speed device | as `OP_ADDRESS_DEVICE` |
| `OP_CONFIGURE_HUB` (0x0021) | tell the controller an addressed slot is a hub: Configure Endpoint with only the Slot Context, its Hub flag, port count, TT think time and MTT | status word |
| `OP_GET_DEVICE_DESCRIPTOR` / `OP_GET_CONFIG_DESCRIPTOR` | run EP0 GET_DESCRIPTOR | the bytes the device sent |
| `OP_ALLOC_TRANSFER_RING` | give an interrupt endpoint of an addressed slot a transfer ring and a buffer for its whole payload per interval, its context typed IN or OUT by its address | status word |
| `OP_CONTROL_TRANSFER` | one EP0 control transfer for a class driver (for example SET_CONFIGURATION, SET_PROTOCOL, a sampling rate); an OUT request carries its wLength data bytes after the ten setup bytes, and is refused without them; an IN one carries none; up to 4096 bytes | status, the bytes the data stage moved (for an IN, those the device sent) |
| `OP_INTERRUPT_IN` | poll one interrupt-IN report, armed at the payload of the endpoint (up to 3072 bytes) and handed up to the length asked; an OUT DCI is refused | report bytes, or pending |
| `OP_INTERRUPT_OUT` (0x25) | `slot, dci, len_le16, data`: one report, 1 to the payload of the endpoint, to an interrupt OUT endpoint (an even DCI) whose ring ALLOC_TRANSFER_RING made, waited for; a failure brings the endpoint back first | moved le16, 0, 0 |
| `OP_CLAIM_INTERFACE` (0x26) | `slot, port, interface`: the caller drives that interface. A device whose driver claimed its interfaces may be shared: a second driver claims another. DISABLE_SLOT from a sharer gives back only its own claims; the slot is disabled with the last live holder, and refused (-16) to a caller holding none while another does | status word |
| `OP_SLOT_OF_PORT` (0x27) | `port`: the shared slot there, for a second driver to join without addressing or configuring the device again; -19 when none is shared | slot, 0, 0, 0, claimed le32 |
| Authorization | each configuration a device is set to is judged before it binds (SET_CONFIGURATION by the configuration it sets, a pipe or hub by the current one, the first configuration before any is set) by the policy: allow (the default, Decision 12; nothing is read and nothing changes), ask (a configuration with any HID interface, or of more than one class, is held until answered; others bind), deny (nothing binds). A held or denied the binds of the configuration get -13 | -13 |
| `OP_USB_HELD` (0x28) | kernel only: the devices held for an answer | count, (slot, ticket le32)* |
| `OP_USB_AUTHORIZE` (0x29) | kernel only: `slot, allow, ticket le32`; settles only the held device on that slot with that ticket, -22 otherwise | status word |
| `OP_USB_POLICY` (0x2A) | kernel only: `0 allow, 1 ask, 2 deny` | status word |
| Shared slots | once any driver has claimed an interface of a slot, the requests of the slot are served to its claimants only, and each pipe (an interrupt endpoint, a bulk pair, the isochronous IN or OUT) only to the claimant that configured it; others get -1, and a pipe another claimant configured is not configured again (-16). The device and first configuration descriptor reads stay open, for a driver deciding whether to join. A device no driver claimed an interface of is served only to the driver that enabled its slot: every request naming the slot, its first claim and DISABLE_SLOT among them, is refused (-1) to any other. Below the multiplexer each controller serves a slot only to the client that enabled it (`E_INVAL` otherwise), or to a claimant or a parked child driver the multiplexer vouched for. The slots of a client that exited are disabled within a second, but a shared slot a live driver still claims and a child parked below a hub stay | -1 / -16 / -22 |
| `OP_CONFIGURE_BULK` / `OP_RESET_BULK` | add a bulk IN and OUT pair; recover one after a STALL | DCIs / status word |
| `OP_CONFIGURE_BULK2` (0x23) | a second bulk pair beside the first, on endpoints it does not hold (UAS data pipes); bulk ops name it as pair 1 in their second byte, `OP_RESET_BULK` in bit 1 | DCIs |
| `OP_CONFIGURE_STREAMS` (0x24) | `slot, pair, dirs, log2`: SuperSpeed bulk streams on the IN of a pair (dirs bit 0) and OUT (bit 1) endpoints, 2^log2 stream contexts (log2 1 to 4, within HCCPARAMS1 MaxPSASize), linear; BULK_IN and BULK_OUT then name a stream in bits 7:4 of their pair byte. A streamed endpoint is never polled or reset as one ring | usable streams le16 |
| `OP_BULK_OUT` / `OP_BULK_IN` | one transfer of up to 4096 bytes; a STALL replies `E_PIPE` | bytes moved, IN data |
| `OP_BULK_IN_POLL` | one look at the armed bulk of the slot IN, its own page; `E_AGAIN` at once while nothing came | bytes moved, IN data |
| `OP_CONFIGURE_ISOCH` | add one isochronous endpoint, OUT or IN by its address, one of each per slot (interval, bursts and Mult by speed, CErr 0) | DCI |
| `OP_ISOCH_OUT` | queue up to 31 packets, a TD each, Start Isoch ASAP; up to 12 batches (about 100 ms) stay on the ring, and once it holds that many, or has no room or event place for this one, the oldest is waited for first | success at once, or the code of the oldest batch: success or missed service |
| `OP_PARK` (0x22) | from driver.usb_hub0, admitted on both the child slot and the hub (as its holder or a claimant; others get -1): a child it addressed below a hub, listed in `OP_PORT_STATUS` as a virtual port from 0x80 (nonos_usb_virt); `ADDRESS_DEVICE` naming a virtual port claims it, first claim wins, and the slot of the claimant stands for the parked one | status |
| `OP_ISOCH_IN` | queue up to 31 service intervals, a TD each asking for its event; up to 12 batches stay on the ring, and once it holds that many, or has no room or event places for this one, the oldest is collected first | no packets at once, or the oldest batch's code, its packet count, 31 u16 length slots, then the packets' bytes (at most 4034) |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Irq`,
and `Dma` (`CAPSULE_REQUIRED_CAPS = 0xF8018`). It has no filesystem, input
routing, audio, network, graphics, admin, or debug authority.

```text
allowed:   xHCI claim, MMIO, MSI-X or MSI, controller DMA rings, controller IPC
forbidden: HID policy, mass-storage policy, CDC network policy, kernel USB
```

## Privacy and persistence

Controller rings and descriptors are runtime-only DMA state. The capsule does
not persist USB topology, device descriptors, keystrokes, storage payloads, or
audio data. Class capsules must request only the information they are
authorized to consume.
