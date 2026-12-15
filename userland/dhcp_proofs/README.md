# dhcp_proofs

Host-runnable proofs for `net.dhcp.client` request header decode. The crate includes
the `src/protocol/` of the capsule, `userland/capsule_net_dhcp/src/server/parse_req.rs` (`parse` and
`refused`) and `userland/capsule_net_dhcp/src/server/respond.rs` by `#[path]` and runs it over a stand-in
`nonos_libc` (`net_proofs/shim`) that keeps each reply, so what is tested is
the code that ships.

- Whatever bytes a client sends, `parse` either accepts a request or refuses
  it, and a refused frame is answered: under the op and request id it names,
  or under zeros when it is too short to name them. Before this the capsule
  dropped such a frame and its caller waited out its whole call timeout.

Not covered here: the rest of the capsule. The DHCP parser, the frame checks and the
lease admin rule are in `net_proofs`.

Run: `cd userland/dhcp_proofs && cargo test --release`. `nix flake check` runs it as
`proofs-dhcp_proofs` (`tools/nix/checks.nix`): `cargo test --release` with overflow
checks on, then clippy; CI runs `nix flake check` in `.github/workflows/verify.yml`.

See [the network stack](../../docs/using/wifi-and-networking.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
