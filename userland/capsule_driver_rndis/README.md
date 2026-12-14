# capsule_driver_rndis

Status: wired, in `microkernel-full-gui`, trust set committed. The kernel mirror (`src/hardware/rndis_capsule`) embeds it under
`nonos-capsule-driver-rndis` and spawns it where an xHCI controller is; net.core and net.l2 reach it
through `src/services/registry/nics.rs`, and it reaches driver.xhci0, which serves its polled bulk
IN and control OUT data stage. Its certificate, manifest and v5 path trailer are committed under `nonos-data/trust/capsules`.

## Role

`capsule_driver_rndis` is the USB RNDIS (Microsoft Remote NDIS) class capsule. It finds one RNDIS function on the ports of the driver.xhci0, binds it as Remote NDIS 1.0 describes (as recalled, unverified), and serves Ethernet frames to net.core over NNET, the protocol every NONOS network driver speaks. The search, the xHCI client and the NNET service are `nonos_usbnet`; this capsule holds only the RNDIS binding, control channel and framing (`src/rndis`). How it binds, frames and follows the link, and what it logs: [BINDING.md](BINDING.md).

```text
Android phone tethering over RNDIS, QEMU usb-net
  --> driver.xhci0 -- descriptors, control, bulk OUT, polled bulk IN
  --> driver.rndis0 -- PACKET_MSG framing, one frame per receive --> net.core
```

## Microkernel contract

The manifest `CAPSULE_REQUIRED_CAPS = 0x18` grants IPC (0x08) and Memory (0x10), and no
Crypto, CoreExec, InputSource, Driver, DeviceEnum, Mmio, Irq, Dma or Pio: it is a class capsule above
xHCI. Debug (0x100) is its `CAPSULE_OPTIONAL_CAPS`, granted only to a build that compiles
`capsule-serial-debug`. The capsule receives requests with `MkIpcRecvFrom` and answers with
`MkIpcReply`, finds every USB host and its own pid with `MkServiceLookup` and calls it with
`MkIpcCall` (each call bounded at 12 s), draws its station address with `CryptoRandom`, which every
capsule may call, writes its `[usbnet rndis]` lines with `MkDebug`, which needs Debug, and waits between
bring-up steps with libc `mk_idle_ms`. It makes no enumeration, MMIO, IRQ, DMA or PIO broker
syscall: driver.xhci0 owns the controller. Its own pid, by which the loop drops what it sent itself,
is read back by its service name rather than through `MkGetPid`, so it needs no CoreExec.

## Interface contract

NNET, the protocol net.core speaks with every NIC driver, on `driver.rndis0` (port 4254, reply port 4255): health (1), link (2), the station address (3), a frame out (4), a frame in (5), and the counters at `OP_STATS`, 7, clear of the receive batch of the net.core at 6, which is answered `E_INVAL` as any operation it does not know. What each takes and answers: [PROTOCOL.md](PROTOCOL.md).

## Authority

Allowed: descriptor classification, RNDIS binding and framing, frame counters. Forbidden: xHCI
ownership, USB scheduling, DMA buffers, routing, sockets, IP policy. The kernel holds
`driver.rndis0` to the wired stack (net.core, net.l2) in `src/services/registry/held_table.rs`,
through the NIC table (`src/services/registry/nics.rs`) as it holds the PCI NICs, so no app reaches
it; it holds driver.xhci0 to its USB class drivers, this one among them.

## Privacy and persistence

The station address is drawn from `CryptoRandom` once a run, before the first bind, and handed to every device bound in that run: locally administered unicast, never the OID_802_3_PERMANENT_ADDRESS of the device, which is never asked for. Without entropy no device is bound. No log line carries a station address, and the device vendor:product appears only on a failed bind. Frames pass through and are not kept past the request that carries them; the capsule stores no product strings, serial numbers or frame contents. It holds the bulk pipes of the bound device, the drawn station address of the run, the transfer limits INITIALIZE gave, and the frames of the last transfer received in process memory, dropped when the process ends.

## Runtime lifecycle

Started wherever an xHCI controller is, it draws the station address of the run, then looks for the USB hosts, fastest first. Until a device is bound the link reads down and frames answer `E_AGAIN`; every second the free root ports of every registered host are looked at and each new device is offered to this driver, inside a bind budget of 15 s. A device whose transfers fail eight times in a row with no frame moved is given back and looked for again, and a rebind hands it the same address, the one net.core already uses. A port that fails three binds is left until it reconnects; every port decided against is tried again after a minute, then twice as long after each round that binds nothing, up to half an hour.

## Failure model

Every bind step that fails is a named failure with its errno on the log, and the slot of the device is given back; once the budget of a bind is spent no further call to driver.xhci0 starts. Malformed or hostile transfers from the device are dropped whole, never trusted past the bytes that came, and a reply from driver.xhci0 is read only as far as it came; a stalled pipe is reset on the controller and its halt cleared on the device.

## Current implemented surface

RNDIS binding as Remote NDIS 1.0 describes it ([BINDING.md](BINDING.md)), and the framing: one PACKET_MSG per frame out; every PACKET_MSG of a transfer in, checked against the transfer and handed up one per request.

## Wire format

NNET requests carry the 20-byte header `magic_le32, version_le16, op_le16, flags_le16, 0_le16, request_id_le32, len_le32` (`NNET` magic, version 1, op, flags, request id, payload length); replies repeat it and add a 4-byte signed status, then the data of the operation ([PROTOCOL.md](PROTOCOL.md)).

## State ownership

`driver.rndis0` owns the bulk pipes of the bound device, the drawn station address of the run, the transfer limits INITIALIZE gave, and the frames of the last transfer received. driver.xhci0 owns slots, endpoint contexts, rings and DMA; net.core owns addresses, routes and sockets.

## Operating rules

Keep USB transfer mechanics in driver.xhci0 and IP policy in net.core. Do not add hardware authority here. Bound every length the device sends before using it. Log one line per step a bind can stop at, and never a station address.

## Release target

`USB device -> driver.xhci0 -> driver.rndis0 -> net.core`: DHCP and a web page over a real RNDIS device.

## Release evidence

Build and host-proof evidence only so far (rndis_proofs, 30 tests; usbnet_proofs, 53 tests, for the
shared core). driver.xhci0 serves the polled bulk IN and control OUT data stage and the kernel
spawns the capsule (`docs/drivers/ethernet/usb-net.md`); runtime evidence still needs an owner
certificate and a real device.

## Release checklist

The capsule builds with zero warnings and is clippy clean; rndis_proofs passes; the project signs it,
with net.core, net.l2, the setup wizard and capsule_attack re-signed for the NIC table; on hardware,
`[usbnet rndis] port N up, drawn station address programmed` (on QEMU usb-net, which refuses the
address, `drawn station address, device filter opened`) and `[NET-CORE] bind: interface up on
driver.rndis0`, then DHCP and a page.

## Explicit non-goals today

ActiveSync devices, wireless RNDIS, devices whose MaxTransferSize is under one frame.

## Verification

`cd userland/rndis_proofs && cargo test` (30 pass at the time of writing); the capsule `cargo build --release` and `cargo clippy` for x86_64-nonos-user. Not verified under QEMU or on hardware.
