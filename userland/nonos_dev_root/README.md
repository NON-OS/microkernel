# nonos_dev_root

`nonos_dev_root` builds the proof an app made with `nonos dev` carries to a second machine: a v5 policy tree with one real leaf for the program measurement and its capabilities, the root that tree folds to, and the NZKPATH2 trailer the spawn gate folds against that root ([`app_proof`](src/tree.rs#L57 "app_proof")). The Terminal calls it when a build finishes ([`built.rs:53`](../capsule_terminal/src/command/builtin/dev/built.rs#L53 "app_proof_of")) and `nonos_dev_release_check` reuses its epoch ([`fold.rs:26`](../nonos_dev_release_check/src/fold.rs#L26 "EPOCH")). A root it makes admits one image with exactly one capability set and nothing else. Pure, `no_std` with `alloc` ([`lib.rs`](src/lib.rs#L19 "no_std")).

## How it works

- Slot 0 holds the leaf of the capsule context (BLAKE3 measurement, caps, [`EPOCH`](src/tree.rs#L35 "EPOCH") 1); every other slot is padding drawn from a seed derived from the measurement and caps ([`pad_seed`](src/tree.rs#L47 "pad_seed")), so the root is a function of the program and its caps alone ([`tree.rs:16`](src/tree.rs#L16 "tree")).
- The trailer is checked with `verify_v5`, the same fold the gate runs, before it is returned ([`tree.rs:66`](src/tree.rs#L66 "verify_v5")).
- [`app_proof_of`](src/tree.rs#L71 "app_proof_of") measures an image as the spawn gate does, BLAKE3-256 of the bytes.
- The kernel folds a release trailer with the same context in [`fold`](../../src/security/dev_roots/release.rs#L49 "fold").

The start of the tree, from [`src/tree.rs:57`](src/tree.rs#L57 "app_proof"):

```rust
pub fn app_proof(measurement: &[u8; 32], caps: u64) -> Option<AppProof> {
    let h = Poseidon::new();
    let ctx = capsule_context(measurement, caps, EPOCH);
    let seed = pad_seed(measurement, caps);
    let mut leaves: Vec<_> = (0..1u32 << DEPTH_V5).map(|i| pad_leaf(&h, &seed, i)).collect();
    leaves[0] = leaf_at(&h, Kind::Capsule, &ctx, 0)?;
```

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs#L23 "tree") | crate root, re-exports of the tree module |
| [`src/tree.rs`](src/tree.rs#L40 "AppProof") | `AppProof`, `app_proof`, `app_proof_of`, the padding seed |
| [`tests/proof.rs`](tests/proof.rs#L37 "the_root_admits_the_program_it_was_built_for") | the root admits its program; another image, caps or epoch is refused; padding opens nothing |
| [`tests/release_form.rs`](tests/release_form.rs#L44 "the_kernel_finds_the_root_the_developer_built") | the release fold finds the root at slot 0 and no root for a cap more or less or another slot |

## Run it

```
cargo test --manifest-path userland/nonos_dev_root/Cargo.toml
```

Run here on 2026-12-14: 9 tests passed, 0 failed.

## Limits

- It builds the tree and trailer only; enrolling the root on a machine is the kernel ([`enrol_release`](../../src/security/dev_roots/release.rs#L101 "enrol_release")).
- `nonos dev` end to end on a booted image is row O-R15, open ([os-apps](../../docs/release/0.9.4/os-apps.md)).
