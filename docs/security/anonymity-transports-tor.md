# How the Tor transport is built

A security reviewer account of `net.anon` (`userland/capsule_net_anon`), the NONOS client for the Tor network: where its protocol was read, its directory and quorum, path selection, the guard link, the circuit handshakes, relay crypto, streams, exits, retries, isolation and onion services. What it shares with `net.nym`, and what is tested, is on the index page, [How the Nym and Tor transports are built](anonymity-transports.md).

## PROTOCOL.md

`PROTOCOL.md` records where the protocol was read: Tor at tag `tor-0.4.8.11`, Tor `auth_dirs.inc` for the authorities, and rend-spec-v3 for the onion service address. It lists what the capsule takes from Tor, from consensus parsing and the link handshake to the cell numbers and the 509-byte payload, and the choices the capsule makes: ntor only, the RSA onion key optional, the Ed25519 identity required, and the directory fetched from the authorities alone. Some known answers, for the onion service parts and Equi-X, were taken from the tree of the Anyone fork of Tor that `net.anon` was first written against, and `PROTOCOL.md` says which.

## The directory and the RSA quorum

`AUTHORITIES` holds the nine v3 directory authorities of Tor from Tor `auth_dirs.inc`, moria1, tor26, dizum, gabelmoo, dannenberg, maatuska, longclaw, faravahar and sekhmet, each with its address, its DirPort and the SHA-1 of its v3 identity key (`userland/capsule_net_anon/src/directory/authority/list.rs`). There is no other way in: the client bootstraps of Tor from fallback relays over their ORPort, and `net.anon` does not do that yet.

- Documents are fetched over plain HTTP/1.0 from the DirPort: `CONSENSUS_PATH` for the microdescriptor consensus, `keys_path` for authority certificates and `micro_path` for microdescriptors (`userland/capsule_net_anon/src/directory/fetch/request.rs:23-59`). They are trusted for their signatures, not their transport.
- `check` accepts an authority certificate only when the SHA-1 of its identity key equals the compiled fingerprint, its RSA self-signature verifies over a SHA-1 digest, and its `dir-key-expires` time has not passed (`userland/capsule_net_anon/src/directory/verify/anchor.rs:43-69`).
- `quorum` hashes the signed part of the consensus with SHA-256 inside the capsule (`userland/capsule_net_anon/src/directory/verify/consensus.rs:44-72`). `accepts` counts a signature only if it is a SHA-256 line, names a known authority, names the same signing key as the certificate the client has for that authority, and verifies (`userland/capsule_net_anon/src/directory/verify/counted.rs:27-46`).
- RSA verification is `OP_RSA_VERIFY`, 21, sent to `crypto_pool` (`userland/capsule_net_anon/src/directory/verify/frame.rs:24-36`).
- `REQUIRED_SIGNATURES` is more than half of the nine, five, as the client of Tor requires (`userland/capsule_net_anon/src/directory/authority/types.rs`).
- `gather_one` keeps a microdescriptor only when its SHA-256 equals a digest the consensus listed for that batch (`userland/capsule_net_anon/src/manager/dir_micro.rs:38-72`), and `parse` drops one without an ntor key or an Ed25519 identity (`userland/capsule_net_anon/src/directory/microdesc/parse.rs:33-70`).
- `usable` stops circuit building and stream traffic once the consensus is past `valid_until` (`userland/capsule_net_anon/src/manager/refresh_rule.rs:52-57`).

## Path selection

`draw_path` draws the exit relay, then the guard relay, then the middle relay (`userland/capsule_net_anon/src/path/build.rs:29-39`). Once a link is open, `through` keeps that guard and draws the exit and the middle around it (`userland/capsule_net_anon/src/path/through.rs:27-48`).

