# capsule_net_raw: failures, surface, wire and state

This page covers how the capsule fails, what it implements today, the frames
it carries, and the state it owns.

## Failure model

- Arguments that do not read as a lab (an address inside one of up to four
  networks, each a strict network with a prefix of at least /1): every open and
  send returns `E_NO_LAB`.
- Lab card driver not running, or not answering its MAC address: `E_NO_LAB`.
- A request that does not parse as a whole NRAW v1 request gets no reply. A
  well-formed request with a body of the wrong length gets `E_BAD`.
- Missing bits: `E_PERM` and a `[CAP-DENY]` line. A handle that is not the
  those of caller, or not open for the op asked: `E_HANDLE`.
- All eight sockets taken: `E_FULL`.
- A packet that fails admission: `E_REFUSED` with the reason byte. Over the
  the rate of the socket: `E_RATE`.
- The MAC of Destination unknown: an ARP request is sent and `E_AGAIN` returned; the
  client sends again. Nothing captured yet: `E_AGAIN`.
- The driver does not take the frame, or does not answer within 8 ms: `E_IO`.
- A capturing socket that falls more than 128 frames behind skips to the oldest
  frame kept, and the reply says how many it missed.
- Heap initialisation fails: `mk_exit(1)`.

## Current implemented surface

- Admission (`nonos_raw_packet::admit`): the packet is a whole IPv4 packet with
  a valid header checksum, a total length equal to the bytes given, not a
  fragment, TTL above 0; its source is the address of the lab card; its destination
  is a host on a lab network (not the card itself, a network or broadcast
  address, multicast, loopback, 0.0.0.0 or 255.255.255.255); it carries TCP,
  UDP or ICMP with a valid checksum, and an ICMP message is not an error
  report.
- Rate: a token bucket per socket, 256 packets of burst and 500 packets a
  second (`userland/capsule_net_raw/src/clients/mod.rs`).
- Sockets: eight slots; a handle is the slot and a 24-bit generation, so a
  closed handle does not name a later socket.
- ARP: a 32-entry neighbour table, entries valid for 60 s. Only ARP addressed
  to the lab address is learned from; requests for it are answered.
- Capture ring of 128 frames, a cursor per socket.

## Wire format

NRAW version 1, little-endian. A request is a 16-byte header: `u32` magic
`0x4E524157` ("NRAW"), `u16` version 1, `u16` op, `u32` request id, `u32` body
length; then the body, exactly that long. A reply is the same header with body
length `4 + n`, then an `i32` status, then `n` bytes of body. The largest
request is 16 + 4 + 1500 bytes, the largest reply 16 + 4 + 4 + 1514.

Toward the driver of the lab card, `net.raw` uses the NNET v1 header (magic
`0x4E4E4554`, 20 bytes) with ops `MAC_ADDRESS` (3), `TX_PACKET` (4) and
`RX_PACKET` (5), and checks each reply magic, op, request id and status
(`userland/capsule_net_raw/src/card/wire.rs`). Toward the compositor it sends the NCMP capture notice
shared with the camera and microphone drivers
(`userland/capsule_driver_uvc/src/indicator.rs`) with kind 3.

## State ownership

`net.raw` owns, in memory, for the life of the process: the lab configuration
from its arguments, the lab card driver port and MAC, the socket table, the
capture ring, the neighbour table and whether the mark is lit
(`userland/capsule_net_raw/src/server/mod.rs`, `Served`). Nothing is shared with another capsule and
nothing is on disk.
