# Tor protocol, as implemented

`net.anon` is a client for the Tor network. This file records which parts of
Tor protocol it speaks, where each was read from, and what it leaves out.

Sources read:

- `gitlab.torproject.org/tpo/core/tor` at tag `tor-0.4.8.11`, for the link,
  circuit, relay and directory code.
- Tor src/app/config/auth_dirs.inc (main, 2026-11-27), for the directory
  authorities.
- Tor rend-spec-v3, section 6, for the onion service address
  (`HS_SERVICE_ADDR_SUFFIX` and `HS_SERVICE_ADDR_CHECKSUM_PREFIX`).

Before it joined Tor, this capsule was written against the Anyone fork of Tor
(`ator-protocol`, fork point Tor 0.4.8.11), and some of its known answers were
taken from the tree of that fork. Where that is so, the
part that holds it says so. What the fork changed from Tor (its own authorities, no fallback mirrors, its own onion
address suffix and checksum, and a signed naming layer) is not carried any
more.

## Parts

- [What the capsule takes from Tor, the choices it makes, and its path rules](docs/protocol_choices.md)
- [What the capsule implements](docs/protocol_surface.md)
- [Why this client, and not Arti](docs/protocol_arti.md)
