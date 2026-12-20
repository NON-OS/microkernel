# capsule_driver_netvsc: contracts and authority

This page covers the microkernel contract, the interface contract,
authority, privacy and persistence, the station address, and the wire
format.

## Microkernel contract

- The VMBus core (`driver.vmbus0`) learns the channel of the adapter from the
  host offer and has the kernel make it a record (`MkHvChannel`): vendor
  0x1414, device 0x4E45, on the virtual bus, the relid in `irq_source`.
  Only `driver.netvsc0` may claim it. The class of the record is NETWORK, whose
  ceiling is 64 pages a grant.
- `MkDeviceList` finds the record, every 100 ms for up to 15 s.
- `MkDeviceClaim` of the record; `MkDmaMap` three times, coherent and 64
  pages each: the rings (32 pages each way), the receive buffer, the send
  buffer. A channel record has no requester id, so its grants carry
  physical addresses, under the no-IOMMU posture or the development opt-in.
- `MkHvPost` on the record, connection 0: three GPADLs (rings, receive
  buffer, send buffer), OPENCHANNEL, and at the end CLOSECHANNEL and the
  teardowns. `MkHvRecv` on the record for this channel answers alone.
  `MkHvSignal` on the record.
- `CryptoRandom`, which every capsule may call, for the drawn station
  address and the probe DHCP transaction id.
- No `MkIrqBind`: the driver polls the ring of the host.
- `MkIpcRecv` serves `service:4306:driver.netvsc0`; replies to the caller.

## Interface contract

NNET, as `nonos_usbnet::nnet` serves it to every NIC driver: HEALTHCHECK
1, LINK_STATUS 2, MAC_ADDRESS 3, TX_PACKET 4, RX_PACKET 5, STATS 7. A frame
is 14 to 1514 bytes, no FCS.

## Authority

`IPC`, `Memory`, `Driver`, `DeviceEnum`, `Dma`
(`CAPSULE_REQUIRED_CAPS = 0x98018`); `Debug` optional (`0x100`). No `Crypto`,
`Mmio`, `Pio`, `Irq` or `Network`.

## Privacy and persistence

The driver keeps no frame beyond the one it hands over, and no address
beyond the run: the station address is drawn each run and kept nowhere. Its
console lines name no address. The host-assigned address is used only when
the host will not carry the drawn one, and that is said (below).

## The station address

Every NIC driver serves a station address drawn for the run, never the
device. Hyper-V switch drops, without a word, every frame from an
address other than the one it assigned the port, unless the VM adapter
has MAC spoofing on. So before the link is ever reported up (net.core reads
the address once, when it binds), the driver settles it:

1. It offers the drawn address to the host (RNDIS
   OID_GEN_RNDIS_CONFIG_PARAMETER "NetworkAddress", as Linux
   `rndis_filter_set_device_mac`). A host that refuses it leaves the
   host-assigned address at once.
2. Otherwise it sends a DHCP DISCOVER from the drawn address, three times
   two seconds apart, then waits two seconds more. A frame sent to the drawn
   address, or a DHCP reply for its transaction naming it, keeps the drawn
   address.
3. Nothing within that bounded wait, and the host-assigned address is used,
   and the console says:
   `[NET] netvsc: Hyper-V drops a chosen MAC (MAC spoofing off); using the host-assigned MAC`
4. Which of these it was is in the NNET STATS reply, word 9, for Settings'
   network page: 1 the drawn address, 2 the host-assigned one for want of
   an answer, 3 the host-assigned one the refusal of the host left
   (`nonos_usbnet::nnet::STATION_*`; 0 is that of every other driver).

The fallback hides nothing from the host, which assigned that address. It
does show the address to the network the VM is on. **To keep the drawn
address on Hyper-V, turn MAC spoofing on for the network of the VM adapter**
(Hyper-V Manager: the Advanced Features of the adapter, "Enable MAC address
spoofing"; PowerShell: `Set-VMNetworkAdapter -VMName <vm>
-MacAddressSpoofing On`). A network with no DHCP server also falls back, as
nothing answers there either.

The DISCOVER is the one frame the driver sends of its own: option 53 alone,
to the broadcast address, `sname` and `file` empty, within the egress
rules for DHCP (`docs/security/privacy.md`).

## Wire format

NVSP as OpenVMM `netvsp_protocol` (protocol.rs) and Linux
`hyperv_net.h` lay it out (`userland/capsule_driver_netvsc/src/constants/nvsp.rs`); RNDIS as
`rndisprot.rs` and Linux `rndis.h` (`userland/capsule_driver_netvsc/src/constants/rndis.rs`); transfer
pages as QEMU `vmbus_pkt_xferpg` and OpenVMM `TransferPageHeader`
(`nonos_vmbus::packet::xfer_pages`).
