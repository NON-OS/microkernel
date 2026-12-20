# capsule_driver_netvsc: lifecycle and operation

This page covers the current implemented surface, the runtime lifecycle, the
failure model, state ownership, and operating rules.

## Current implemented surface

- One adapter, one channel, frames of 14 to 1514 bytes both ways, the
  host link state, and the station address settled at bring-up.

## Runtime lifecycle

Claim, the three grants, both rings' headers set empty, the rings' GPADL
and OPENCHANNEL (`nonos_vmbus::open`). Then NVSP in the order netvsp takes
it: INIT for 6.1 down to 1; from version 2, SEND_NDIS_CONFIG (MTU 1514)
before the receive buffer; SEND_NDIS_VERSION (6.30 from protocol 5, else
6.1); the receive buffer GPADL and SEND_RECEIVE_BUFFER (id 0xCAFE), whose
one section must lie within the buffer; the GPADL of the send buffer and
SEND_SEND_BUFFER (id 0), whose section size the host chooses. Then RNDIS on
the control channel: INITIALIZE, the host-assigned address
(OID_802_3_PERMANENT_ADDRESS), the packet filter (directed, all multicast,
broadcast; without it netvsp drops every frame), and the link
(OID_GEN_MEDIA_CONNECT_STATUS). Then the station address ([contracts](contract.md#the-station-address)). Then the
NNET service, with the channel serviced between requests.

A frame goes out as an RNDIS data message in a free send buffer section,
named in SEND_RNDIS_PACKET on the data channel; the section is the host
until its completion. Frames come in as transfer-pages packets naming ranges
of the receive buffer, each an RNDIS message; the driver reads each range,
keeps the frames, notes link indications, and completes the packet so the
host may use the ranges again. One service pass takes at most 64 packets
(`PACKETS_PER_PASS`), so a host that keeps the ring full cannot hold the
driver from its requests. A completion the ring has no room for is owed and
sent first next time.

## Failure model

Every bring-up step names its failure and gives back what was taken, the
claim last. A range past the receive buffer, or a message that does not fit
its own lengths, is passed over and the packet still completed. A host that
holds every section makes a send wait one second, then fail as busy. A ring
the host broke stops the driver: it closes the channel, takes its GPADLs
back, gives back the grants and the claim, and exits with the bring-up
the EXIT_GAVE_UP of the policy (6), a device present that failed, never
EXIT_ABSENT (2), which the kernel tells as no device present.

## State ownership

The capsule owns the channel while it is open, its rings and both buffers,
and the station address it settled. The VMBus core owns the bus; the kernel
owns the channel table and takes a channel pages back from the host when a
driver leaves without. net.core owns what is sent and received, and when.

## Operating rules

- Never report the link up before the station address is settled.
- Never serve the host-assigned address without saying so on the console.
- A send buffer section is the host from SEND_RNDIS_PACKET until its
  completion; a receive range is the driver until it completes the packet.
- Never send a frame of its own but the DISCOVERs of the probe.