- `eligible` takes a guard only with the Guard, Stable and Fast flags, a middle with Fast, and an exit with Exit, Fast and an exit policy that lets out both port 80 and port 443 (`userland/capsule_net_anon/src/path/select/eligible.rs:22-47`). Authorities are never used. A circuit drawn for a stream to another port puts the rule of that port in place of the web ports (see "Exits chosen by port" below).
- `excluded` keeps any two hops apart by RSA identity and by IPv4 /16 (`userland/capsule_net_anon/src/path/select/eligible.rs:58-72`). Declared relay families are not read.
- `weight_for` picks the consensus position weight, `Wgg`, `Wgd`, `Wee`, `Wed`, `Wmd`, `Wmg`, `Wme` or `Wmm`, by position and flags (`userland/capsule_net_anon/src/path/weights/apply.rs:29-42`), `scale` multiplies it by the relay consensus bandwidth, and `pick` walks the cumulative weight from a 64-bit random roll (`userland/capsule_net_anon/src/path/draw.rs:19-44`).
- `HOPS` is fixed at 3 (`userland/capsule_net_anon/src/protocol/limits.rs:59-61`).

## The guard link and its CERTS check

```mermaid
sequenceDiagram
    participant C as net.anon
    participant G as guard relay
    participant M as middle relay
    participant E as exit relay
    C->>G: TLS handshake, chain not walked
    C->>G: VERSIONS offering 4 and 5
    G->>C: CERTS, checked against the published Ed25519 identity
    G->>C: NETINFO
    C->>G: CREATE2 with an ntor onion skin
    C->>M: EXTEND2 in RELAY_EARLY, through the guard
    C->>E: EXTEND2 in RELAY_EARLY, through the middle
    C->>E: RELAY_BEGIN with host and port
```

`open` dials the ORPort of the guard relay through `net.tcp` and runs TLS with `connect_unauthenticated` from `nonos_tls`, giving the IPv4 address of the relay as the server name (`userland/capsule_net_anon/src/link/open.rs:45-52`). `connect_unauthenticated` completes a TLS 1.3 handshake without walking the certificate chain to any root (`userland/nonos_tls/src/stream/connect.rs:33-37`); `settle` still checks the CertificateVerify signature and the Finished MAC (`userland/nonos_tls/src/stream/settle.rs:28-44`). Its suites are `SUITE_CHACHA20_SHA256` and `SUITE_AES128_GCM_SHA256` over X25519 or P-256 (`userland/nonos_tls/src/constants.rs:22-25`). A relay that answers with alert 40 or 70 gets one TLS 1.2 handshake, as `refuses_tls13` decides (`userland/capsule_net_anon/src/link/fallback.rs:20-30`), from the client of the capsule in `userland/capsule_net_anon/src/link/tls12/mod.rs`: ECDHE over P-256, an RSA-signed key exchange, ChaCha20-Poly1305 or AES-256-GCM, no renegotiation or resumption, and a refusal of the RFC 8446 downgrade mark.

The relay is authenticated by the link protocol instead. The client offers `LINK_VERSIONS` 4 and 5 (`userland/capsule_net_anon/src/link/constants.rs:37-39`), then `bind` checks the CERTS cell (`userland/capsule_net_anon/src/link/bind/verify.rs:37-57`):

- The type 4 certificate, `CERT_ED_ID_SIGN`, must be signed by the Ed25519 identity the microdescriptor of the relay published, and that signature must verify.
- The type 5 certificate, `CERT_ED_SIGN_LINK`, must be signed by the type the key of 4 certificate, and its certified key must equal the SHA-256 of the TLS leaf certificate this connection received.
- Neither may have expired.

`find` reads only those two types; the RSA certificates in the cell are skipped (`userland/capsule_net_anon/src/link/bind/find.rs:24-38`). `classify` refuses a NETINFO that arrives before CERTS has verified and ignores AUTH_CHALLENGE, since the client does not authenticate itself (`userland/capsule_net_anon/src/link/step.rs:37-49`). The relay has `HANDSHAKE_MS`, ten seconds, for each stage of the link handshake (`userland/capsule_net_anon/src/link/timing.rs:17-19`).

All circuits share one link to one guard. The guard is replaced after `GUARD_ATTEMPTS`, three, failures (`userland/capsule_net_anon/src/manager/guard.rs:26-29`). A link that breaks within `LINK_YOUNG_SECONDS`, 30, of opening counts as a failure, and up to `GIVEN_UP_MAX`, eight, abandoned guards and their /16 are avoided by the next draw (`userland/capsule_net_anon/src/path/guard_pick.rs:36-70`). The guard lives in memory and ends with the boot.

## ntor, CREATE2 and EXTEND2

