# Tor protocol, as implemented

`net.anon` is a client for the Tor network. This file records which parts of
Tor protocol it speaks, where each was read from, and what it leaves out.

Sources read:

- `gitlab.torproject.org/tpo/core/tor` at tag `tor-0.4.8.11`, for the link,
  circuit, relay and directory code.
- Tor `src/app/config/auth_dirs.inc` (main, 2026-11-27), for the directory
  authorities.
- Tor rend-spec-v3, section 6, for the onion service address
  (`HS_SERVICE_ADDR_SUFFIX` and `HS_SERVICE_ADDR_CHECKSUM_PREFIX`).

Before it joined Tor, this capsule was written against the Anyone fork of Tor
(`ator-protocol`, fork point Tor 0.4.8.11), and some of its known answers were
taken from the tree of that fork. Where that is so it is said below. What the fork
changed from Tor (its own authorities, no fallback mirrors, its own onion
address suffix and checksum, and a signed naming layer) is not carried any
more.

## What the capsule takes from Tor

| Surface | Where it is in Tor |
|---|---|
| Consensus document parsing | `src/feature/dirparse/ns_parse.c` |
| Document signature rules | `src/feature/dirparse/sigcommon.c` |
| Authority certificate parsing | `src/feature/dirparse/authcert_parse.c` |
| Link handshake | `src/core/or/connection_or.c` |
| Flow control | `src/core/or/sendme.c` |
| ntor handshake | `PROTOID` is `ntor-curve25519-sha256-1` |
| Cell commands | `or.h`: CREATE2 10, CREATED2 11, RELAY 3, RELAY_EARLY 9, VERSIONS 7, NETINFO 8, CERTS 129 |
| Relay commands | `or.h`: BEGIN 1, DATA 2, END 3, CONNECTED 4, SENDME 5, EXTEND2 14, EXTENDED2 15 |
| Cell geometry | `CELL_PAYLOAD_SIZE` 509, `CELL_MAX_NETWORK_SIZE` 514, `RELAY_HEADER_SIZE` 11 |
| Relay key material | `CPATH_KEY_MATERIAL_LEN` is `20*2+16*2`, so Df, Db, Kf, Kb |
| Relay digest | running SHA-1 over the 509 byte payload with the integrity field zeroed, first 4 bytes written back |
| Relay cipher | AES-128-CTR, zero IV, one keystream per direction per hop |
| Directory URL space | `/tor/...` |
| Window constants | CIRCWINDOW 1000/100, STREAMWINDOW 500/50 |

## Choices this capsule makes

**1. ntor only.** Every circuit is built with CREATE2 and the ntor handshake.
The capsule never sends the CREATE cell of TAP and carries no RSA-1024 onion skin.
ntor v3 is not negotiated.

**2. The RSA onion key is optional.** The microdescriptor parser accepts a
microdescriptor with or without an `onion-key`, since ntor never uses it.

**3. An Ed25519 identity is required.** A microdescriptor with no Ed25519
identity is dropped, so the link handshake can insist on an Ed25519
certificate chain and never fall back to an RSA-only peer.

**4. The directory comes from the authorities alone.** the client of Tor
bootstraps from fallback relays over their ORPort before it asks an authority.
This capsule does not do that yet: it fetches every document over plain HTTP
from the DirPort of an authority, and tries every authority before it calls the
network unreachable.

**5. The authorities are the nine v3 directory authorities of Tor.** From
`auth_dirs.inc`: moria1, tor26, dizum, gabelmoo, dannenberg, maatuska,
longclaw, faravahar and sekhmet, each with its address, its DirPort and the
SHA-1 of its v3 identity key. Serge, the bridge authority listed there too,
has no v3 identity and signs no consensus, so it is left out. A consensus is
believed when more than half of them, five of nine, have signed it, as the client requires of Tor. The list was checked against the consensus valid after
2026-11-27 14:00, which names exactly these nine in its `dir-source` lines,
with these addresses and ports, and carries a signature from each.

## Path rules

- Each relay is weighted for a position by the bandwidth weights of the consensus,
  the one chosen by its Guard and Exit flags (`Wgg`, `Wgd`, `Wmg`, `Wmm`,
  `Wme`, `Wmd`, `Wee`, `Wed`). A relay whose weight for a position is zero has
  no place there.
