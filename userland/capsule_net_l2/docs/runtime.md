# capsule_net_l2: lifecycle, failures, the wire and operating rules

This page covers the runtime lifecycle, the failure model, the surface implemented today, the wire format, state ownership and the operating rules.

## Runtime lifecycle

`_start` ([`src/main.rs`](../src/main.rs)) initialises the heap, then loops `setup::run` behind
`MkYield` until a NIC is found. `first_available` ([`src/setup/discover.rs`](../src/setup/discover.rs))
binds the first of `NIC_CANDIDATES` the registry knows, probed by
`MkServiceLookup`: `driver.virtio_net0`, `driver.e1000_0`, `driver.rtl8169_0`,
`driver.rtl8139_0`. it binds no Wi-Fi card. once bound it serves inbox 0 forever
([`src/server/runner.rs`](../src/server/runner.rs)), one request at a time. it is not restarted and the NIC
binding does not move during a boot.

## Failure model

a request that fails header parsing is still answered, under the op and request
id it names, or under zeros when it is too short (`refused` in
[`src/protocol/decode.rs`](../src/protocol/decode.rs)). an unknown op gets `E_BAD_OP`. a caller that is not
the bound owner of the named service gets `E_PERM`. with no link the data-plane
ops return `E_NO_LINK`; a poll with nothing waiting returns `E_RX_EMPTY`; an ARP
miss returns `E_NO_NEIGHBOUR` after a broadcast request goes out, so the caller
asks again. if the heap cannot initialise at start, `_start` calls
`mk_exit(1)` and the capsule does not register.

## Current implemented surface

the seven ops above, each with a handler in `src/server/handlers`. ARP
([`src/arp/handle.rs`](../src/arp/handle.rs)) ignores any operation but request and reply and any
sender whose MAC is zero or a group address; it learns a sender only when the
address is one a neighbour can hold (not 0/8, loopback, 224 and up, or the machine),
only when the binding was solicited, and never rebinds a known address to a new
MAC; it answers a request for the local address once `OP_SET_IP` has set one.
the cache holds `ENTRY_CAP`, 64 entries, and evicts the oldest.

## Wire format

the 20-byte v1 envelope ([`src/protocol/header.rs`](../src/protocol/header.rs)): `u32` magic
(`0x4E4C3200`), `u16` version (1), `u16` op, `u16` flags (unused on a request,
errno on a response), `u16` reserved, `u32` request_id, `u32` payload_len, then
the payload. `IPC_PAYLOAD_MAX` is `ETH_FRAME_MAX + 64`, the 1514-byte max
ethernet frame plus a 64-byte margin ([`src/protocol/limits.rs`](../src/protocol/limits.rs)), so a caller can
wrap one full-MTU frame per message without splitting. downstream, the NIC
driver capsule speaks its own 20-byte "NNET" v1 envelope
([`src/nic_client/wire.rs`](../src/nic_client/wire.rs)), reached with `MkIpcCall`.

## State ownership

the capsule owns the bound NIC port and pid, the local MAC, the configured IPv4
address for ARP, and the ARP neighbour cache ([`src/state.rs`](../src/state.rs),
`src/arp/cache`). all of it lives in memory for the life of the process. it owns
no packet buffers beyond the single request and reply slabs the runner holds.

## Operating rules

- one NIC per boot. it binds the first candidate found and does not move to
  another.
- it reads the card only when a caller polls with `OP_POLL_FRAME`: nothing is
  received while no one asks.
- only `net.ip` and `net.dhcp.client` may send or poll frames; only
  `net.dhcp.client` may set the local address.
- adding a NIC class is one line in `NIC_CANDIDATES`; the data plane upstream
  sees no difference.
