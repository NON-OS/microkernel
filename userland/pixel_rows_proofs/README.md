# pixel_rows_proofs

`pixel_rows_proofs` holds [nonos_pixel_rows](../nonos_pixel_rows/README.md) to two answers: every vector path gives the bytes the plain path gives, and the plain path gives the bytes the per-pixel routines it replaced gave. The crate source is mounted with `#[path]`, so the tests run the rows as they ship ([`lib.rs:17`](src/lib.rs#L17 "nonos_pixel_rows")). The old routines are kept only here, as the reference ([`reference.rs:18`](src/reference.rs#L18 "reference")).

## What it proves

| File | Property | Cite |
|---|---|---|
| `paths.rs` | every path this host can take is listed, so each is held to one answer whatever `level` picks | [`kernels`](src/tests/paths.rs#L73 "kernels") |
| `blend_tests.rs` | the over rule equals the old rule for every channel and alpha; over, under, flatten and damaged boxes equal the old loops on every path | [`blend_tests.rs:25`](src/tests/blend_tests.rs#L25 "the_rule_is_the_old_rule_for_every_channel_and_alpha") |
| `blend_opaque_tests.rs` | blocks of opaque pixels, which the vector paths copy with no arithmetic, give the same bytes as the old loops | [`blend_opaque_tests.rs:17`](src/tests/blend_opaque_tests.rs#L17 "opaque") |
| `composite_tests.rs` | the compositor mix equals the old blend for every alpha and channel; a clear pixel keeps the destination alpha | [`composite_tests.rs:63`](src/tests/composite_tests.rs#L63 "the_mix_is_the_old_blend_for_every_alpha_and_channel") |
| `opaque_tests.rs` | every path sets alpha as the old loop did; a ragged row keeps its last bytes | [`opaque_tests.rs:22`](src/tests/opaque_tests.rs#L22 "every_path_sets_alpha_as_the_old_loop_did") |
| `nearest_tests.rs` | rows scale as the old resample did; an empty side has no table and a short source writes nothing past it | [`nearest_tests.rs:34`](src/tests/nearest_tests.rs#L34 "rows_scale_as_the_old_resample_did") |

Inputs come from the seeded generator in [`rng.rs`](src/rng.rs#L17 "Rng").

## Run it

```
cargo test --manifest-path userland/pixel_rows_proofs/Cargo.toml
cargo run --release --manifest-path userland/pixel_rows_proofs/Cargo.toml --example rows_bench
```

Run on 2026-12-14: 19 tests passed, 0 failed. Run on 2026-12-23 for aarch64 under `qemu-aarch64`: 20 passed, 0 failed. The bench prints the median of 15 timed runs, old routine against rows ([`rows_bench.rs:37`](examples/rows_bench.rs#L37 "median")); it was not run here and no result of it is recorded in the tree.

## Limits

- The AVX2 path is exercised only on a host whose processor and kernel give AVX2, the NEON path only on aarch64. An emulated run shows the bytes are right and says nothing of speed.
- Equality with the old routines is checked on seeded random rows and chosen edge rows, not on every input.
