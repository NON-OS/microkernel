# capsule_driver_netvsc: lifecycle and operation

This page covers the current implemented surface, the runtime lifecycle, the
failure model, state ownership, and operating rules.

## Current implemented surface

- One adapter, one channel, frames of 14 to 1514 bytes both ways, the
  host link state, and the station address settled at bring-up ([`nic.rs:17-20`](../src/nic.rs#L17-L20 "adapter"),
  [`discover.rs:39`](../src/discover.rs#L39 "first")).

## Runtime lifecycle

Claim, the three grants, both rings' headers set empty, the rings' GPADL
and OPENCHANNEL (`nonos_vmbus::open`, [`sequence.rs:17-20`](../src/setup/sequence.rs#L17-L20 "bring")). Then NVSP in the order netvsp takes
it ([`start.rs:17-24`](../src/start.rs#L17-L24 "netvsp")): INIT for 6.1 down to 1 ([`nvsp.rs:46`](../src/constants/nvsp.rs#L46 "VERSIONS")); from version 2, SEND_NDIS_CONFIG (MTU 1514)
before the receive buffer; SEND_NDIS_VERSION (6.30 from protocol 5, else
6.1, [`start.rs:69`](../src/start.rs#L69 "ndis")); the receive buffer GPADL and SEND_RECEIVE_BUFFER (id 0xCAFE), whose
sections must lie within the buffer ([`nvsp.rs:56-60`](../src/constants/nvsp.rs#L56-L60 "RECEIVE_BUFFER_ID"), [`start.rs:78`](../src/start.rs#L78 "receive"));
the GPADL of the send buffer and SEND_SEND_BUFFER (id 0), whose section size the host chooses ([`start.rs:84-89`](../src/start.rs#L84-L89 "section")). Then RNDIS on
the control channel: INITIALIZE, the host-assigned address
(OID_802_3_PERMANENT_ADDRESS), the packet filter (directed, all multicast,
broadcast; without it netvsp drops every frame), and the link
(OID_GEN_MEDIA_CONNECT_STATUS) ([`rndis.rs:37-45`](../src/constants/rndis.rs#L37-L45 "OID_GEN_CURRENT_PACKET_FILTER")). Then the station address ([contracts](contract.md#the-station-address)). Then the
NNET service, with the channel serviced between requests ([`serve.rs:17-20`](../src/serve.rs#L17-L20 "NNET")).

A frame goes out as an RNDIS data message in a free send buffer section,
named in SEND_RNDIS_PACKET on the data channel; the section is that of the host
until its completion ([`link.rs:261-269`](../src/link.rs#L261-L269 "section")). Frames come in as transfer-pages packets naming ranges
of the receive buffer, each an RNDIS message; the driver reads each range,
keeps the frames, notes link indications, and completes the packet so the
host may use the ranges again ([`link.rs:17-23`](../src/link.rs#L17-L23 "channel")). One service pass takes at most 64 packets
(`PACKETS_PER_PASS`), so a host that keeps the ring full cannot hold the
driver from its requests ([`layout.rs:35-38`](../src/constants/layout.rs#L35-L38 "Packets")). A completion the ring has no room for is owed and
sent first next time ([`link.rs:23`](../src/link.rs#L23 "completion")).

## Failure model

Every bring-up step names its failure and gives back what was taken, the
claim last ([`finish.rs:17-19`](../src/setup/finish.rs#L17-L19 "station"), [`driver.rs:47-53`](../src/setup/driver.rs#L47-L53 "grants")). A range past the
receive buffer is passed over ([`link.rs:185-187`](../src/link.rs#L185-L187 "range")) and the packet still completed
([`link.rs:167`](../src/link.rs#L167 "Completed")). A host that holds every section makes a send wait one second, then fail as busy
([`timing.rs:24-25`](../src/constants/timing.rs#L24-L25 "SEND_MS"), [`link.rs:52`](../src/link.rs#L52 "section")). A ring
the host broke stops the driver: it closes the channel, takes its GPADLs
back, gives back the grants and the claim ([`driver.rs:33-44`](../src/setup/driver.rs#L33-L44 "Driver")), and exits 6, a device present
that failed, never EXIT_ABSENT, which the kernel tells as no device present ([`exit.rs:17-20`](../src/constants/exit.rs#L17-L20 "channel"),
[`main.rs:61-63`](../src/main.rs#L61-L63 "serve")).

## State ownership

The capsule owns the channel while it is open, its rings and both buffers,
and the station address it settled ([`driver.rs:17-18`](../src/setup/driver.rs#L17-L18 "capsule")). The VMBus core owns the bus
([`discover.rs:17-20`](../src/discover.rs#L17-L20 "VMBus")); a host that does not confirm a GPADL gone leaves its pages to the kernel,
which keeps them until it does ([`driver.rs:34-35`](../src/setup/driver.rs#L34-L35 "GPADL")).

## Operating rules

- Never report the link up before the station address is settled ([`station.rs:17-19`](../src/station.rs#L17-L19 "station")).
- Never serve the host-assigned address without saying so on the console ([`station.rs:24`](../src/station.rs#L24 "fallback")).
- A send buffer section is that of the host from SEND_RNDIS_PACKET until its
  completion ([`link.rs:261`](../src/link.rs#L261 "section")); a receive range is that of the driver until it completes the packet
  ([`link.rs:21-22`](../src/link.rs#L21-L22 "completes")).
- Never send a frame of its own but the DISCOVERs of the probe ([`probe.rs:25-27`](../src/probe.rs#L25-L27 "DISCOVER")).
