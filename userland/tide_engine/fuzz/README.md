# tide_engine fuzz targets

cargo-fuzz targets for [`tide_engine`](../README.md), listed with their
corpora in [`fuzz/targets.json`](../../../fuzz/targets.json).

| Target | What it holds |
|---|---|
| `gguf_header` | Any bytes as a GGUF header, metadata and tensor table: a malformed file is refused, never a panic. |
| `q4k_block` | Random Q4_K blocks against ggml decode and the scalar class, on every class this CPU runs, tile kernels included. |
| `tile_rows` | `Kernels::rows16` and `Kernels::batch` with any kind, row length and batch, the weights ending at a guard page (`guarded.rs`), so no kernel reads past its input. |

```sh
cd userland/tide_engine/fuzz
cargo +nightly fuzz run gguf_header corpus/gguf_header
```

The committed corpus of each target is its seed; a crash found becomes a test
in `tide_engine_proofs`.
