# How the Tor transport is built: the directory and circuits

This page covers where `net.anon` read the protocol, how it checks the directory, how it picks a path, and how it builds and runs a circuit.

## PROTOCOL.md

`PROTOCOL.md` records where the protocol was read: Tor at tag `tor-0.4.8.11`, the Tor `auth_dirs.inc` for the authorities, and rend-spec-v3 for the onion service address. It lists what the capsule takes from Tor, from consensus parsing and the link handshake to the cell numbers and the 509-byte payload, and the choices the capsule makes: ntor only, the RSA onion key optional, the Ed25519 identity required, and the directory fetched from the authorities alone. Some known answers, for the onion service parts and Equi-X, were taken from the tree of the Anyone fork of Tor that `net.anon` was first written against, and `PROTOCOL.md` says which.

## The directory and the RSA quorum

`AUTHORITIES` holds the Tor nine v3 directory authorities from the Tor `auth_dirs.inc`, moria1, tor26, dizum, gabelmoo, dannenberg, maatuska, longclaw, faravahar and sekhmet, each with its address, its DirPort and the SHA-1 of its v3 identity key (`userland/capsule_net_anon/src/directory/authority/list.rs`). There is no other way in: The Tor own client bootstraps from fallback relays over their ORPort, and `net.anon` does not do that yet.

