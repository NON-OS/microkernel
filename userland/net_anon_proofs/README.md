# net_anon_proofs

Host-runnable proofs for `net.anon` request header decode. The crate includes
the `server/parse_req.rs` of the capsule, `server/respond.rs`, `protocol/` and
the cell geometry and circuit window it names, by `#[path]`, over the stand-in
`nonos_libc` of `net_proofs/shim`, which keeps each reply.

- Whatever bytes a client sends, a frame that does not parse is answered
  rather than dropped. The capsule answers it under `E_BAD_OP` and request id
  0; the tests pin that.

- The warm circuit (`manager/warm_rule.rs`): drawn only while the network is
  up and another circuit serves the rest, never past `CIRCUIT_MAX`; taken by
  install streams only; retired at its first failure or after
  `CIRCUIT_DIRTY_SECONDS`. The SOCKS greeting (`server/socks/wire.rs`) reads
  the install mark within the methods it counts.
- [`fuzz/`](fuzz/README.md): the SOCKS greeting, username and password and
  CONNECT readers over any bytes, and over every prefix of a whole one.

Not covered here: everything else in `net.anon`, which `anon_ntor_proofs` and
`anon_link_proofs` hold.

Run: `cd userland/net_anon_proofs && cargo test --release`. `nix flake check` runs it as
`proofs-net_anon_proofs` (`tools/nix/checks.nix`): `cargo test --release` with overflow
checks on, then clippy; CI runs `nix flake check` in `.github/workflows/verify.yml`.

See [how the Tor transport is built](../../docs/security/anonymity-transports-tor.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
