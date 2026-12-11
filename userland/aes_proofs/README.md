# aes_proofs

Host tests for the software AES. `nonos_aes` is checked against FIPS 197 and its
CTR mode against SP 800-38A, with its S-box and `xtime` mounted by `#[path]` and
compared with a table. Its inverse cipher runs FIPS the two worked examples of 197
backwards and round-trips blocks that put every byte value through every state
position; its CMAC is held to the four examples of RFC 4493 and to every split of
every prefix. The AES inside `capsule_net_nym` (`src/crypto/aes`) is mounted
the same way and held to the same vectors. 23 tests.

Run with `cargo test --release` from this directory. `nix flake check` runs
the same as `proofs-aes_proofs`, with overflow checks on and clippy. See [the proofs page](../../docs/overview/proving-the-kernel.md).
