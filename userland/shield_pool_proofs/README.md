# shield_pool_proofs

Host proofs for the wallet core the shield capsule moves onto: `shielded-pool-core` of
NON-OS/shielded-pool at `8adf644b7076b244bceae7941d6d67dedc8e3e27`, the pool with its note tree at
depth 26. Nothing here ships; the crate pins the core and holds it to the vectors of its own
commit before any capsule calls it.

## What it checks

`tests/vectors.rs` reads three files of the pool `spec/vectors` at that commit, copied unchanged
into `fixtures/`, each held to the SHA-256 the pool lists for it (`tests/support/fixture.rs`):

| Fixture | Held to |
|---|---|
| `keys.json` | nk, pk, owner tags, commitments, nullifiers and dummy nullifiers of the transfer statement, derived by the core |
| `record.json` | the four 1,506-byte records: each decodes, encodes to the same bytes and gives the 80 public words the pool computes |
| `poseidon2.json` | the empty node at height 26, which is the empty root of the core tree; the depth is 26 and the insert depth is the depth less the subtree height |

## Build and test

```
cargo test --manifest-path userland/shield_pool_proofs/Cargo.toml
```

The commit is pinned in `Cargo.toml` and `Cargo.lock`; the flake fetches it by the tree hash in
`tools/nix/git-sources.json`, and `deny.toml` allows the repository as a git source.
