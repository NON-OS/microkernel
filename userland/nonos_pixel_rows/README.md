# nonos_pixel_rows

`nonos_pixel_rows` converts, blends and resamples rows of 32-bit pixels for the compositor and the Wayland bridge, a row at a time ([`lib.rs:17`](src/lib.rs#L17 "compositor")). It runs AVX2 where the processor has it and the kernel saves the YMM state, SSE2 on every other x86-64, NEON on aarch64, and plain Rust elsewhere; every path gives the same bytes as the plain one, which [pixel_rows_proofs](../pixel_rows_proofs/README.md) checks. Its users are `compositor` and `capsule_linux`, with `compositor_proofs`, `capsule_linux_proofs`, `capsule_wayland_proofs` and `mechanism_proofs` on the host (their `Cargo.toml`).

## How it works

- A row is a byte slice of little-endian pixels, alpha in the top byte, not necessarily aligned ([`lib.rs:18`](src/lib.rs#L18 "alpha")).
- [`level`](src/level.rs#L36 "level") reads CPUID once and picks AVX2 only when OSXSAVE, AVX and AVX2 are set and XCR0 bits 1 and 2 say the kernel saves YMM ([`detect`](src/level.rs#L52 "detect")); otherwise SSE2; on aarch64 always NEON; and `Scalar` anywhere else.
- Each operation runs the vector path on whole blocks and the plain path on the tail. From [`src/composite.rs:33`](src/composite.rs#L33 "level"):

```rust
    let done = match level() {
        #[cfg(target_arch = "x86_64")]
        Level::Avx2 => {
            let k = n / 32 * 32;
            // SAFETY: `level` found AVX2 on this processor, and both rows hold at
            // least `k` bytes (32-byte blocks), and `&mut` and `&` rows cannot overlap.
            unsafe { crate::avx2::composite(dst.as_mut_ptr(), src.as_ptr(), k) };
            k
        }
```

## What it holds

| File | Holds |
|---|---|
| [`src/composite.rs`](src/composite.rs#L28 "composite_row") | the compositor layer rule: straight alpha, result opaque |
| [`src/blend.rs`](src/blend.rs#L33 "over_row") | premultiplied source-over: over, under, over one colour, flatten |
| [`src/opaque.rs`](src/opaque.rs#L23 "opaque_row") | XRGB to ARGB, alpha set |
| [`src/nearest.rs`](src/nearest.rs#L52 "nearest_row") | nearest-pixel scaling with a column table built once per frame |
| [`src/scalar.rs`](src/scalar.rs#L22 "over") | the plain rules every vector path must match |
| [`src/sse2.rs`](src/sse2.rs#L17 "SSE2"), [`src/avx2.rs`](src/avx2.rs#L17 "AVX2") | four and eight pixels at a time |
| [`src/neon.rs`](src/neon.rs#L17 "NEON") | four pixels at a time on aarch64 |
| [`src/level.rs`](src/level.rs#L26 "Level") | which path this processor runs |
| [`src/words.rs`](src/words.rs#L21 "bytes_mut") | `u32` pixels seen as bytes |

## Run it

```
cargo test --manifest-path userland/pixel_rows_proofs/Cargo.toml
```

The crate itself has no tests (0 run here on 2026-12-14); see [pixel_rows_proofs](../pixel_rows_proofs/README.md).

## Limits

- Only the path the test host picks, plus the plain path, runs on any one machine; AVX2 is checked only on a host that has it, NEON only on an aarch64 host or under `qemu-aarch64`.
- No speed figure for these rows is recorded in the tree.
