# capsule_net_raw

## Role

`capsule_net_raw` is `net.raw`, the raw sockets of a lab build. A client holding
RawNetInject sends IPv4 packets it built itself on the lab card; a client
holding RawNetCapture reads the frames that card hears. The lab card is a
second card, separate from the uplink of the person, that the kernel holds to
`net.raw` alone. No stack capsule is involved: `net.raw` talks to the lab
card driver directly and builds only the Ethernet and ARP framing around a
the packet of the client.

```text
client capsule (RawNetInject / RawNetCapture)
    |
    | NRAW v1 requests over MkIpc (MkIpcCall -> MkIpcRecvFrom / MkIpcReply)
    v
net.raw -- MkCapCheck on the bits of the caller for every OPEN, SEND, RECV
    |     -- nonos_raw_packet::admit, per-socket token bucket, lab ARP
    |     -- 128-frame capture ring, 32-entry neighbour table
    |
    |-- NNET v1 over MkIpcCall --> driver.virtio_net1 --> lab card (lab segment)
    |
    '-- NCMP op 0x000A over MkIpcCall --> compositor (privacy band, raw network mark)
```

Only a kernel built with `nonos-lab-raw-net` builds it in: the feature
`nonos-capsule-net-raw` requires it, and the `lab` profile is the one profile
that turns it on (`docs/build/profiles.md`).

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS := 0xC00000000019`: CoreExec (`0x01`), IPC (`0x08`),
  Memory (`0x10`), RawNetInject (bit 46) and RawNetCapture (bit 47).
  `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, for the `[CAP-DENY]` line a refused
  caller leaves. The kernel mirror (`src/userspace/capsule_net_raw/spawn.rs`)
  requests CoreExec, IPC, Memory, `serial_debug_cap()`, RawNetInject and
  RawNetCapture.
- service `service:4452:net.raw`, reply `reply:4453:endpoint.net.raw.reply`;
  feature `nonos-capsule-net-raw`, namespace `systems.nonos.net.raw`.
- `CAPSULE_DEV_ONLY := 1`: no release lane signs or enrolls it.
- Syscalls: `MkArgs` (`mk_args`) for the lab at start; `MkIpcRecvFrom` and
  `MkIpcReply` to serve its port; `MkIpcCall` (`mk_ipc_call`,
  `mk_ipc_call_timeout`) to the lab card driver and the compositor;
  `MkServiceLookup` to find both; `MkCapCheck` (`mk_cap_check`) for each
  the bits of the caller; `MkPidAlive` for socket leases; `MkTimeMillis` for leases,
  rates and the neighbour table; `MkDebug` for `[CAP-DENY]`; `MkExit` when the
  heap does not initialise. `userland/net_raw_proofs` (`src/manifest`) holds
  each of these calls against the bits the manifest asks for.

## Interface contract

The wire is `nonos_raw_wire`, shared with every client. Four ops:

| Op | Value | Bits the caller must hold | Body | Reply body |
|---|---|---|---|---|
| `OP_OPEN` | 1 | RawNetInject for `WANT_INJECT` (1), RawNetCapture for `WANT_CAPTURE` (2) | `want` u32 | handle u32 |
| `OP_SEND` | 2 | RawNetInject, checked again on every send | handle u32, then one whole IPv4 packet | none, or one reason byte on `E_REFUSED` |
| `OP_RECV` | 3 | RawNetCapture, checked again on every take | handle u32 | missed u32, then one Ethernet frame |
| `OP_CLOSE` | 4 | none: only the holder of the socket can close it | handle u32 | none |

Statuses (`nonos_raw_wire/src/status.rs`): `E_OK` 0, `E_BAD` -1, `E_PERM` -2,
`E_NO_LAB` -3, `E_FULL` -4, `E_HANDLE` -5, `E_REFUSED` -6, `E_RATE` -7,
`E_AGAIN` -8, `E_IO` -9, `E_INDICATOR` -10. Refusal reasons for `E_REFUSED`:
`REASON_MALFORMED` 1, `REASON_SHAPE` 2, `REASON_SOURCE` 3,
`REASON_DESTINATION` 4, `REASON_PROTOCOL` 5.

## Authority

The kernel withholds RawNetInject and RawNetCapture from every capsule unless
the kernel was built with `nonos-lab-raw-net`
(`src/kernel_core/process_spawn/capsule_spawn/runner/lab_net.rs`), and the
build refuses that feature beside `nonos-release` or `nonos-production`.
`net.raw` holds both bits so that the compositor lights the band raw network
mark for it; it does not use them to reach anything itself. Its clients'
authority is checked by `net.raw` with `MkCapCheck` on each request.

The kernel lets `net.raw` alone send to `driver.virtio_net1`, and `net.raw` is
on the list of no other card, so it cannot reach the card of the person
(`src/services/registry/held_cards.rs`, `LAB_CARD`). The lab card is the
PCI function at `NONOS_LAB_NIC_BDF`, fixed when the kernel is built
(`build_lab_nic.rs`).

## Privacy and persistence