- Every relay hop uses ntor, `PROTOID` `ntor-curve25519-sha256-1`. The onion skin is the 20-byte RSA identity digest, the relay ntor key and the ephemeral key of the client, `ONIONSKIN_BYTES` (`userland/capsule_net_anon/src/ntor/constants.rs:23-34`).
- `finish` checks the auth value of the relay with HMAC-SHA256 and derives 72 bytes of key material with HKDF-SHA256, wiping the shared secrets on every path (`userland/capsule_net_anon/src/ntor/finish.rs:29-69`).
- `create2` sends the onion skin of the first hop with handshake type `HANDSHAKE_NTOR`, 2 (`userland/capsule_net_anon/src/circuit/create.rs:21-32`), and `client_circuit_id` sets the high bit of every circuit id the client makes (`userland/capsule_net_anon/src/circuit/create.rs:43-51`).
- `extend2_body` names the next hop by three link specifiers: IPv4 address and port, RSA identity and Ed25519 identity (`userland/capsule_net_anon/src/circuit/extend/build.rs:27-55`). EXTEND2 travels in a RELAY_EARLY cell, using `CELL_RELAY_EARLY` (`userland/capsule_net_anon/src/circuit/build/ask.rs:55-56`).
- The module comment says `ntor` is the only circuit handshake the capsule speaks: TAP is never spoken, and ntor v3 is not negotiated (`userland/capsule_net_anon/src/ntor/mod.rs:17-21`). The onion service client adds hs-ntor for the hop of the service.

## Relay crypto and flow control

`Hop::new` splits the key material into a forward and a backward SHA-1 running digest, seeded with 20 bytes each, and a forward and a backward AES-128 counter-mode keystream, keyed with 16 bytes each (`userland/capsule_net_anon/src/circuit/hop.rs:43-69`). Each relay cell carries the first four bytes of the running digest, computed with the field zeroed, as `take_digest` and `put_digest` handle it (`userland/capsule_net_anon/src/cell/relay/integrity.rs:21-39`). Cells have a `PAYLOAD_BYTES` 509-byte payload and an 11-byte relay header (`userland/capsule_net_anon/src/cell/geometry.rs:19-28`).

The windows are `CIRCUIT_START` 1000 with increments of 100, and `STREAM_START` 500 with increments of 50 (`userland/capsule_net_anon/src/circuit/window.rs:24-27`). `circuit_tick` pays each circuit-level SENDME as version 1, carrying the 20-byte digest of the cell at that boundary (`userland/capsule_net_anon/src/manager/out/sendme_tick.rs:40-63`). Stream-level SENDMEs from `stream_tick` carry no digest, as the protocol defines them (`userland/capsule_net_anon/src/manager/out/stream_sendme.rs:29-49`). A SENDME is withheld while a reader is behind by more than `STREAM_HIGH_WATER` or `CIRCUIT_HIGH_WATER` (`userland/capsule_net_anon/src/protocol/limits.rs:45-49`). In the other direction, `granted` credits a circuit-level SENDME from a relay without checking its digest, and puts no ceiling on the window it grows (`userland/capsule_net_anon/src/manager/inbound/status.rs:67-71`).

## Streams with remote resolution

`body` writes a RELAY_BEGIN as `host:port`, a NUL and the flags, with `FLAG_IPV6_OK` set so the exit relay may connect over either address family (`userland/capsule_net_anon/src/stream/begin.rs:23-48`). The host name is resolved by the exit; `net.anon` makes no DNS query. The capsule holds at most `CIRCUIT_MAX`, 3, circuits and `STREAM_MAX`, 32, streams; a circuit takes new streams for `CIRCUIT_DIRTY_SECONDS`, 600, and is retired after `CIRCUIT_FAILURES_MAX`, 2, failed streams (`userland/capsule_net_anon/src/protocol/limits.rs:30-57`).

## Exits chosen by port

An Exit flag says a relay exits somewhere, not where. Each microdescriptor `p` line is its exit policy summary, and `parse` keeps it twice: `exits_web`, whether both port 80 and port 443 are let out, read exactly as before, and the line itself (`userland/capsule_net_anon/src/directory/microdesc/parse.rs:55-58`).