- No two hops are in the same /16, the line Tor draws for IPv4, as well as
  never being the same relay.
- No two hops are in the same family. A family is what the authorities
  publish on a relay `family-ids` line (dir-spec, consensus method 35 and
  later): two relays sharing any family ID are one family, whatever their
  addresses. Of 920 relays sampled from the consensus valid after 2026-11-27
  18:00, 462 were in a family, and 25 families spanned more than one /16, so
  the /16 rule alone let 2,149 same-family pairs share a path. A relay
  declaring more than eight family IDs is left out of the relay set rather
  than kept with some dropped.
- A consensus computed with a method below 37 is refused: below 37 a family
  may be carried only by the obsolete `family` line, which this client does
  not read. The network was at method 38 when this was written.
- An exit for web traffic must let both 80 and 443 out. A circuit is drawn
  before the scheme of the request is known, and an exit good for a plain
  fetch and not a secure one would fail at the last hop after three
  handshakes.
- The verb of an exit policy summary is read: a `reject` summary is inverted, never
  taken as the ports accepted.

`anon_ntor_proofs` reads a live consensus from `ANON_LIVE_CONSENSUS` when one
is given, and passes quietly when there is none.

## What this capsule implements

The network `required-client-protocols` line is checked against what this
client speaks (Cons 1-2, Desc 1-4, FlowCtrl 1, HSDir 2, HSIntro 4, HSRend 2,
Link 4-5, Microdesc 1-3, Relay 2-3), every version in every range named, in a
consensus whose signatures have verified. One it does not meet, or cannot
parse, is not installed, and the next is asked for ten minutes later; the
relays of a consensus already in hand serve until it runs out and no longer.
On 2026-11-27 the network required `Cons=2 Desc=2 FlowCtrl=1 Link=4
Microdesc=2 Relay=2`, which is met. It recommended DirCache=2, FlowCtrl=2 and
Relay=4-6 besides, which are not: were they required, this client would stop.

ntor only, CREATE2 and EXTEND2, link protocol 4 or 5, a three hop circuit over
guard, middle and exit, RELAY_BEGIN streams with authenticated v1 SENDMEs, and
a directory client that reads the microdescriptor consensus of Tor from the nine
authorities over their DirPorts.

Onion services, client side: The v3 onion services of Tor at `.onion` addresses,
with the checksum prefix `.onion checksum` (rend-spec-v3, section 6). The
address is held to the known answer of Tor (`test_build_address`: RFC the first key of 8032). The time periods and shared random choice, key blinding and the
subcredential, the HSDir ring, hs-ntor, INTRODUCE1, and the SHA3-256 and
AES-256 virtual hop are held to the known answers in `src/test/test_hs_common.c`
and `src/test/hs_ntor_ref.py` in the tree of Tor (tor-0.4.9.17). They were first
taken from the tree of the Anyone fork; compared on 2026-11-27, `hs_ntor_ref.py`,
`ntor_ref.py`, `test_hs_ntor.c` and `hs_pow.c` are byte for byte the same in
both, `test_hs_common.c` differs only in the address checksum and suffix and
the naming tests of the fork, and `hs_descriptor.c` encoders and client
authorization key derivation are unchanged. The release compared is
`tor-0.4.9.17.tar.gz` from dist.torproject.org, SHA-256
`ff372c41ee7013557fe5b7acd96c909950b27a7959c59fcb87c02591682fabe2`, the same
as the `.sha256sum` published beside it (its GPG signature was not checked).
The files the known answers rest on, by SHA-256, the same in the release and
in the fork:

| File | SHA-256 |
|---|---|
| `src/test/ntor_ref.py` | `bfe5b040ec541019f73f5a9a117602f1e324bf4f51c318dea2423186984377fb` |
| `src/test/hs_ntor_ref.py` | `8cf9efad2e597be3e744947d2462a9e0ab79e4a8ab4841fc297bad983695025b` |
| `src/test/test_hs_ntor.c` | `8aa2ad8db36d92785a851b08563c916e6bb823e913445f634c6ca6362f8e4990` |
| `src/feature/hs/hs_pow.c` | `5466e3a22aaed5b4129eef76d068056132f388f25eba602b5c2ef107ef7f34ad` |

