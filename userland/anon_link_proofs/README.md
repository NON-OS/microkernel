# anon_link_proofs

Host-runnable proofs for `net.anon` link handshake: the VERSIONS cell, the
Ed25519 certificates and the CERTS cell chain that binds a TLS session to a
the identity of the relay. The crate includes the `link/` of the capsule and `cell/`
sources by `#[path]`, and takes Ed25519 and SHA-256 from the primitives of the kernel through `crypto_proofs`, so both halves are real code.

The vectors in `vectors/` are a CERTS cell and the TLS leaf certificate
captured from a live relay of the Anyone network, which `net.anon` joined before it moved to
Tor; its link handshake is Tor (`vectors/source.txt`). The tests check that
the chain binds to the right identity, and that a tampered, reordered or
mismatched chain is refused (`bind_tests`, `bind_tamper_tests`,
`bind_reject_tests`), plus the certificate and version parsing.

 records this crate as failing for want of
`vectors/certs_cell.bin`. The vector is in the tree at this commit; no
committed log shows the crate passing on it.

Run: `cd userland/anon_link_proofs && cargo test --release`. `nix flake check` runs it as
`proofs-anon_link_proofs` (`tools/nix/checks.nix`): `cargo test --release` with overflow
checks on, then clippy; CI runs `nix flake check` in `.github/workflows/verify.yml`.;

See [how the Tor transport is built](../../docs/security/anonymity-transports-tor.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
