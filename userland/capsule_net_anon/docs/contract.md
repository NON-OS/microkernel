# capsule_net_anon: microkernel and interface contracts

This page covers what the capsule asks of the microkernel, the interface it
serves, and the authority it holds.

## Microkernel contract

The capsule is a userland IPC service:

- `MkIpcRecvFrom` receives requests on `service:4484:net.anon` with a 200 ms timeout
 (`userland/capsule_net_anon/src/server/runner.rs:43`). The same call answers early callers while `net.tcp` is still
 missing (`userland/capsule_net_anon/src/early.rs:44`).
- `MkIpcReply` answers the kernel-attested sender pid (`userland/capsule_net_anon/src/server/respond.rs:32`,
 `userland/capsule_net_anon/src/server/socks/answer.rs:34`). The manifest reply endpoint is
 `reply:4485:endpoint.net.anon.reply`.
- `MkIpcCall` reaches `net.tcp` (`userland/capsule_net_anon/src/tcp_client/envelope.rs:35`) and `crypto_pool` for RSA
 signature checks (`userland/capsule_net_anon/src/directory/verify/frame.rs:47`).
- `MkServiceLookup` resolves `net.tcp` (`userland/capsule_net_anon/src/setup.rs`) and `crypto_pool`
 (`userland/capsule_net_anon/src/directory/verify/frame.rs:32`).
- The libc crypto calls `crypto_random`, `crypto_hash`, `crypto_hmac_sha256`,
 `crypto_hkdf_sha256`, `crypto_x25519_public` and `crypto_x25519_shared` supply entropy,
 SHA-256, HMAC, HKDF and X25519 (`src/crypto/`).
- `MkDebug` writes the `[ANON]` serial markers (`src/trace/`). `MkTimeMillis`, `MkUptimeMs`
 and `MkYield` pace the loops.
- Its wire magic is `0x414E4F31`. Its kernel mirror target is `src/userspace/capsule_net_anon`.

The kernel does not parse cells, hold circuit keys, choose relays, or verify the consensus.

## Interface contract

API operations (`userland/capsule_net_anon/src/protocol/ops.rs`, routed in `userland/capsule_net_anon/src/server/dispatch.rs`):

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
is `0x31`, so the two never collide (`userland/capsule_net_anon/src/server/socks/frame.rs`). Host names are sent to the
exit to resolve, so no DNS lookup leaves the machine (`userland/capsule_net_anon/src/server/socks/mod.rs`). Up to 32
SOCKS conversations are held at once (`userland/capsule_net_anon/src/server/socks/front.rs`), each keyed on the
kernel-attested pid and the stream it named, frames 0 to 2 being stream 0
(`userland/capsule_net_anon/src/server/socks/who.rs`); one caller holds at most 8, and the conversations of a caller
that ended are ended with the stream reaper. A numbered frame repeated with no
bytes, or with the same bytes, gets the kept answer; one repeated with new bytes has them
carried, with the answer the caller missed in front (`userland/capsule_net_anon/src/server/socks/kept.rs`).

A greeting that lists the private method `0x80` beside no-authentication marks
its stream as the download of an install (`userland/capsule_net_anon/src/server/socks/wire.rs`); nonos_route_link
`RouteStream::connect_install` sends it. The method is never chosen in reply. Once the
network is up and another circuit is open, one general circuit is drawn ahead as the
warm circuit for installs: only a marked stream takes it, a marked stream takes it
first, it counts against `CIRCUIT_MAX`, and it takes no new stream after
`CIRCUIT_DIRTY_SECONDS` or its first failure (`userland/capsule_net_anon/src/manager/warm_rule.rs`).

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
