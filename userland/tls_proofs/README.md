# tls_proofs

Host-runnable proofs for `nonos_tls`, which five capsules depend on. The crate
includes the real `nonos_tls` source by `#[path]`. Its stand-in `nonos_libc`
answers every crypto call with the handlers of the crypto capsule, so
signatures are verified by the code of the pool.

The inputs are bytes captured from a live relay of the Anyone network (which `net.anon` joined before Tor), the RFC 8448 handshake
trace, the chain a re-signing gateway served, and a TLS server played in
`src/tests/fake_server.rs` that signs its CertificateVerify. The tests
(`src/tests/`) cover the key schedule against RFC 8448, the handshake step by
step, HelloRetryRequest, the P-256 share, the flight order (one Certificate,
none after CertificateVerify), the certificate message and SPKI parsing, the
chain walk length, authority, validity and name rules (forged names
included), the record size limits, alerts, and application data reads.
`src/tests/hostile_flight.rs` replays 37 hostile flights that
`src/hostile_flight.rs` seals under real handshake keys (overlong
extensions and lengths, DER nested wrongly or too deep, messages out of
order, records cut, flipped or of one byte): each ends as
`src/fixtures/hostile.txt` lists beside its bytes, none verifies, and a read holds a
bounded peak.

Run: `cd userland/tls_proofs && cargo test --release`. `nix flake check` runs it
as `proofs-tls_proofs` (`tools/nix/checks.nix`), and `.github/workflows/fuzz.yml`
fuzzes it.

See [the network stack](../../docs/using/wifi-and-networking.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
