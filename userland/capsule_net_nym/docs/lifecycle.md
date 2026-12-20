# capsule_net_nym: lifecycle, failures and surface

This page follows the capsule from start to a reached gateway, then gives its failure model and what is implemented today.

## Runtime lifecycle

1. `heap_init`, then wait for `net.tcp` to register, retrying every 250 ms (`userland/capsule_net_nym/src/main.rs`).
2. Install the topology that shipped in the image (`topology::install_builtin`).
3. Serve. When no request arrives within 400 ms, spend the gap in this order: directory fetch,
 gateway connect, keepalive, pump (`userland/capsule_net_nym/src/server/runner.rs`). The directory is fetched until it
 holds a gateway and an exit, and again in the ten minutes before a fetched list expires
 (`userland/capsule_net_nym/src/topology/refresh.rs`).
4. Every turn also reaps the sessions of ended clients and, every 5 s or on a change of stage,
 posts a route report to the attest service (`userland/capsule_net_nym/src/server/report`). The report names no
 gateway, node or key; the board takes it only from `net.nym` holding Network.

### Reaching a gateway

The client walks a bootstrap list one candidate at a time from inside the
serve loop (`userland/capsule_net_nym/src/server/connect_tick.rs:53`), not all of them at startup.
Everything downstream waits on this capsule, so a blocking connect stalls the
desktop on a handshake nobody asked for. Failed attempts back off, since
retrying at tick rate leans on gateways other people run. The backoff doubles up to 64
idle turns and resets when a working gateway is lost (`userland/capsule_net_nym/src/server/connect_tick.rs:31`,
`userland/capsule_net_nym/src/server/connect_tick.rs:43`).

Every stage waits on elapsed time rather than a count of attempts. `net.tcp`
answers "nothing has arrived yet" with an empty read costing microseconds,
while a real round trip is tens of milliseconds, so counting a handful of
those and calling the peer finished gives up three orders of magnitude early.

Stages: TCP connect and wait for ESTABLISHED, WebSocket upgrade, registration
handshake, session. A keepalive ping goes out every 20 s (`userland/capsule_net_nym/src/server/keepalive.rs`).

## Failure model

The serial log names whichever gateway stage fails.

 [NET-NYM] gateway bound <ip> session established
 [NET-NYM] gateway <stage> <code> stage failed, with the reason

Request errors have one errno per cause (`userland/capsule_net_nym/src/protocol/errno.rs`): `E_BAD_MAGIC` 1,
`E_BAD_VERSION` 2, `E_BAD_OP` 3, `E_BAD_LEN` 4, `E_NO_TCP` 5, `E_NO_GATEWAY` 6,
`E_TABLE_FULL` 7, `E_NO_SESSION` 8, `E_CRYPTO` 9, `E_RX_EMPTY` 10, `E_NO_TOPOLOGY` 11,
`E_NO_CREDENTIAL` 12, `E_NO_ROUTE` 13, `E_CREDENTIAL_EXPIRED` 14, `E_GATEWAY_PROTO` 15,
`E_TOPOLOGY_AUTH` 16, `E_TOPOLOGY_STALE` 17, `E_AUTHORITY_MISSING` 18,
`E_AUTHORITY_UNTRUSTED` 19, `E_DIRECTORY_PROTO` 20, `E_DIRECTORY_SOURCE` 21,
`E_TOPOLOGY_EXPIRED` 22, `E_PERM` 23, `E_BUSY` 24.

An unknown op is answered with `E_BAD_OP`. A frame that fails header parsing is answered
under the op and request id `refused` reads from it, or under zeros when it is too short
(`userland/capsule_net_nym/src/server/parse_req.rs`). Requests that arrive before setup are still read into a one-byte
buffer and dropped without a reply (`userland/capsule_net_nym/src/main.rs`).

## Current implemented surface

- Sphinx packet construction across three mix layers and an exit gateway (`userland/capsule_net_nym/src/sphinx`).
- LIONESS payload encryption (`userland/capsule_net_nym/src/sphinx/payload`), SURB construction (`userland/capsule_net_nym/src/surb`) and
 reply reassembly (`userland/capsule_net_nym/src/reply`).
- Gateway client: WebSocket upgrade, registration handshake, keepalive (`userland/capsule_net_nym/src/gateway_client`).
- Directory sync from nym-api over TLS, with lease gating (`userland/capsule_net_nym/src/directory_sync`).
- Topology store, provenance gate and route draw (`userland/capsule_net_nym/src/topology`).
- Session table of 32 entries, receive queue per session of 256 messages and 2 MiB, replay
 window of 64, SURB store of 64 (`userland/capsule_net_nym/src/state`).
- Reply reassembly of up to 64 part-built messages and 2 MiB, a message at most 512 KiB, sets
 abandoned after 90 s without a piece (`userland/capsule_net_nym/src/reply/reassemble`); reply block keys kept by
 digest until answered, up to 4096 (`userland/capsule_net_nym/src/surb/store.rs`); a per-session estimate of the
 blocks the exit holds, topped up ahead of need (`userland/capsule_net_nym/src/surb/budget.rs`).
- Control ops gated on `net.admin`.
- Messages other clients seal to the address of this client. `OP_ADDRESS`
  (body: a session id) answers 96 bytes:
  - the identity of the client;
  - its x25519 encryption key (`userland/capsule_net_nym/src/state/encryption.rs`), made on first
    use and never persisted, as the identity is;
  - the gateway of the session.

  A pushed payload that opens under no reply block key is opened under
  that encryption key, the inverse of `build_payload`
  (`userland/capsule_net_nym/src/payload/open.rs`). Then:
  - its acknowledgement is sent on to its first hop, so the sender stops
    resending it;
  - its fragments are rebuilt apart from replies;
  - the data of a repliable message (`userland/capsule_net_nym/src/message/read.rs`) is delivered to the
    one session that took the inbox with `OP_LISTEN_INBOX`
    (`userland/capsule_net_nym/src/server/handlers/route_forward.rs`); with no such session it is
    dropped. Whether a process may take the inbox is decided in one place,
    `inbox_allowed` (`userland/capsule_net_nym/src/server/handlers/listen_inbox.rs`), which lets every
    caller through until a grant signed by the kernel is checked there.

  `userland/nym_inbox_proofs` proves that the opening inverts the sealing,
  that a payload sealed to another key never reassembles, and that a
  the packets of the message opened in any order give back its data.