Client authorization follows `hs_descriptor.c` and its `.auth_private`
key format. Proof of work (proposal 327) follows `hs_pow.c` and
`hs_client.c`. Its HashX and Equi-X in `userland/nonos_equix` are held to the
`src/ext/equix` build in the tree of Tor (tor-0.4.9.17), and its extension field to
`src/test/test_hs_pow.c`. The solver is interpreted only. Not yet seen
against the live network.

The link is TLS 1.3 from nonos_tls. A relay that refuses it with
protocol_version or handshake_failure gets one TLS 1.2 handshake from this
the client of capsule in src/link/tls12. That client accepts only ECDHE-RSA
over P-256 with ChaCha20-Poly1305 or AES-256-GCM. It has no renegotiation
and no resumption, and it refuses the downgrade mark of RFC 8446. It is held to
nine recorded OpenSSL 3.0 handshakes in anon_tls12_proofs.

Op 12, once OP_RESOLVE_NAME, and errnos 23 to 25 served the Anyone fork
short names, which Tor does not have. They are retired, and their numbers are
not given to anything else.

OP_OPEN_STREAM answers E_NO_CIRCUIT 10 while no circuit a stream may take is
open, and E_NO_EXIT 26 when no exit in the consensus lets the stream port
out, or every one that does refused it this boot. The first is worth asking
again a second later; the second is not, until the consensus changes. E_NO_EXIT
is said only of a whole directory, every microdescriptor batch asked and no
refresh under way: until then relays are still joining, and a port no exit in
hand lets out is E_NO_CIRCUIT.

Conflux, congestion control and ntor v3 are not
implemented, and each is listed here rather than left to be discovered.

## Why this client, and not Arti

When NØNOS left the Anyone network for Tor, the choice was to keep this
client and bring it up to the Tor of the today, or to adopt Arti, the Rust client of the Tor Project. This client was kept. The comparison, measured on
2026-11-27:

| | this client | Arti 0.48.0 |
|---|---|---|
| Rust it runs, own code | 20,077 lines (`src/`) | 247,892 lines (its `tor-*` and `arti-*` crates) |
| Rust it builds from, with every crate it depends on | the above, `nonos_tls` (7,155), `nonos_equix` (1,547) and the shared NØNOS crypto crates | 2,830,620 lines in 386 crates |
| C it links | none | SQLite (270,066 lines) and zstd (59,350 lines), bundled |
| Runtime it needs | none: one IPC serve loop, sockets through `net.tcp` | `std`, tokio and mio, and a filesystem for its state and directory cache |
| Its host proofs | 269 in `anon_ntor_proofs`, 68 in `anon_onion_proofs`, 34 in `anon_tls12_proofs`, 18 in `anon_link_proofs` and 17 in `net_anon_proofs`, each mounting the shipped source by path | none of them carry over: they mount this source |

The Arti figures are for `arti-client` 0.48.0 with its default features off
and `tokio`, `rustls`, `onion-service-client`, `pt-client`, `bridge-client`
and `compression` on, every crate `cargo tree -e normal` lists for
x86_64 Linux (procedural macros, which run only at build time, included),
counted in `.rs` files outside `tests`, `benches` and `examples`. With its default features on it also links OpenSSL, through
`native-tls`.

The reasons, in order of weight:

- **The trusted computing base.** the crates of Arti are twelve times this
  client code, and with what they depend on, about a hundred times this
  client together with its TLS and Equi-X crates, plus 330,000 lines of C.
  All of it would sit inside the anonymity boundary.
- **The capsule authority.** This client holds Network, IPC, Memory and
  Crypto and nothing else; it touches no file. Arti keeps its state and
  directory cache in SQLite on disk, so the capsule would need a filesystem
  grant, and its state would outlive the boot. This service has never
  written anything to storage (README, "Privacy and persistence").
- **The runtime.** NØNOS `std` layer builds unmodified `std` crates, but
  there is no tokio or mio backend for it, and readiness waiting on
  `net.sockets` is still being built. Arti would wait on that work; this
  client does not.
- **The proofs.** The host proofs above hold this source to the known of Tor
  answers and to live Tor documents. Adopting Arti would leave them proving a
  client NØNOS no longer runs.

What Arti has that this client lacks is the Tor Project maintaining it as
the network changes. This client answers that by reading what the network
requires (`required-client-protocols`) and refusing to run past what it
speaks, and by each gap being listed in this file rather than left to be
found.
