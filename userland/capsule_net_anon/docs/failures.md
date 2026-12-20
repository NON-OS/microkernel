# capsule_net_anon: failures, surface and wire format

This page covers how the capsule fails, what it implements today, and the
frames it carries.

## Failure model

Every refusal has its own errno (`userland/capsule_net_anon/src/protocol/errno.rs`):

| Errno | Value | Cause |
|---|---|---|
| `E_BAD_MAGIC` / `E_BAD_VERSION` / `E_BAD_OP` / `E_BAD_LEN` | 1 to 4 | malformed request |
| `E_NO_TCP` | 5 | `net.tcp` not yet registered |
| `E_NO_DIRECTORY` | 6 | bootstrap not `Ready` |
| `E_NO_PATH` | 7 | consensus read but no relay fills a position |
| `E_NO_LINK` | 8 | no TLS link to a guard |
| `E_TABLE_FULL` | 9 | stream table full |
| `E_NO_CIRCUIT` / `E_NO_STREAM` | 10, 11 | unknown or not open |
| `E_RX_EMPTY` | 14 | nothing has arrived yet |
| `E_STREAM_CLOSED` | 15 | stream ended; body is reason, retry-another-exit flag, clean flag |
| `E_DIRECTORY_STALE` | 18 | consensus past `valid-until` |
| `E_WOULD_BLOCK` | 20 | send window closed; wait for a SENDME |
| `E_NO_EXIT` | 26 | no exit in the consensus lets the port out |
| `E_UNAVAILABLE` | 27 | Tor is unavailable; body is the reason (below); not worth asking again at once |

A frame that does not parse still gets a reply (`userland/capsule_net_anon/src/server/runner.rs:64`). A consensus with
fewer than a majority of authority signatures (`REQUIRED_SIGNATURES`, 5 of 9) is rejected.
A lost link drops every circuit on it; the next idle turn reconnects to the same guard.

## Current implemented surface

As recorded in `PROTOCOL.md`, "What this capsule implements":

- ntor only, over CREATE2 and EXTEND2. No TAP.
- Link protocol 4 or 5, with the CERTS cell and Ed25519 certificate chain checked
 (`src/link/`).
- Three-hop circuits over guard, middle and exit, drawn by consensus bandwidth weights, with a
 whole /16 and a whole family (`family-ids`) excluded per path, beyond a single relay identity
 (`src/path/`). The exit is drawn by
 the port of the stream from the microdescriptor policy summary of each relay, kept to 64 ranges
 (`userland/capsule_net_anon/src/directory/microdesc/summary.rs`, `userland/capsule_net_anon/src/path/ports.rs`); ports 80 and 443 keep the rule
 that both web ports are let out.
- RELAY_BEGIN streams with authenticated v1 SENDMEs (`src/stream/`, `userland/capsule_net_anon/src/circuit/window.rs`).
- Directory client for the microdescriptor consensus from the nine v3 directory authorities of Tor
 over their DirPorts, with zlib inflate, authority certificate anchoring to hardcoded v3
 identities, an RSA signature quorum of five of nine, and microdescriptors kept only when their
 digest matches the consensus
 (`src/directory/`, `src/manager/dir_*.rs`).
- SOCKS5 front on the service port (`src/server/socks/`).

## Wire format

API requests and replies share a 20-byte little-endian header (`userland/capsule_net_anon/src/server/parse_req.rs`,
`userland/capsule_net_anon/src/server/respond.rs`):

| Offset | Size | Field |
|---|---|---|
| 0 | 4 | magic `0x414E4F31` |
| 4 | 2 | version `1` |
| 6 | 2 | op |
| 8 | 2 | errno (reply) |
| 10 | 2 | reserved, zero |
| 12 | 4 | request id, echoed |
| 16 | 4 | payload length, at most 32 KiB |

Bodies, all integers little-endian:

- `OP_OPEN_STREAM`: port `u16`, then host bytes. Reply: stream id `u16`. Isolated by the
 the pid of the sender alone.
- `OP_OPEN_STREAM_TAGGED` (13): port `u16`, tag length `u8`, tag, then host bytes. Reply as
 `OP_OPEN_STREAM`. Isolated by the sender pid and the tag.
- `OP_SEND`: stream id `u16`, then bytes. Reply: bytes accepted `u32`.
- `OP_RECV`: stream id `u16`. Reply: bytes, or on close reason `u8`, retry-another-exit `u8`,
 clean `u8`.
- `OP_CLOSE_STREAM`: stream id `u16`. `OP_CLOSE_CIRCUIT`: circuit id `u32`.
- `OP_STATUS` reply: stage `u8` (4 while unavailable), relays `u32`, circuits `u32`, open circuits `u32`, availability `u8`
  (0 starting, 1 up, 2 unavailable), reason `u8` (0 unless unavailable).
- `OP_CIRCUIT_PATH`: circuit id `u32`. Reply: circuit id `u32`, hop count `u8`, then per hop
 IPv4 `[u8; 4]` and ORPort `u16`.

On the relay side the capsule speaks Tor link cells: 514-byte network cells with a 509-byte
payload and an 11-byte relay header, as listed in `PROTOCOL.md`.
