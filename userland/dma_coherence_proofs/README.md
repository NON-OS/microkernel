# dma_coherence_proofs

Host proofs for DMA with devices that do not snoop the CPU caches, as on aarch64 boards without `dma-coherent`. The kernel cache-line span, the cut of the uncached block from the low pool, and the streaming-sync lines of libc are mounted by `#[path]` ([`src/lib.rs:5`](src/lib.rs#L5 "cache_span"), [`src/lib.rs:7`](src/lib.rs#L7 "carve"), [`src/lib.rs:9`](src/lib.rs#L9 "dma_lines")), and a model of a write-back cache beside such a device shows why each flush is needed ([`Cargo.toml:4`](Cargo.toml#L4 "snoop")). 12 tests pass.

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `cache_span`, `carve` and `dma_lines` from the kernel and libc |
| [`src/model.rs`](src/model.rs) | a write-back cache and a device that reads and writes memory only; a Non-cacheable read may be answered by a line a cacheable alias brought in ([`model.rs:2`](src/model.rs#L2 "write-back")) |

## What it proves

| File | Property |
|---|---|
| [`span_tests.rs`](src/span_tests.rs) | every cache line a span touches and no other, for line sizes 16 to 128; wraps and bad line sizes touch nothing; the line size is `CTR_EL0.DminLine` in words ([`span_tests.rs:19`](src/span_tests.rs#L19 "every_line_touched_and_no_other")) |
| [`model_tests.rs`](src/model_tests.rs) | a device reads stale data until lines are cleaned; the CPU reads stale data until lines are dropped; one cacheable alias breaks an uncached pair ([`model_tests.rs:51`](src/model_tests.rs#L51 "uncached_on_both_sides_needs_nothing_and_one_cacheable_alias_breaks_it")) |
| [`carve_tests.rs`](src/carve_tests.rs) | over every page-aligned base in 8 MiB and every size to 12 MiB, the block is aligned inside the pool and the rest is the largest run; wrapping edges are refused ([`carve_tests.rs:17`](src/carve_tests.rs#L17 "the_block_is_aligned_inside_and_the_rest_is_the_largest_run")) |
| [`order_tests.rs`](src/order_tests.rs) | read from kernel source: the block is flushed, its entry cleared, the TLB flushed, then made Non-cacheable; an uncached grant for a non-snooping device has one source ([`order_tests.rs:16`](src/order_tests.rs#L16 "the_block_is_broken_before_it_is_made_and_made_uncached")) |

## Run it

```sh
cargo test --manifest-path userland/dma_coherence_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-dma_coherence_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 12 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The order tests read the kernel source as text; they do not execute the page-table code ([`order_tests.rs:7`](src/order_tests.rs#L7 "include_str")).
- The cache is a model; no aarch64 board or real cache maintenance instruction is exercised.