- Documents are fetched over plain HTTP/1.0 from the DirPort: `CONSENSUS_PATH` for the microdescriptor consensus, `keys_path` for authority certificates and `micro_path` for microdescriptors ([`userland/capsule_net_anon/src/directory/fetch/request.rs:43-61`](../../userland/capsule_net_anon/src/directory/fetch/request.rs#L43-L61 "micro_path")). They are trusted for their signatures, not their transport.
- `check` accepts an authority certificate only when the SHA-1 of its identity key equals the compiled fingerprint, its RSA self-signature verifies over a SHA-1 digest, and its `dir-key-expires` time has not passed ([`userland/capsule_net_anon/src/directory/verify/anchor.rs:43-69`](../../userland/capsule_net_anon/src/directory/verify/anchor.rs#L43-L69 "check")).
- `quorum` hashes the signed part of the consensus with SHA-256 inside the capsule ([`userland/capsule_net_anon/src/directory/verify/consensus.rs:43-71`](../../userland/capsule_net_anon/src/directory/verify/consensus.rs#L43-L71 "quorum")). `accepts` counts a signature only if it is a SHA-256 line, names a known authority, names the same signing key as the certificate the client has for that authority, and verifies ([`userland/capsule_net_anon/src/directory/verify/counted.rs:28-46`](../../userland/capsule_net_anon/src/directory/verify/counted.rs#L28-L46 "accepts")).
- RSA verification is `OP_RSA_VERIFY`, 21, sent to `crypto_pool` ([`userland/capsule_net_anon/src/directory/verify/frame.rs:31-43`](../../userland/capsule_net_anon/src/directory/verify/frame.rs#L31-L43 "crypto_pool")).
- `REQUIRED_SIGNATURES` is more than half of the nine, five, as the client of Tor requires (`userland/capsule_net_anon/src/directory/authority/types.rs`).
- `gather_one` keeps a microdescriptor only when its SHA-256 equals a digest the consensus listed for that batch ([`userland/capsule_net_anon/src/manager/dir_micro.rs:38-72`](../../userland/capsule_net_anon/src/manager/dir_micro.rs#L38-L72 "gather_one")), and `parse` drops one without an ntor key or an Ed25519 identity ([`userland/capsule_net_anon/src/directory/microdesc/parse.rs:33-70`](../../userland/capsule_net_anon/src/directory/microdesc/parse.rs#L33-L70 "parse")).
- `usable` stops circuit building and stream traffic once the consensus is past `valid_until` ([`userland/capsule_net_anon/src/manager/refresh_rule.rs:55-57`](../../userland/capsule_net_anon/src/manager/refresh_rule.rs#L55-L57 "valid_until")).

## Path selection

`draw_path` draws the exit relay, then the guard relay, then the middle relay ([`userland/capsule_net_anon/src/path/build.rs:30-40`](../../userland/capsule_net_anon/src/path/build.rs#L30-L40 "draw_path")). Once a link is open, `through` keeps that guard and draws the exit and the middle around it ([`userland/capsule_net_anon/src/path/through.rs:35-52`](../../userland/capsule_net_anon/src/path/through.rs#L35-L52 "through")).

- `eligible` takes a guard only with the Guard, Stable and Fast flags, a middle with Fast, and an exit with Exit, Fast and an exit policy that lets out both port 80 and port 443 ([`userland/capsule_net_anon/src/path/select/eligible.rs:22-47`](../../userland/capsule_net_anon/src/path/select/eligible.rs#L22-L47 "eligible")). Authorities are never used. A circuit drawn for a stream to another port puts that port rule in place of the web ports (see "Exits chosen by port" below).
- `excluded` keeps any two hops apart by RSA identity and by IPv4 /16 ([`userland/capsule_net_anon/src/path/select/eligible.rs:67-81`](../../userland/capsule_net_anon/src/path/select/eligible.rs#L67-L81 "excluded")). Declared relay families are not read.
- `weight_for` picks the consensus position weight, `Wgg`, `Wgd`, `Wee`, `Wed`, `Wmd`, `Wmg`, `Wme` or `Wmm`, by position and flags ([`userland/capsule_net_anon/src/path/weights/apply.rs:30-42`](../../userland/capsule_net_anon/src/path/weights/apply.rs#L30-L42 "weight_for")), `scale` multiplies it by the consensus bandwidth of the relay, and `pick` walks the cumulative weight from a 64-bit random roll ([`userland/capsule_net_anon/src/path/draw.rs:42-44`](../../userland/capsule_net_anon/src/path/draw.rs#L42-L44 "scale")).
- `HOPS` is fixed at 3 ([`userland/capsule_net_anon/src/path/draw.rs:42-44`](../../userland/capsule_net_anon/src/path/draw.rs#L42-L44 "scale")).

## The guard link and its CERTS check

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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

`open` dials the ORPort of the guard relay through `net.tcp` and runs TLS with `connect_unauthenticated` from `nonos_tls`, giving the IPv4 address of the relay as the server name ([`userland/capsule_net_anon/src/link/fallback.rs:28-30`](../../userland/capsule_net_anon/src/link/fallback.rs#L28-L30 "refuses_tls13")). `connect_unauthenticated` completes a TLS 1.3 handshake without walking the certificate chain to any root ([`userland/nonos_tls/src/stream/connect.rs:36-40`](../../userland/nonos_tls/src/stream/connect.rs#L36-L40 "connect_unauthenticated")); `settle` still checks the CertificateVerify signature and the Finished MAC ([`userland/nonos_tls/src/stream/settle.rs:35-51`](../../userland/nonos_tls/src/stream/settle.rs#L35-L51 "settle")). Its suites are `SUITE_CHACHA20_SHA256` and `SUITE_AES128_GCM_SHA256` over X25519 or P-256 ([`userland/nonos_tls/src/constants.rs:23-26`](../../userland/nonos_tls/src/constants.rs#L23-L26 "SUITE_AES128_GCM_SHA256")). A relay that answers with alert 40 or 70 gets one TLS 1.2 handshake, as `refuses_tls13` decides ([`userland/capsule_net_anon/src/link/fallback.rs:28-30`](../../userland/capsule_net_anon/src/link/fallback.rs#L28-L30 "refuses_tls13")), from the client of the capsule itself in `userland/capsule_net_anon/src/link/tls12/mod.rs`: ECDHE over P-256, an RSA-signed key exchange, ChaCha20-Poly1305 or AES-256-GCM, no renegotiation or resumption, and a refusal of the RFC 8446 downgrade mark.

The relay is authenticated by the link protocol instead. The client offers `LINK_VERSIONS` 4 and 5 ([`userland/capsule_net_anon/src/link/constants.rs:39-41`](../../userland/capsule_net_anon/src/link/constants.rs#L39-L41 "LINK_VERSIONS")), then `bind` checks the CERTS cell ([`userland/capsule_net_anon/src/link/bind/verify.rs:37-57`](../../userland/capsule_net_anon/src/link/bind/verify.rs#L37-L57 "bind")):

- The type 4 certificate, `CERT_ED_ID_SIGN`, must be signed by the Ed25519 identity the microdescriptor of the relay published, and that signature must verify.
- The type 5 certificate, `CERT_ED_SIGN_LINK`, must be signed by the type the key of 4 certificate, and its certified key must equal the SHA-256 of the TLS leaf certificate this connection received.
- Neither may have expired.

`find` reads only those two types; the RSA certificates in the cell are skipped ([`userland/capsule_net_anon/src/link/bind/find.rs:24-38`](../../userland/capsule_net_anon/src/link/bind/find.rs#L24-L38 "find")). `classify` refuses a NETINFO that arrives before CERTS has verified and ignores AUTH_CHALLENGE, since the client does not authenticate itself ([`userland/capsule_net_anon/src/link/step.rs:40-50`](../../userland/capsule_net_anon/src/link/step.rs#L40-L50 "classify")). The relay has `HANDSHAKE_MS`, ten seconds, for each stage of the link handshake ([`userland/capsule_net_anon/src/link/timing.rs:20`](../../userland/capsule_net_anon/src/link/timing.rs#L20 "HANDSHAKE_MS")).

All circuits share one link to one guard. The guard is replaced after `GUARD_ATTEMPTS`, three, failures ([`userland/capsule_net_anon/src/manager/guard_rule.rs:21-24`](../../userland/capsule_net_anon/src/manager/guard_rule.rs#L21-L24 "GUARD_ATTEMPTS")). A link that breaks within `LINK_YOUNG_SECONDS`, 30, of opening counts as a failure, and up to `GIVEN_UP_MAX`, eight, abandoned guards and their /16 are avoided by the next draw ([`userland/capsule_net_anon/src/path/guard_pick.rs:38-72`](../../userland/capsule_net_anon/src/path/guard_pick.rs#L38-L72 "GIVEN_UP_MAX")). The guard lives in memory and ends with the boot.

## ntor, CREATE2 and EXTEND2

- Every relay hop uses ntor, `PROTOID` `ntor-curve25519-sha256-1`. The onion skin is the 20-byte RSA identity digest, the ntor key of the relay and the client ephemeral key, `ONIONSKIN_BYTES` ([`userland/capsule_net_anon/src/ntor/constants.rs:34-45`](../../userland/capsule_net_anon/src/ntor/constants.rs#L34-L45 "ONIONSKIN_BYTES")).
- `finish` checks the auth value of the relay with HMAC-SHA256 and derives 72 bytes of key material with HKDF-SHA256, wiping the shared secrets on every path ([`userland/capsule_net_anon/src/ntor/finish.rs:29-69`](../../userland/capsule_net_anon/src/ntor/finish.rs#L29-L69 "finish")).
- `create2` sends the onion skin of the first hop with handshake type `HANDSHAKE_NTOR`, 2 ([`userland/capsule_net_anon/src/circuit/create.rs:19-30`](../../userland/capsule_net_anon/src/circuit/create.rs#L19-L30 "HANDSHAKE_NTOR")), and `client_circuit_id` sets the high bit of every circuit id the client makes ([`userland/capsule_net_anon/src/circuit/create.rs:49-51`](../../userland/capsule_net_anon/src/circuit/create.rs#L49-L51 "client_circuit_id")).
- `extend2_body` names the next hop by three link specifiers: IPv4 address and port, RSA identity and Ed25519 identity ([`userland/capsule_net_anon/src/circuit/extend/build.rs:34-55`](../../userland/capsule_net_anon/src/circuit/extend/build.rs#L34-L55 "extend2_body")). EXTEND2 travels in a RELAY_EARLY cell, using `CELL_RELAY_EARLY` ([`userland/capsule_net_anon/src/circuit/build/ask.rs:56-57`](../../userland/capsule_net_anon/src/circuit/build/ask.rs#L56-L57 "CELL_RELAY_EARLY")).
- The module comment says `ntor` is the only circuit handshake the capsule speaks: TAP is never spoken, and ntor v3 is not negotiated ([`userland/capsule_net_anon/src/cell/commands.rs:23-27`](../../userland/capsule_net_anon/src/cell/commands.rs#L23-L27 "CELL_RELAY_EARLY")). The onion service client adds hs-ntor for the service own hop.

## Relay crypto and flow control

`Hop::new` splits the key material into a forward and a backward SHA-1 running digest, seeded with 20 bytes each, and a forward and a backward AES-128 counter-mode keystream, keyed with 16 bytes each ([`userland/capsule_net_anon/src/cell/relay/integrity.rs:22-37`](../../userland/capsule_net_anon/src/cell/relay/integrity.rs#L22-L37 "take_digest")). Each relay cell carries the first four bytes of the running digest, computed with the field zeroed, as `take_digest` and `put_digest` handle it ([`userland/capsule_net_anon/src/cell/relay/integrity.rs:31-37`](../../userland/capsule_net_anon/src/cell/relay/integrity.rs#L31-L37 "put_digest")). Cells have a `PAYLOAD_BYTES` 509-byte payload and an 11-byte relay header ([`userland/capsule_net_anon/src/cell/geometry.rs:19-28`](../../userland/capsule_net_anon/src/cell/geometry.rs#L19-L28 "PAYLOAD_BYTES")).

The windows are `CIRCUIT_START` 1000 with increments of 100, and `STREAM_START` 500 with increments of 50 ([`userland/capsule_net_anon/src/circuit/window.rs:26-29`](../../userland/capsule_net_anon/src/circuit/window.rs#L26-L29 "STREAM_START")). `circuit_tick` pays each circuit-level SENDME as version 1, carrying the 20-byte digest of the cell at that boundary ([`userland/capsule_net_anon/src/manager/out/sendme_tick.rs:45-63`](../../userland/capsule_net_anon/src/manager/out/sendme_tick.rs#L45-L63 "circuit_tick")). Stream-level SENDMEs from `stream_tick` carry no digest, as the protocol defines them ([`userland/capsule_net_anon/src/manager/out/stream_sendme.rs:38-51`](../../userland/capsule_net_anon/src/manager/out/stream_sendme.rs#L38-L51 "stream_tick")). A SENDME is withheld while a reader is behind by more than `STREAM_HIGH_WATER` or `CIRCUIT_HIGH_WATER` ([`userland/capsule_net_anon/src/protocol/limits.rs:53-57`](../../userland/capsule_net_anon/src/protocol/limits.rs#L53-L57 "CIRCUIT_HIGH_WATER")). In the other direction, `granted` credits a circuit-level SENDME from a relay without checking its digest, and puts no ceiling on the window it grows ([`userland/capsule_net_anon/src/manager/inbound/status.rs:68-72`](../../userland/capsule_net_anon/src/manager/inbound/status.rs#L68-L72 "granted")).
