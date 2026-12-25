# capsule_net_anon: privacy, persistence and lifecycle

This page covers what the capsule keeps and for how long, and how it starts,
serves and stops.

## Privacy and persistence

- Nothing is written to storage. The consensus, microdescriptors, authority certificates, guard
 choice, link, circuit keys and stream buffers live in the `Manager` heap
 (`userland/capsule_net_anon/src/manager/state/manager.rs`) and end with the process.
- The guard is kept across link losses within one boot, so a dropped connection cannot walk the
 client onto a different relay. It is replaced after three failures, where a link that breaks
 within 30 s of opening counts as one (`userland/capsule_net_anon/src/manager/guard.rs`, `userland/capsule_net_anon/src/path/guard_pick.rs`). Up to
 eight guards this boot gave up on are remembered, and a redraw avoids each of them and its
 /16. It is not kept across reboots.
- Streams of different apps never share a circuit (`userland/capsule_net_anon/src/circuit/isolation.rs`). Each stream
 carries an isolation key: the process of the caller (the thread group of the pid the kernel gives
 with the request, which the caller cannot choose), and an optional tag the caller adds to divide its own streams (over
 SOCKS, the RFC 1929 username and password; over IPC, `OP_OPEN_STREAM_TAGGED`). A circuit
 takes the key of the first stream sent down it and keeps it until it is torn down; a stream
 of another key waits for a circuit of its own, and a kept rendezvous circuit to an onion
 service is reused only by its own key. A tag never joins two pids.
- Host names travel inside RELAY_BEGIN to the exit; the capsule does no local DNS.
- `OP_CIRCUIT_PATH` returns relay addresses, never identity keys
 (`userland/capsule_net_anon/src/server/handlers/path.rs`).
- The serial log names authority addresses and the guard address
 (`link open to guard <addr>`, `userland/capsule_net_anon/src/manager/link_tick.rs:47`) and stream and circuit ids. It
 does not log destination hosts, destination ports or stream payloads.
- Up to 64 pairs of exit identity and port, an exit that ended a stream to that port before
 it connected, are remembered for the boot so no draw for the port takes that exit again
 (`userland/capsule_net_anon/src/path/refused.rs`). No host is kept, and nothing is written.
- A one-hop or two-hop circuit is not offered: `HOPS` is fixed at 3
 (`userland/capsule_net_anon/src/protocol/limits.rs`).

## Runtime lifecycle

1. `heap_init`, or exit with status 1 (`userland/capsule_net_anon/src/main.rs`).
2. `early::wait_for_setup` looks up `net.tcp` every 250 ms with no bound, answering any request
 that arrives meanwhile with `E_NO_TCP` rather than dropping it (`userland/capsule_net_anon/src/early.rs`).
3. `server::run` serves requests and runs the idle work at least every 200 ms
 (`userland/capsule_net_anon/src/server/idle.rs`), in this order: directory, link, retire, circuit build, pump, SENDME.
4. Bootstrap stages are `Cold`, `Anchored`, `Joining`, `Ready`. A consensus is refetched once
 `fresh_until` passes. Meanwhile the relays in hand keep serving, and the new set replaces them
 in one step once all its microdescriptors are in and it draws a path
 (`userland/capsule_net_anon/src/manager/refresh_rule.rs`). No relay is used after `valid_until`.
 Every answer also says whether Tor is available (`userland/capsule_net_anon/src/manager/availability_rule.rs`):
 starting, up, or unavailable with a reason. A cold start that has no directory 300 s after
 it began, or a directory with no link to any guard for 120 s, is unavailable; so is a
 machine whose every connect has been refused for want of a link or an address for 15 s
 (reason 1, before either deadline, and cleared by the next connect that is not); so is an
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
 half of them per owner (`may_open`, `userland/capsule_net_anon/src/stream/owned.rs`). A circuit stops taking new
 streams after 600 s and is retired after 2 failed streams (`userland/capsule_net_anon/src/protocol/limits.rs`).
 A stream goes down a circuit the policy summary of whose exit takes its port. With none, it
 waits up to 45 s while one is drawn for that port, and with three held an idle one that is
 not the warm circuit is torn down to make room (`userland/capsule_net_anon/src/manager/out/wait.rs`,
 `userland/capsule_net_anon/src/manager/out/waiting.rs`, `userland/capsule_net_anon/src/manager/out/room.rs`). An END before CONNECTED with
 reason 4, 7, 8, 9 or 11 sends the open, and up to 8 KiB sent behind it, once more to
 another exit that takes the port (`userland/capsule_net_anon/src/manager/out/again.rs`, `userland/capsule_net_anon/src/stream/again.rs`).
6. Every turn also ends the streams of API callers that have ended (`userland/capsule_net_anon/src/server/reap.rs`), and
 every 5 s or on a change of stage posts a route report to the attest service
 (`src/server/report/`). The report names no relay; the board takes it only from `net.anon`
 holding Network.
7. The SENDME of a stream is withheld once its unread buffer passes one stream increment, and a
 circuit once its streams pass one circuit increment, bounding heap use by a slow reader.
