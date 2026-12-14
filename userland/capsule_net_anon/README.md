# capsule_net_anon

## Role

`capsule_net_anon` is the Tor onion routing client (`net.anon`). What it takes from Tor, and
from where, is recorded in `PROTOCOL.md`. The capsule fetches and verifies Tor
microdescriptor consensus from the nine directory authorities of Tor, keeps one TLS link
to one guard, builds three-hop circuits with ntor over CREATE2 and EXTEND2, and carries
RELAY_BEGIN streams to an exit. It sits beside `net.nym` as the second privacy transport and
reaches the network only through `net.tcp`.

```text
SOCKS5 caller (frames 0, 1, 2) API caller (ANO1 header)
 \ /
 +------ service:4484 --------+
 |
 v
+--------------------------- net.anon ----------------------------+
| directory: fetch, inflate, RSA quorum, microdesc match |
| path: guard / middle / exit draw by consensus weights |
| link: one TLS session to the guard, CERTS + Ed25519 chain |
| circuits: CREATE2 / EXTEND2 with ntor, AES-128-CTR, SHA-1 digest |
| streams: RELAY_BEGIN, DATA, END, authenticated v1 SENDME |
+-----------------------------------------------------------------+
 | MkIpcCall | MkIpcCall
 v v
 net.tcp crypto_pool (RSA verify)
 |
 +--> authority DirPort (HTTP) +--> guard ORPort (TLS)
```

## Microkernel contract

The capsule is a userland IPC service:

- `MkIpcRecvFrom` receives requests on `service:4484:net.anon` with a 200 ms timeout
 (`src/server/runner.rs:43`). The same call answers early callers while `net.tcp` is still
 missing (`src/early.rs:44`).
- `MkIpcReply` answers the kernel-attested sender pid (`src/server/respond.rs:32`,
 `src/server/socks/answer.rs:34`). The manifest reply endpoint is
 `reply:4485:endpoint.net.anon.reply`.
- `MkIpcCall` reaches `net.tcp` (`src/tcp_client/envelope.rs:35`) and `crypto_pool` for RSA
 signature checks (`src/directory/verify/frame.rs:47`).
- `MkServiceLookup` resolves `net.tcp` (`src/setup.rs`) and `crypto_pool`
 (`src/directory/verify/frame.rs:32`).
- The libc crypto calls `crypto_random`, `crypto_hash`, `crypto_hmac_sha256`,
 `crypto_hkdf_sha256`, `crypto_x25519_public` and `crypto_x25519_shared` supply entropy,
 SHA-256, HMAC, HKDF and X25519 (`src/crypto/`).
- `MkDebug` writes the `[ANON]` serial markers (`src/trace/`). `MkTimeMillis`, `MkUptimeMs`
 and `MkYield` pace the loops.
- Its wire magic is `0x414E4F31`. Its kernel mirror target is `src/userspace/capsule_net_anon`.

The kernel does not parse cells, hold circuit keys, choose relays, or verify the consensus.

## Interface contract

API operations (`src/protocol/ops.rs`, routed in `src/server/dispatch.rs`):

| Operation | Value | Meaning |
|---|---|---|
| `OP_HEALTHCHECK` | 1 | liveness, empty body |
| `OP_STATUS` | 2 | bootstrap stage, relay count, circuit count, open circuit count, availability and its reason |
| `OP_SYNC_DIRECTORY` | 3 | answered `E_OK`; the idle path already fetches |
| `OP_BUILD_CIRCUIT` | 4 | answered `E_OK`; the idle path already builds |
| `OP_OPEN_STREAM` | 5 | port and host; returns a stream id |
| `OP_SEND` | 6 | stream id and bytes; returns bytes accepted |
| `OP_RECV` | 7 | stream id; returns bytes that have arrived, or the close reason |
| `OP_CLOSE_STREAM` | 8 | send RELAY_END and drop one stream |
| `OP_CLOSE_CIRCUIT` | 9 | send DESTROY and drop a circuit with all its streams |
| `OP_CIRCUIT_PATH` | 10 | IPv4 address and ORPort of each hop of an open circuit |

