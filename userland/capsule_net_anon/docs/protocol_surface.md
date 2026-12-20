# Tor protocol, as implemented: what the capsule implements

This page lists the parts of the Tor protocol the capsule implements.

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
AES-256 virtual hop are held to the known answers in src/test/test_hs_common.c
and src/test/hs_ntor_ref.py in the tree of Tor (tor-0.4.9.17). They were first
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
| src/test/ntor_ref.py | `bfe5b040ec541019f73f5a9a117602f1e324bf4f51c318dea2423186984377fb` |
| src/test/hs_ntor_ref.py | `8cf9efad2e597be3e744947d2462a9e0ab79e4a8ab4841fc297bad983695025b` |
| src/test/test_hs_ntor.c | `8aa2ad8db36d92785a851b08563c916e6bb823e913445f634c6ca6362f8e4990` |
| src/feature/hs/hs_pow.c | `5466e3a22aaed5b4129eef76d068056132f388f25eba602b5c2ef107ef7f34ad` |

Client authorization follows `hs_descriptor.c` and its `.auth_private`
key format. Proof of work (proposal 327) follows `hs_pow.c` and
`hs_client.c`. Its HashX and Equi-X in `userland/nonos_equix` are held to the
`src/ext/equix` build in the tree of Tor (tor-0.4.9.17), and its extension field to
src/test/test_hs_pow.c. The solver is interpreted only. Not yet seen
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
