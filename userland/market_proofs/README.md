# market_proofs

Host test crate (package `nonos_market_proofs`) for the market capsule. It
compiles the readiness gate of the capsule (`install_ready/checks.rs`,
`install_ready/arch.rs`), its release lookup (`find_release.rs`) and its
request header decode (`protocol/`) through `#[path]`, unchanged, and links
`marketplace_abi` with its canonical encoder. The market is described in
[docs/using/marketplace.md](../../docs/using/marketplace.md).

## What the tests check

The tests of the library, in four modules:

- `readiness_tests.rs`: a `linux.` distribution package is ready without
  shipping a proof, but only on a machine that hosts one; naming the hosted
  arch does not exempt a capsule from its proof; a capsule that ships a proof
  is ready; no index signature means no readiness.
- `release_tests.rs`: an empty release id is the first release, a named one is
  that release, and an unknown listing or release is none.
- `index_decode_tests.rs`: blobs from the encoder decode back, and damaged or
  boundary blobs from a fixed-seed generator decode within the caps or not at
  all.
- `request_tests.rs`: arbitrary request headers and bodies from a fixed-seed
  generator either decode or are refused.

The `boot_index_host` target mounts capsule_market `boot_index.rs` with an
empty baseline and stand-ins at its IPC edges: a catalogue of exactly the 8 MiB
cap is read whole and handed to ingest; one byte more is refused with its own
line and never taken; the refusal reasons of ingest are each said, and a stale
serial installs nothing.

`review_book_tests/two_machines.rs` is the two-machine acceptance of the
Agora (B10). Each machine holds its review key, the reviews written on it
and those it read, and its City (`city_agora`), and only encoded frames pass
between them, in a scrambled order. A review written on one is shown on the
other, both ways; a newer one replaces the older; a forged, unlisted,
replayed or flooded review, a frame with a reserved bit and a review planted
as written here are each refused.

## Running

```sh
cd userland/market_proofs
cargo test --release
```

CI runs it through `nix flake check` (`tools/nix/checks.nix`), with overflow
checks on and clippy over all targets.

## Not covered

Signature verification, `load_verified` (stood in by `boot_index_host`) and
the reply encoders are not mounted here.