The same service port also accepts SOCKS5 (RFC 1928) carried as IPC frames
(`src/server/socks/`). A frame whose first byte is 0 (stream bytes), 1 (reset), 2 (numbered
stream bytes), 3 (reset of a named stream: u32 stream) or 4 (numbered bytes on a named
stream: u32 stream, u32 sequence, bytes) goes to the SOCKS front; an API request starts with the magic, whose first byte
is `0x31`, so the two never collide (`src/server/socks/frame.rs`). Host names are sent to the
exit to resolve, so no DNS lookup leaves the machine (`src/server/socks/mod.rs`). Up to 32
SOCKS conversations are held at once (`src/server/socks/front.rs`), each keyed on the
kernel-attested pid and the stream it named, frames 0 to 2 being stream 0
(`src/server/socks/who.rs`); one caller holds at most 8, and the conversations of a caller
that ended are ended with the stream reaper. A numbered frame repeated with no
bytes, or with the same bytes, gets the kept answer; one repeated with new bytes has them
carried, with the answer the caller missed in front (`src/server/socks/kept.rs`).

A greeting that lists the private method `0x80` beside no-authentication marks
its stream as the download of an install (`src/server/socks/wire.rs`); nonos_route_link
`RouteStream::connect_install` sends it. The method is never chosen in reply. Once the
network is up and another circuit is open, one general circuit is drawn ahead as the
warm circuit for installs: only a marked stream takes it, a marked stream takes it
first, it counts against `CIRCUIT_MAX`, and it takes no new stream after
`CIRCUIT_DIRTY_SECONDS` or its first failure (`src/manager/warm_rule.rs`).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x0003c` and `CAPSULE_OPTIONAL_CAPS = 0x100` (`Capsule.mk`):

| Bit | Name | Why |
|---|---|---|
| 0x004 | Network | open sockets through `net.tcp` to relays and authorities |
| 0x008 | IPC | serve `net.anon`, call `net.tcp` and `crypto_pool` |
| 0x010 | Memory | the 32 MiB heap a 3.4 MB consensus is inflated and parsed in |
| 0x020 | Crypto | entropy, SHA-256, HMAC, HKDF and X25519 through the crypto syscalls |
| 0x100 | Debug (optional) | the `[ANON]` serial markers; only a `capsule-serial-debug` build grants it |

It is the same mask as `net.nym`. No FileSystem, Hardware, driver, MMIO, IRQ, DMA, PIO, Admin
or graphics bit is asked for: the capsule never touches a device, a file or a surface.

## Privacy and persistence

- Nothing is written to storage. The consensus, microdescriptors, authority certificates, guard
 choice, link, circuit keys and stream buffers live in the `Manager` heap
 (`src/manager/state/manager.rs`) and end with the process.
- The guard is kept across link losses within one boot, so a dropped connection cannot walk the
 client onto a different relay. It is replaced after three failures, where a link that breaks
 within 30 s of opening counts as one (`src/manager/guard.rs`, `src/path/guard_pick.rs`). Up to
 eight guards this boot gave up on are remembered, and a redraw avoids each of them and its
 /16. It is not kept across reboots.
- Streams of different apps never share a circuit (`src/circuit/isolation.rs`). Each stream
 carries an isolation key: the process of the caller (the thread group of the pid the kernel gives
 with the request, which the caller cannot choose), and an optional tag the caller adds to divide its own streams (over
 SOCKS, the RFC 1929 username and password; over IPC, `OP_OPEN_STREAM_TAGGED`). A circuit
 takes the key of the first stream sent down it and keeps it until it is torn down; a stream
 of another key waits for a circuit of its own, and a kept rendezvous circuit to an onion
 service is reused only by its own key. A tag never joins two pids.
- Host names travel inside RELAY_BEGIN to the exit; the capsule does no local DNS.
- `OP_CIRCUIT_PATH` returns relay addresses, never identity keys
 (`src/server/handlers/path.rs`).
- The serial log names authority addresses and the guard address
 (`link open to guard <addr>`, `src/manager/link_tick.rs:47`) and stream and circuit ids. It
 does not log destination hosts, destination ports or stream payloads.
- Up to 64 pairs of exit identity and port, an exit that ended a stream to that port before
 it connected, are remembered for the boot so no draw for the port takes that exit again
 (`src/path/refused.rs`). No host is kept, and nothing is written.
- A one-hop or two-hop circuit is not offered: `HOPS` is fixed at 3
 (`src/protocol/limits.rs`).

## Runtime lifecycle

1. `heap_init`, or exit with status 1 (`src/main.rs`).
2. `early::wait_for_setup` looks up `net.tcp` every 250 ms with no bound, answering any request
 that arrives meanwhile with `E_NO_TCP` rather than dropping it (`src/early.rs`).
3. `server::run` serves requests and runs the idle work at least every 200 ms
 (`src/server/idle.rs`), in this order: directory, link, retire, circuit build, pump, SENDME.
4. Bootstrap stages are `Cold`, `Anchored`, `Joining`, `Ready`. A consensus is refetched once
 `fresh_until` passes. Meanwhile the relays in hand keep serving, and the new set replaces them
 in one step once all its microdescriptors are in and it draws a path
 (`src/manager/refresh_rule.rs`). No relay is used after `valid_until`.
 Every answer also says whether Tor is available (`src/manager/availability_rule.rs`):
 starting, up, or unavailable with a reason. A cold start that has no directory 300 s after
 it began, or a directory with no link to any guard for 120 s, is unavailable; so is an
 expired directory, and a network that requires a newer client (said at once by a signed
 consensus). The reasons are wire values: 1 no network, 2 no authority answered, 3 nothing
 served verified, 4 the network requires a newer client, 5 no guard reachable, 6 directory
 expired. While unavailable, `OP_OPEN_STREAM` answers
 `E_UNAVAILABLE` and a SOCKS CONNECT is answered with reply `0x0A` (outside RFC 1928
 assigned codes), both at once, and the SOCKS status answer is format 2: format 1 then
 availability and reason. The bootstrap never stops trying, and the next success makes Tor
 available again. Nothing falls back to another route: callers say Tor is unavailable and
 why. Each change is one serial line: `[ANON] state Starting`, `[ANON] state Up`, or
 `[ANON] state Unavailable reason=<word>` (`network-down`, `no-authority`, `no-quorum`,
 `outdated`, `no-guard`, `stale`, `no-path`), and the `OP_STATUS` stage byte is 4 while unavailable.
5. At most 3 circuits (one working, one building, one being torn down) and 32 streams, at most
 half of them per owner (`may_open`, `src/stream/owned.rs`). A circuit stops taking new
 streams after 600 s and is retired after 2 failed streams (`src/protocol/limits.rs`).
 A stream goes down a circuit the policy summary of whose exit takes its port. With none, it
 waits up to 45 s while one is drawn for that port, and with three held an idle one that is
 not the warm circuit is torn down to make room (`src/manager/out/wait.rs`,
 `src/manager/out/waiting.rs`, `src/manager/out/room.rs`). An END before CONNECTED with
 reason 4, 7, 8, 9 or 11 sends the open, and up to 8 KiB sent behind it, once more to
 another exit that takes the port (`src/manager/out/again.rs`, `src/stream/again.rs`).
6. Every turn also ends the streams of API callers that have ended (`src/server/reap.rs`), and
 every 5 s or on a change of stage posts a route report to the attest service
 (`src/server/report/`). The report names no relay; the board takes it only from `net.anon`
 holding Network.
7. The SENDME of a stream is withheld once its unread buffer passes one stream increment, and a
 circuit once its streams pass one circuit increment, bounding heap use by a slow reader.

## Failure model

Every refusal has its own errno (`src/protocol/errno.rs`):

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

A frame that does not parse still gets a reply (`src/server/runner.rs:64`). A consensus with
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
 (`src/directory/microdesc/summary.rs`, `src/path/ports.rs`); ports 80 and 443 keep the rule
 that both web ports are let out.
- RELAY_BEGIN streams with authenticated v1 SENDMEs (`src/stream/`, `src/circuit/window.rs`).
- Directory client for the microdescriptor consensus from the nine v3 directory authorities of Tor
 over their DirPorts, with zlib inflate, authority certificate anchoring to hardcoded v3
 identities, an RSA signature quorum of five of nine, and microdescriptors kept only when their
 digest matches the consensus
 (`src/directory/`, `src/manager/dir_*.rs`).
- SOCKS5 front on the service port (`src/server/socks/`).

## Wire format

API requests and replies share a 20-byte little-endian header (`src/server/parse_req.rs`,
`src/server/respond.rs`):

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

## State ownership

`net.anon` owns everything in `Manager` (`src/manager/state/manager.rs`): bootstrap stage and
retry time, anchored authority certificates, consensus entries, matched microdescriptors,
usable relays and weights, freshness and validity times, the single guard link, the circuit and
stream tables, id counters and cursors, and the chosen guard. `net.tcp` owns the TCP
connections. `crypto_pool` owns RSA verification. The kernel owns none of it.

Each stream belongs to the pid that opened it (`src/stream/owned.rs`). `OP_SEND`, `OP_RECV` and
`OP_CLOSE_STREAM` answer only that pid, and another caller naming the id gets `E_NO_STREAM`.
`OP_CLOSE_CIRCUIT` is refused while the circuit carries a stream another caller opened. Streams
the SOCKS front opens belong to the front, which keeps its own map per caller, so no API request
reaches them. `anon_ntor_proofs/src/tests/stream_owner_tests.rs` holds this.

## Operating rules

- Reach the network only through `net.tcp`; never hold a device or a direct socket.
- Three hops, always.
- Use a consensus only with a majority of authority signatures and only inside its validity
 window.
- One link to one guard, shared by all circuits.
- Answer every request, including malformed and early ones.
- Do not log destinations or payloads, and do not persist any state.

## Release target

The finished capsule bootstraps from the authorities, keeps a verified consensus fresh, builds
and rotates three-hop circuits, carries SOCKS5 and API streams with correct flow control, and
fails each request with the specific errno for its cause, with no state surviving the process
and no routing logic in the kernel.

## Release evidence

- `anon_ntor_proofs`: 126 tests pass on main (
 ). It includes the `ntor` of the capsule, `path/draw.rs`,
 `link/step.rs`, SHA-1, SHA-256 and `manager` sources by `#[path]`
 (`userland/anon_ntor_proofs/src/lib.rs`).
