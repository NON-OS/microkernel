# capsule_net_nym: wire, state, rules and release

This page gives the IPC and packet formats, the state the capsule owns, its operating rules, and its release target, evidence and checklist.

## Wire format

### IPC

Requests and replies share a 20-byte little-endian header (`userland/capsule_net_nym/src/server/parse_req.rs`,
`userland/capsule_net_nym/src/server/respond.rs`): magic `0x4E594D31` at 0, version `1` at 4, op at 6, errno (reply)
at 8, reserved at 10, request id at 12, payload length at 16. Bodies are at most 32 KiB
(`userland/capsule_net_nym/src/protocol/limits.rs`); a longer reassembled reply is handed over across several reads.
`OP_RECV_BATCH` (body: session id, then optionally the most milliseconds to wait on an empty
link) answers with every queued message that fits, as records of a flag byte, a little endian
u32 length and the bytes (`userland/capsule_net_nym/src/protocol/batch.rs`); a message too long for one answer goes
as pieces flagged as beginning and continuing it, so a reader never takes a piece for a whole.

### Packet format

Sphinx, matching the wire format of Nym so a live gateway reads the traffic of net.nym.

| | bytes |
|---|---|
| header | 348 |
| payload | 2065 |
| total | 2413 |

The header is `32` ephemeral key, `16` integrity MAC and `300` encrypted
routing info, asserted at compile time in `userland/capsule_net_nym/src/sphinx/constants/sizes.rs`.
Routing information is layered so each hop strips one block and learns only
its predecessor and successor. Payloads use LIONESS wide block encryption,
ChaCha20 for the stream halves and Blake2b for the hash halves, matching
`NymLionessDigest`.

## State ownership

`net.nym` owns the session table, client identity, gateway state and shared key, SURB and
reply-key stores, replay window, credential, installed authority, timing policy and topology
(`userland/capsule_net_nym/src/state`, `userland/capsule_net_nym/src/topology`). `net.tcp` owns TCP connections. `net.dhcp.client` owns the
lease. The kernel owns none of it.

## Operating rules

- Never open a session over a topology the gate has not admitted.
- Reach the network only through `net.tcp`.
- Control ops only from the pid registered as `net.admin`.
- Dial gateways one candidate per idle moment, with backoff.
- Hold one client to `PER_OWNER` sessions, half the table, so no client can refuse every
 other program a session.
- Close the sessions of a client that ended without closing them, with their keys and unread
 replies: looked for every two seconds, and at once when a session cannot be opened
 (`userland/capsule_net_nym/src/server/reap.rs`, `userland/capsule_net_nym/src/state/table/ended.rs`).
- Do not persist identity, keys, routes or traffic.

## Release target

The finished capsule bootstraps a topology, binds a gateway, carries `capsule_socks5` streams
through three mix layers with SURB replies, answers every request including malformed and early
ones, and keeps all mixnet state in this process.

## Release evidence

Crypto is pinned by known answer tests that run against the modules of this capsule, pulled in by `#[path]` so they cannot drift from the shipping code.

 cd tests/live_gateway && cargo test

POLYVAL carries RFC 8452 vectors specifically because a wrong implementation
is not visibly wrong: it produces a stable, self consistent tag that verifies
against itself and against nothing else.

`tests/live_gateway` also holds an interop runner that speaks to a real
gateway. It is not part of the unit run, since it needs the network.

Committed logs:

- `nym_topology_proofs`: 19 tests pass on main
. It runs the capsule
 `topology/draw.rs`, `json/` and `directory_sync/` sources by `#[path]`.
- `capsule_socks5_proofs`: 65 tests pass on main
.
- No committed log of the `tests/live_gateway` unit run or interop runner, no booted run and
 no pcap; Nym and Tor are listed as not run.

## Release checklist

- `tests/live_gateway` unit run committed in a log.
- A live gateway interop log ending in `run_handshake() COMPLETED`.
- A booted run logging `[NET-NYM] gateway bound` and a stream through `capsule_socks5`.
- A pcap of that run showing no clearnet traffic beyond the gateway and the directory fetch.
- Early requests answered rather than dropped (malformed ones are answered now).