- `summary` keeps the verb, accept or reject, and the port ranges in the order of the line. It refuses the whole line, as Tor `parse_short_policy` does, for any other verb, a missing list, anything after it, or an element that is not a port or a range from 1 to 65535 with its low end first (`userland/capsule_net_anon/src/directory/microdesc/summary.rs:43-67`). `RANGES_MAX`, 64, ranges are kept; Tor cuts a summary at a comma within 1000 characters, so a live line lists a few dozen (`userland/capsule_net_anon/src/directory/microdesc/summary.rs:26-29`).
- `exits_to` lets a port out when an accept line lists it, or a reject line does not. A line cut at the bound lets out only what it is known to: a cut accept line none of the ports dropped, a cut reject line no port at all. Port 0 is never let out (`userland/capsule_net_anon/src/directory/microdesc/policy.rs:26-40`). A malformed or missing line lets out no port but by `exits_web`.
- `join` keeps the summary of each relay with the Exit flag in `Ports`, by RSA identity, beside the relays it builds, and a refreshed consensus brings its own (`userland/capsule_net_anon/src/manager/relays.rs:27-52`). `lets_out` reads ports 80 and 443 by `exits_web` alone, so the exits install traffic is drawn from do not change, and any other port by the summary of the relay (`userland/capsule_net_anon/src/path/ports.rs:49-55`).

A stream to port P goes down a circuit whose exit takes P:

- `pick` takes only an open general circuit the stream may take (the warm circuit for an install only, as before) whose exit lets P out and has not refused P this boot, proven ones first, from the cursor on (`userland/capsule_net_anon/src/manager/out/pick_circuit.rs:39-65`). Every circuit drawn for the web ports has an exit that lets out both, so for port 80 or 443 the choice is the one it always was.
- With none, `wait` refuses the open as before when the stream may take no open circuit at all, or no exit in the consensus takes P. Otherwise the stream waits with no circuit, as a stream to an onion service waits for its lookup, and the sends of the caller get `WouldBlock` (`userland/capsule_net_anon/src/manager/out/wait.rs:28-54`).
- Each turn, before a circuit is drawn, `waiting` sends the BEGIN of a waiting stream down a circuit that now takes it, ends one that has waited `WAIT_SECONDS`, 45, with reason 7, and says what the exit of the next circuit must take: the first port still waited on, or 443 (`userland/capsule_net_anon/src/manager/out/waiting.rs:28-53`, `userland/capsule_net_anon/src/stream/held.rs:32-35`).
- With `CIRCUIT_MAX` (8) general circuits held and none being built for P, `make_room` tears down one that is open, is not the warm circuit and carries no live stream, with a DESTROY (`userland/capsule_net_anon/src/manager/out/room.rs:34-57`). A circuit carrying a stream is never touched.
- `choose_exit` draws the exit from the relays `eligible` would take with the rule of P in place of the web ports, with the same consensus weights and the same identity and /16 exclusions as any exit; for 443 with nothing refused it draws what `choose` always drew (`userland/capsule_net_anon/src/path/select/to_port.rs:25-39`). A circuit drawn for a waiting stream is never the warm one (`userland/capsule_net_anon/src/manager/circuit_tick.rs:29-74`).

## The one retry

An exit can refuse what its summary lets out: its policy changed, it cannot reach a network, or it is loaded. An END that arrives before CONNECTED with reason 4 (EXITPOLICY), 7 (TIMEOUT), 8 (NOROUTE), 9 (HIBERNATING) or 11 (RESOURCELIMIT) sends the stream open once more, to another exit, as Tor `connection_ap_process_end_not_open` does (`userland/capsule_net_anon/src/stream/again.rs:33-50`). Reason 3 (CONNECTREFUSED) and 2 (RESOLVEFAILED) are the answer of the destination, the same through any exit, and are passed back as before.

- A stream keeps its BEGIN body until CONNECTED, and the bytes sent behind it up to `EARLY_MAX`, 8 KiB; one that sends more before it is connected lets the open go and is not sent again (`userland/capsule_net_anon/src/stream/held.rs:27-30`, `userland/capsule_net_anon/src/stream/held.rs:62-74`).
- `again` remembers the exit as refusing P, then moves the stream to a circuit whose exit takes P, or lets it wait for one; the second END, whatever its reason, is passed back (`userland/capsule_net_anon/src/manager/out/again.rs:36-63`). `attach` sends the BEGIN and the kept bytes as a fresh stream there, with the same id and owner, so the caller holds one stream throughout (`userland/capsule_net_anon/src/manager/out/attach.rs:27-56`).
- `Refused` holds up to `REFUSED_MAX`, 64, pairs of exit identity and port for the boot, the oldest forgotten first, and never a host (`userland/capsule_net_anon/src/path/refused.rs:23-50`). Neither `pick` nor `choose_exit` takes that exit for that port again.

