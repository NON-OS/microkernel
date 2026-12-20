# Tor protocol, as implemented: what is taken and chosen

This page covers the parts of Tor the capsule takes, the choices it makes on
its own, and the rules it builds paths by.

## What the capsule takes from Tor

| Surface | Where it is in Tor |
|---|---|
| Consensus document parsing | src/feature/dirparse/ns_parse.c |
| Document signature rules | src/feature/dirparse/sigcommon.c |
| Authority certificate parsing | src/feature/dirparse/authcert_parse.c |
| Link handshake | src/core/or/connection_or.c |
| Flow control | src/core/or/sendme.c |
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