RawNetCapture reads every frame the lab card hears, other hosts' among them.
While any socket is open, the privacy band of the compositor shows the raw network
mark (two arrows, red). The mark is asked for before a socket exists: if the
compositor does not answer that the mark is shown, `OP_OPEN` returns
`E_INDICATOR` and nothing opens. The mark goes out when the last socket closes
or lapses.

Captured frames are kept in memory only, in a ring of the last 128 frames.
Frames are added only while a capturing socket is open. A new socket starts at
the head of the ring and cannot read frames heard before it opened. Frames already
in the ring are not wiped when the last socket closes; they stay in the
the memory of the process until they are overwritten or the process ends. Nothing is
logged or written to storage, apart from the `[CAP-DENY]` line, which names the
the pid of caller, the op and the bits asked.

## Runtime lifecycle

Init spawns `net.raw` after the lab card driver
(`src/userspace/init/spawn_plan/network/spawn_raw.rs`). Its arguments are the address of the lab card and the lab networks, `NONOS_LAB_ADDR` and
`NONOS_LAB_NETS` from the build of the kernel (`lab_args.rs` in the mirror).
`_start` initialises the heap and enters the loop in `src/server/main_loop.rs`:
wait up to 5 ms for a request, answer it, take up to 64 frames from the card
(learning ARP, answering ARP for the lab address, filling the ring), then close
any socket whose holder has ended or that has not been used for 10 s. It does
not exit and is not restarted.

The driver of the lab card is looked up at the first `OP_OPEN`, and its MAC address
read then; the result is kept for the life of the process.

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
  second (`src/clients/mod.rs`).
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
(`src/card/wire.rs`). Toward the compositor it sends the NCMP capture notice
shared with the camera and microphone drivers
(`userland/capsule_driver_uvc/src/indicator.rs`) with kind 3.

## State ownership

`net.raw` owns, in memory, for the life of the process: the lab configuration
from its arguments, the lab card driver port and MAC, the socket table, the
capture ring, the neighbour table and whether the mark is lit
(`src/server/mod.rs`, `Served`). Nothing is shared with another capsule and
nothing is on disk.

## Operating rules

- A socket is used, renewed and closed only by the pid that opened it.
- The raw bits are checked with the kernel on every open, send and receive, so
  a revoked bit stops the next request.
- The mark is shown before any socket exists; no mark, no socket.
- Every packet is admitted against the lab before it is framed; the client
  cannot set the Ethernet header.
- A socket whose holder ends, or that is idle for 10 s, is closed.

## Release target

None. `CAPSULE_DEV_ONLY := 1`, and the kernel feature it depends on is refused
in a release or production build. It exists for development images built with
the `lab` profile.

## Release evidence

- `userland/net_raw_proofs` mounts the `clients` of the capsule, `lab`, `neigh`
  and `ring` files and the wire crate, and tests them on the host; it also
  checks each syscall the capsule makes against its manifest. Two fuzz targets,
  `net_raw_wire` and `net_raw_hear`, are under its `fuzz/`.
- `userland/kernel_proofs` (`lab_net`, `lab_cards`) checks that a non-lab
  kernel withholds the raw bits, that only this capsule and `lab.probe`
  manifests and spawns name them, and that only a lab build spawns and pins the
  the driver of lab card.
- The attack capsule (`userland/capsule_attack/src/raw_net`) opens `net.raw`
  without the raw bits and expects `E_PERM` in a lab image, and no `net.raw` in
  any other.
- `userland/capsule_lab_probe` scans the host of the lab through `net.raw` at boot
  of a lab image and reports on the serial line.

## Release checklist

- [ ] `CAPSULE_REQUIRED_CAPS` in `Capsule.mk` and the mirror `requested_caps`
      agree (`scripts/check_mirror_caps.py`).
- [ ] `net_raw_proofs` and the `lab_net` and `lab_cards` tests in
      `kernel_proofs` pass.
- [ ] No profile other than `lab` turns on `nonos-lab-raw-net`.
- [ ] A lab boot shows `lab.probe` `done: the lab segment only` line.

## Explicit non-goals today

- No IPv6, and no packet that is not TCP, UDP or non-error ICMP.
- No sending with a source other than the address of the lab card, or to anything
  outside the lab networks.
- No capture filter: a capturing socket gets every frame the card hears.
- No access to the card of the person, and no release build.
- No re-lookup of the driver of the lab card if it restarts after the first open.

## Verification

The cap masks are in `Capsule.mk` and `src/userspace/capsule_net_raw/spawn.rs`;
the wire in `userland/nonos_raw_wire`; admission and rate in
`userland/nonos_raw_packet`. The `MkIpc*` calls (`mk_ipc_recv_from`,
`mk_ipc_reply`, `mk_ipc_call`, `mk_ipc_call_timeout`) and `mk_service_lookup`
are its IPC surface, alongside `mk_args`, `mk_cap_check`, `mk_pid_alive`,
`mk_time_millis`, `mk_debug` and `mk_exit`. Host tests: `cargo test` in
`userland/net_raw_proofs`. See
[the frame path](../../docs/drivers/ethernet/frame-path.md) and
[the capability bits](../../docs/kernel/capabilities-what-each-bit.md).