The serial lines this adds name a stream or circuit id and never a host or a port, and like every `[ANON]` line they reach serial only in a build with `capsule-serial-debug`. The port is one more condition on the circuits a stream could already take, a stream sent again is held to the same rule as its first open, and room is never made from the warm circuit.

## Stream isolation

Streams of different apps never share a circuit, so no exit can link two apps by the circuit their streams arrive on (`userland/capsule_net_anon/src/circuit/isolation.rs`).

- Every stream carries an isolation key: the process of the caller, the thread group of the pid the kernel gives with the request (`userland/capsule_net_anon/src/server/caller_group.rs`; the pid itself when the kernel names no group), and a tag the caller may add to divide its own streams. Over the SOCKS front the tag is the RFC 1929 username and password, chosen whenever a client offers it and accepted whatever it is, as the IsolateSOCKSAuth of Tor takes it (`userland/capsule_net_anon/src/server/socks/wire.rs`); over IPC it is `OP_OPEN_STREAM_TAGGED` (13). The tag is kept as the first 16 bytes of a SHA-256 under its own domain (`userland/capsule_net_anon/src/server/isolation_tag.rs`). The pid is always half of the key, so no tag joins two callers.
- A circuit takes the key of the first stream sent down it, in `open_stream` and in `attach`, and keeps it until it is torn down; `pick` never offers a circuit bound to another key, for a first open, a stream that waited, or one sent again to another exit. A stream of a new key waits for a circuit of its own, and `make_room` gives up an idle one when the table is full.
- A rendezvous circuit to an onion service is bound to the key of its stream when the service answers, and a later stream to the service rides it only with the same key; if the stream is gone by then, the rendezvous is failed rather than left bound to nothing (`userland/capsule_net_anon/src/manager/onion/inbound.rs`).
- Up to `CIRCUIT_MAX`, 8, general circuits are held; `isolation::SPARE`, 2, unbound ones are kept built ahead and the rest are built only for a stream that waits (`userland/capsule_net_anon/src/manager/circuit_tick.rs`).

Before this, the SOCKS front opened every stream as one owner and `pick` offered any open circuit to any stream, so two apps could leave through one exit on one circuit.

## Onion services

`net.anon` also has a client for the v3 onion services of Tor at `.onion` addresses, with Tor `.onion checksum` (`CHECKSUM_PREFIX` in `userland/capsule_net_anon/src/onion/address.rs:27`, `userland/capsule_net_anon/src/onion/mod.rs`). The hop of the service runs SHA3-256 digests and AES-256, built by `Hop::onion` (`userland/capsule_net_anon/src/circuit/hop.rs:71-98`). A caller can hand it a client authorization key in Tor `.auth_private` line format through `client_auth`, and the reply carries nothing of the key back (`userland/capsule_net_anon/src/server/handlers/client_auth.rs:23-27`); `ClientKey` keeps the secret in memory and wipes it when dropped (`userland/capsule_net_anon/src/onion/client_auth.rs:45-62`). For a service under load, the client solves the proposal 327 proof of work up to `CLIENT_MAX_EFFORT`, 10000 (`userland/capsule_net_anon/src/onion/pow/mod.rs:35-39`).

`nonos_route_link` sends any `.onion` host to `net.anon` whatever the default network, and refuses it when `net.anon` is not running (`is_onion` and `for_host` in `userland/nonos_route_link/src/pick.rs:71-109`). The address is held to the known answer of Tor; `PROTOCOL.md` says the other parts, among them `hs_ntor` and key blinding, were held to known answers from the tree of the Anyone fork, whose onion service code differed from Tor only in the address suffix and checksum, and that none of it has been seen against the live network.

## See also

- [How the Nym and Tor transports are built](anonymity-transports.md): the index, the shared parts and what is tested
- [How the Nym transport is built](anonymity-transports-nym.md)
- [How the Tor transport is built](anonymity-transports-tor.md)
- [Privacy networks](../using/privacy-network.md): the user view of the three choices
