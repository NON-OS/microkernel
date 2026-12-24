# capsule_driver_netvsc: contracts and authority

This page covers the microkernel contract, the interface contract,
authority, privacy and persistence, the station address, and the wire
format.

## Microkernel contract

- The VMBus core (`driver.vmbus0`) learns the channel of the adapter from the
  host offer and has the kernel make it a record: vendor
  0x1414, device 0x4E45, on the virtual bus, the relid in `irq_source`
  ([`channel.rs:17-21`](../src/constants/channel.rs#L17-L21 "VMBus"), [`discover.rs:22`](../src/discover.rs#L22 "BUS_KIND_VIRT")).
  The class of the record is NETWORK, whose ceiling is 64 pages a grant ([`layout.rs:17-20`](../src/constants/layout.rs#L17-L20 "DMA")).
- The device list is read for the record every 100 ms for up to 15 s
  ([`discover.rs:37-41`](../src/discover.rs#L37-L41 "LOOK_MS"), [`timing.rs:22`](../src/constants/timing.rs#L22 "CHANNEL_MS")).
- A claim of the record (MkDeviceClaim); three DMA grants, coherent and 64
  pages each: the rings (32 pages each way), the receive buffer, the send
  buffer ([`layout.rs:24-28`](../src/constants/layout.rs#L24-L28 "PAGE"), [`grants.rs:17-18`](../src/setup/grants.rs#L17-L18 "DMA")). A channel record has no requester id, so its grants carry
  physical addresses, under the no-IOMMU posture or the development opt-in.
- Posts, receives and signals on the record: three GPADLs (rings, receive
  buffer, send buffer), the open, and at the end the close and the
  teardowns ([`channel.rs:25-35`](../src/constants/channel.rs#L25-L35 "GPADLs"), [`driver.rs:39`](../src/setup/driver.rs#L39 "close")). The kernel
  takes the messages of only this channel and hands back the answers of only this channel ([`host.rs:17-24`](../src/host.rs#L17-L24 "channel")).
- `random_fill`, which every capsule may call, for the drawn station
  address and the probe DHCP transaction id ([`finish.rs:37-39`](../src/setup/finish.rs#L37-L39 "random_u32"),
  [`finish.rs:61`](../src/setup/finish.rs#L61 "draw")).
- No interrupt is bound: the driver polls the ring of the host ([`sequence.rs:17-20`](../src/setup/sequence.rs#L17-L20 "bring")).
- `ipc_recv_from` serves `service:4306:driver.netvsc0`; replies go to the caller ([`serve.rs:24`](../src/serve.rs#L24 "ipc_recv_from"),
  [Capsule.mk](../Capsule.mk#L15 "CAPSULE_SERVICE_ENDPOINT")).

## Interface contract

NNET, as `nonos_usbnet::nnet` serves it to every NIC driver: HEALTHCHECK
1, LINK_STATUS 2, MAC_ADDRESS 3, TX_PACKET 4, RX_PACKET 5, STATS 7
([`wire.rs:31-41`](../../nonos_usbnet/src/nnet/wire.rs#L31-L41 "OP_HEALTHCHECK")). A frame
is 14 to 1514 bytes, no FCS ([`answer.rs:55`](../../nonos_usbnet/src/nnet/answer.rs#L55 "ETH_HEADER"), [`nvsp.rs:60`](../src/constants/nvsp.rs#L60 "MTU")).

## Authority

`IPC`, `Memory`, `Driver`, `DeviceEnum`, `Dma`
(`CAPSULE_REQUIRED_CAPS = 0x98018`); `Debug` optional (`0x100`)
([Capsule.mk](../Capsule.mk#L17-L25 "IPC")). No `Crypto`, `Mmio`, `Pio`, `Irq` or `Network`.

## Privacy and persistence

The station address is drawn once a run, never the one in the adapter
([`station.rs:17-21`](../../nonos_usbnet/src/station.rs#L17-L21 "station")). The host-assigned address is used only when
the host will not carry the drawn one, and that is said (below, [`station.rs:17-24`](../src/station.rs#L17-L24 "station")).

## The station address

Every NIC driver serves a station address drawn for the run, never the
device. Hyper-V switch drops, without a word, every frame from an
address other than the one it assigned the port, unless the VM adapter
has MAC spoofing on. So before the link is ever reported up (net.core reads
the address once, when it binds), the driver settles it ([`probe.rs:17-23`](../src/probe.rs#L17-L23 "Hyper")):

1. It offers the drawn address to the host (RNDIS
   OID_GEN_RNDIS_CONFIG_PARAMETER "NetworkAddress", as Linux
   `rndis_filter_set_device_mac`). A host that refuses it leaves the
   host-assigned address at once ([`station.rs:19-21`](../src/station.rs#L19-L21 "changes"),
   [`rndis.rs:39`](../src/constants/rndis.rs#L39 "OID_GEN_RNDIS_CONFIG_PARAMETER")).
2. Otherwise it sends a DHCP DISCOVER from the drawn address, three times
   two seconds apart, then waits two seconds more. A frame sent to the drawn
   address, or a DHCP reply for its transaction naming it, keeps the drawn
   address ([`timing.rs:27-28`](../src/constants/timing.rs#L27-L28 "PROBE_EVERY_MS"), [`station.rs:46-54`](../src/station.rs#L46-L54 "send_frame")).
3. Nothing within that bounded wait, and the host-assigned address is used,
   and the console says ([`finish.rs:33-35`](../src/setup/finish.rs#L33-L35 "driver")):
   `[NET] netvsc: Hyper-V drops a chosen MAC (MAC spoofing off); using the host-assigned MAC`
4. Which of these it was is in the NNET STATS reply, word 9, for Settings'
   network page: 1 the drawn address, 2 the host-assigned one for want of
   an answer, 3 the host-assigned one the refusal of the host left
   (`nonos_usbnet::nnet::STATION_*`; 0 is that of every other driver,
   [`stats.rs:38-46`](../../nonos_usbnet/src/nnet/stats.rs#L38-L46 "OP_STATS")).

The fallback hides nothing from the host, which assigned that address. It
does show the address to the network the VM is on ([`probe.rs:17-19`](../src/probe.rs#L17-L19 "Hyper")). **To keep the drawn
address on Hyper-V, turn MAC spoofing on for the network of the VM adapter**
(Hyper-V Manager: the Advanced Features of the adapter, "Enable MAC address
spoofing"; PowerShell: `Set-VMNetworkAdapter -VMName <vm>
-MacAddressSpoofing On`). A network with no DHCP server also falls back, as
nothing answers there either ([`station.rs:80`](../../netvsc_proofs/src/tests/station.rs#L80 "a_network_with_no_dhcp_server_falls_back_too")).

The DISCOVER is the one frame the driver sends of its own: option 53 alone,
to the broadcast address, `sname` and `file` empty, within the egress
rules for DHCP ([`probe.rs:25-27`](../src/probe.rs#L25-L27 "DISCOVER")).

## Wire format

NVSP as OpenVMM `netvsp_protocol` (protocol.rs) and Linux
`hyperv_net.h` lay it out (`userland/capsule_driver_netvsc/src/constants/nvsp.rs`); RNDIS as
`rndisprot.rs` and Linux `rndis.h` (`userland/capsule_driver_netvsc/src/constants/rndis.rs`); transfer
pages as QEMU `vmbus_pkt_xferpg` and OpenVMM `TransferPageHeader`
(`nonos_vmbus::packet::xfer_pages`, [`link.rs:161`](../src/link.rs#L161 "xfer_pages")).
