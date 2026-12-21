# How the Nym and Tor transports are built

A security reviewer account of the two anonymity transports in NONOS, `net.nym` and `net.anon`: which parts of each protocol they implement, the cryptography on the wire, how each checks its directory, what was compared with upstream, and what is missing.

## Two reimplementations, not the upstream clients

NONOS links neither the Nym client nor a Tor client. Both transports are `no_std` [capsules](../overview/glossary-boot-root-record.md#capsule) written for NONOS, and both are new code:

- `net.nym` (`userland/capsule_net_nym`) is the client for the [Nym mixnet](../overview/glossary-linux-personality.md#nym-mixnet). Its `README.md` gives the reason: Sphinx "is reimplemented here in `no_std` against the published format, because the reference stack cannot be linked into a kernel userland" ([`userland/capsule_net_nym/README.md:9-11`](../../userland/capsule_net_nym/README.md#L9-L11 "no_std")).
- `net.anon` (`userland/capsule_net_anon`) is the client for the [Tor network](../overview/glossary-stark-proof.md#tor-network). It speaks the Tor link, circuit and directory protocols and the Tor v3 onion service client, and records what it took from Tor, and from where, in `userland/capsule_net_anon/PROTOCOL.md`.

In an image built with them, the kernel starts both at boot from its network spawn plan, `spawn_nym` then `spawn_anon`, and only then `spawn_socks5`, because the SOCKS front resolves the transport by name at startup ([`src/userspace/init/spawn_plan/network/spawn.rs:32-40`](../../src/userspace/init/spawn_plan/network/spawn.rs#L32-L40 "spawn_socks5")).

Both [manifests](../overview/glossary-linux-personality.md#manifest) set `CAPSULE_REQUIRED_CAPS` to `0x0003c`, the Network, IPC, Memory and Crypto [capabilities](../overview/glossary-boot-root-record.md#capability), with Debug (`0x100`) optional ([`userland/capsule_net_nym/Capsule.mk:13-16`](../../userland/capsule_net_nym/Capsule.mk#L13-L16 "CAPSULE_REQUIRED_CAPS"), [`userland/capsule_net_anon/Capsule.mk:26-29`](../../userland/capsule_net_anon/Capsule.mk#L26-L29 "CAPSULE_REQUIRED_CAPS")). Neither asks for FileSystem and neither calls the [file store](../overview/glossary-dma-pool.md#file-store), so what each learns lives in its own memory and ends with the boot. Their service [endpoints](../overview/glossary-dma-pool.md#endpoint) are `service:4470:net.nym` and `service:4484:net.anon`. Both reach the network only through `net.tcp`.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    prog["program"] --> route["nonos_route_link"]
    route --> socks["net.socks5"]
    socks --> nym["net.nym"]
    route --> anon["net.anon"]
    nym --> tcp["net.tcp"]
    anon --> tcp
    nym --> pool["crypto_pool"]
    anon --> pool
    tcp --> gw["Nym entry gateway"]
    tcp --> guard["Tor guard relay"]
    tcp --> dirs["directory servers"]
```

A program asks `nonos_route_link` which network to use. A Nym stream goes to `net.socks5` and on to `net.nym`. A Tor stream goes straight to `net.anon`, which serves SOCKS5 frames on its own service port beside its API; `is_socks` tells the two apart by the first byte ([`userland/capsule_net_anon/src/server/socks/frame.rs:63-76`](../../userland/capsule_net_anon/src/server/socks/frame.rs#L63-L76 "is_socks")). Both transports send through `net.tcp`: `net.nym` to a Nym entry gateway, `net.anon` to one Tor guard relay, and each to its own directory servers, the Nym API for `net.nym` and the Tor nine directory authorities for `net.anon`. Both also call the `crypto_pool` capsule, directly over IPC and through the kernel crypto system calls.

### Where each primitive runs

| Primitive | `net.nym` | `net.anon` |
|---|---|---|
| X25519, HMAC-SHA256, HKDF-SHA256 | `crypto_pool`, through the kernel crypto system calls, which require Crypto | Same |
| Hashing through those calls | BLAKE3 | SHA-256 of short inputs |
| Random bytes | The kernel random system call, not `crypto_pool` | Same |
| Ed25519 | `nonos_ed25519`, linked into the capsule | Same |
| RSA and ECDSA signature checks | `crypto_pool` over IPC, from `nonos_tls`, for the certificate chain of the directory | `crypto_pool` over IPC, for authority certificates, consensus signatures and the relay TLS signatures |
| AES | Its own AES-128 and AES-256 (`userland/capsule_net_nym/src/crypto/aes`) | `nonos_aes`, AES-128 and AES-256 |
| Other hashes and ciphers | Its own ChaCha20, BLAKE2b, LIONESS, AES-256-GCM-SIV and HKDF over BLAKE3 | Its own SHA-1, SHA3-256, SHA-384, and a SHA-256 for the consensus |
| TLS | `nonos_tls`, TLS 1.3, for the directory | `nonos_tls`, TLS 1.3, for relay links, and its own TLS 1.2 client |

`handle_x25519_shared` checks Crypto and passes the scalar of the caller to the crypto capsule client ([`src/syscall/dispatch/crypto/primitives/ecdh.rs:42-58`](../../src/syscall/dispatch/crypto/primitives/ecdh.rs#L42-L58 "handle_x25519_shared")). The hash call maps algorithm 0 to `hash_blake3` and 1 to `hash_sha256` ([`src/syscall/dispatch/crypto/hash/algorithm.rs:29-34`](../../src/syscall/dispatch/crypto/hash/algorithm.rs#L29-L34 "hash_sha256")). `handle_crypto_random` serves random bytes from the generator the entropy capsule seeds, and falls back to the kernel hardware generator ([`src/syscall/dispatch/crypto/random.rs:35-48`](../../src/syscall/dispatch/crypto/random.rs#L35-L48 "handle_crypto_random")). `crypto_port` finds `crypto_pool` for every certificate signature `nonos_tls` checks ([`userland/nonos_tls/src/crypto_port.rs:28-35`](../../userland/nonos_tls/src/crypto_port.rs#L28-L35 "PORT")).

## The kernel checks Network, not the route

`required_caps` adds Network to what a sender must hold for every name in `NETWORK_SERVICES`, and that list includes `net.nym`, `net.anon` and `net.socks5` ([`src/services/registry/policy.rs:26-44`](../../src/services/registry/policy.rs#L26-L44 "NETWORK_SERVICES")). A capsule without Network cannot open a stream through either transport. The kernel does not check which network a program uses, and it does not stop a program that holds Network from calling `net.tcp` or `net.sockets` directly. The choice of network is kept in each program by `nonos_route_link`; [Privacy networks](../using/privacy-network.md) describes it from the side of the user.

The kernel parses no Sphinx packet or cell and chooses no route. It does see key material in passing: the X25519 scalars of both transports, their TLS key shares among them, and the HMAC and HKDF inputs of Sphinx and ntor go through its crypto system calls on the way to `crypto_pool`, as `handle_x25519_shared` shows ([`src/syscall/dispatch/crypto/primitives/ecdh.rs:42-58`](../../src/syscall/dispatch/crypto/primitives/ecdh.rs#L42-L58 "handle_x25519_shared")).

## The two transports

Each transport has its own page:

- [How the Nym transport is built](anonymity-transports-nym.md): `net.nym` Sphinx packets, gateway registration over WebSocket, replies through SURBs, the directory and the topology gate, keys that live for one boot, cover traffic on the clocks of the sender, and how `net.socks5` reaches it.
- [How the Tor transport is built](anonymity-transports-tor.md): `net.anon` `PROTOCOL.md`, the directory and the RSA quorum, path selection, the guard link and its CERTS check, ntor, CREATE2 and EXTEND2, relay crypto and flow control, streams with remote resolution, exits chosen by port, the one retry, stream isolation and onion services.

## What each transport reports

Each transport posts a `RouteReport` to the attest service every `EVERY_MS`, five seconds, and on every change of stage ([`userland/capsule_net_anon/src/server/report/post.rs:29-31`](../../userland/capsule_net_anon/src/server/report/post.rs#L29-L31 "EVERY_MS"), [`userland/capsule_net_nym/src/server/report/post.rs:28-30`](../../userland/capsule_net_nym/src/server/report/post.rs#L28-L30 "EVERY_MS")). `RouteReport` is `REPORT_LEN`, 40 bytes, on the wire: the network, the stage, the directory signatures verified and required, the node count, how long the directory stays valid, open routes, authenticated hops, reply blocks in stock and whether cover is being sent ([`userland/route_proof/src/report.rs:22-77`](../../userland/route_proof/src/report.rs#L22-L77 "REPORT_LEN")). It names no guard, gateway, relay, address or key. `may_report` takes a report about Nym only from `net.nym` and about Tor only from `net.anon`, each holding Network ([`userland/route_proof/src/authorize.rs:31-39`](../../userland/route_proof/src/authorize.rs#L31-L39 "may_report")).

## What neither transport does

- Neither keeps anything across a reboot: no guard, no gateway, no identity, no directory. Each boot starts from the compiled lists.
- `net.anon` pads nothing: it sends no padding cells and negotiates no link padding. `net.nym` sends cover on its own once it has a gateway link, a drop cover on each tick of its sending clock with no real packet queued and a loop cover on each tick of its loop clock (see [Cover traffic on the sender clocks](anonymity-transports-nym.md#cover-traffic-on-the-sender-clocks)).
- No vanguards, no declared relay families, no conflux, no congestion control and no ntor v3 in `net.anon`; `PROTOCOL.md` lists the last three as not implemented ([`userland/capsule_net_anon/docs/protocol_surface.md:72-73`](../../userland/capsule_net_anon/docs/protocol_surface.md#L72-L73 "Conflux")).
- Relays, gateways and mix nodes are reached by IPv4 address only. There are no bridges and no pluggable transports.
- Neither directory fetch is anonymous, and both reach fixed addresses compiled into the image.
- `net.nym` draws routes without weights, admits an unsigned fetched directory on the strength of TLS, asks gateways for free bandwidth, and keeps the shared key of a lost gateway in memory.
- `net.anon` does not check the digest in the SENDME of a relay and does not read the RSA link certificates of the relay.
- On KVM development images the Monero wallet synced over a live Nym gateway, and over a live circuit of the Anyone network that `net.anon` joined before it moved to Tor ([kvm-guest-gate](../release-evidence/0.9.3/kvm-guest-gate/README.md)). A live Tor circuit has not been run on a boot, and live traffic on real hardware is not tested in this release.

## What is tested

These [proof crates](../overview/glossary-peer-list.md#proof-crate) build the code the transports run, mostly by `#[path]`, and passed host `cargo test` on 2026-12-21:

| Proof crate | Tests | What it holds |
|---|---|---|
| `anon_ntor_proofs` | 312 | ntor against values from `ntor_ref.py` in the Tor tree (tor-0.4.9.17), relay cell crypto, SHA-1 and SHA-256, authority certificates, a recorded live consensus, microdescriptors and their exit policy summaries, the path draw and /16 exclusion, the exit drawn for a port, the refusals remembered, the retry rule, the guard pick, the refresh rule, circuit build answers, SENDME windows, RELAY_BEGIN, the onion service parts, the SOCKS front of `net.anon` |
| `anon_link_proofs` | 22 | VERSIONS, the Ed25519 certificates and `bind`, on a CERTS cell and TLS leaf recorded from a live relay |
| `anon_tls12_proofs` | 34 | The TLS 1.2 fallback client against recorded handshakes |
| `anon_onion_proofs` | 81 | The onion service client against a simulated network, and the choice of circuit by port, the wait and the one retry against exits of chosen policies |
| `net_anon_proofs` | 35 | Malformed requests are answered |
| `equix_proofs` | 28 | `nonos_equix`, the Equi-X solver behind the onion proof of work |
| `nym_topology_proofs` | 28 | The route draw, the refresh rule and the exit address readers, on answers recorded from the Nym API |
| `nym_reply_proofs` | 114 | WebSocket frames, fragments and reply reassembly, the SURB budget, each client share of the table of open mixnet sessions |
| `aes_proofs` | 24 | `net.nym` AES and `nonos_aes` against FIPS 197 and SP 800-38A; `nonos_aes` CMAC against RFC 4493 |
| `tls_proofs` | 167 | `nonos_tls` |
| `capsule_socks5_proofs` | 142 | `net.socks5` |
| `route_proof_proofs` | 36 | `RouteReport`, `may_report` and the attest board |

The counts come from host `cargo test` runs on 2026-12-21; `anon_tls12_proofs` also ignores 1. The Sphinx header and payload construction, LIONESS, ChaCha20, BLAKE2b, AES-256-GCM-SIV and the gateway handshake of `net.nym` are in none of these crates. Known-answer tests for them, a runner that registers with a live gateway, and an oracle in which Nym sphinx-packet code unwraps packets built by the source of the capsule are in `userland/capsule_net_nym/tests/live_gateway` and `userland/capsule_net_nym/tests/nym_interop`. Both need the network or crates.io, are not part of `nix flake check`, and were not run for this release.

## See also

- [How the Nym transport is built](anonymity-transports-nym.md)
- [How the Tor transport is built](anonymity-transports-tor.md)
- [Privacy networks](../using/privacy-network.md): the view of the user of the three choices
- [TLS and certificate trust](tls-and-certificates.md)
- [Capsule isolation](capsule-isolation.md)
- [Randomness and cryptography](randomness-and-cryptography.md)
- [Protections and limits](protections-and-limits.md)
- [Threat model](../overview/threat-model.md)
- [IPC services](../userland/ipc-services.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
- [Tor protocol notes](../../userland/capsule_net_anon/PROTOCOL.md)
- [Tor specifications](https://spec.torproject.org/)
- [Nym Sphinx packet library](https://github.com/nymtech/sphinx)