- `anon_link_proofs`: red on main in (rc 101), recorded as
 for want of `vectors/certs_cell.bin`. That vector is in the tree now, with `tls_leaf.der` and
 `source.txt`; no committed log shows the crate passing on it.
- No booted run and no live network log is committed yet; Nym and Tor are listed as not run.

## Release checklist

- `anon_link_proofs` green on its committed vector, in a committed log.
- `anon_ntor_proofs` stays green.
- A booted run logs consensus quorum, `link open to guard`, `circuit open` and a stream that
 returns data, committed in a log.
- A pcap of that run shows no traffic other than to authorities and the guard.
- Static gate passes for this README and the capsule manifest.

## Explicit non-goals today

Not implemented, as listed in `PROTOCOL.md`: conflux, congestion control, ntor v3 and TAP. Also
not here: IPv6 relay addresses, a persisted guard or consensus, bridges or pluggable
transports, and the fallback directory mirrors of Tor: the client bootstraps from the authorities'
DirPorts, where the client of Tor asks fallback relays over their ORPort first.

## Verification

- Static gate: `bash nonos-ci/run-static-checks.sh`
- Build: `make -B nonos-mk-net-anon`
- Kernel profile: `cargo check --no-default-features --features microkernel-desktop-base`
- Route report: `cd userland/route_proof_proofs && cargo test --release`
- Host proofs: `cd userland/anon_ntor_proofs && cargo test --release` and
 `cd userland/anon_link_proofs && cargo test --release`
- Runtime proof: boot with networking, watch the `[ANON]` serial markers reach `circuit open`,
 then fetch a page through the SOCKS front.

See [How the Nym and Tor transports are built](../../docs/security/anonymity-transports.md).
