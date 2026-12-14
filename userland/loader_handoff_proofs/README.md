# loader_handoff_proofs

Host proofs for the aarch64 kernel taking the handoff a NONOS loader passes in
`x1` (ledger item C-49 in [`Cargo.toml`](Cargo.toml)): where a handoff may lie,
checked against a model over generated memory maps, and the order the boot
path keeps from `start.S` to the shared handoff every reader asks for. The
kernel file `src/arch/aarch64/boot/loader/place.rs` is mounted with `#[path]`
and run; the other tests read kernel source
([`src/lib.rs:7`](src/lib.rs#L7 "place")). No other crate depends on it.

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L7 "place") | mounts `place.rs` from the kernel |
| [`src/source.rs`](src/source.rs#L4 "raw") | reads kernel source for the order it keeps |
| `src/*_tests.rs` | the tests |

## What it proves

| File | Property | Cite |
|---|---|---|
| `place_tests.rs` | `place` agrees with the written rule over generated maps: non-empty, 8-byte aligned, not at zero, wholly inside one region the tree names | [place](src/place_tests.rs#L16 "agrees_with_the_rule_over_generated_maps"), [model](src/place_tests.rs#L7 "model") |
| `order_tests.rs` | `x1` is carried from the first instruction to `kernel_entry` | [x1](src/order_tests.rs#L9 "x1_reaches_kernel_entry") |
| `order_tests.rs` | the handoff is copied while the MMU is off, and only when whole and current | [copy](src/order_tests.rs#L31 "copied_only_when_whole_and_current") |
| `install_tests.rs` | the copy is installed through the shared checks only where the kernel stays, and its word on what was verified is the only one the measurement takes | [install](src/install_tests.rs#L8 "installed_through_the_shared_checks_where_the_kernel_stays") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/loader_handoff_proofs/Cargo.toml
```

Run on 2026-12-14: 5 tests passed, 0 failed. The tests read paths relative
to the crate directory, which `--manifest-path` gives them.

## Limits

`order_tests.rs` and `install_tests.rs` check the written order of the
source, not a boot. A real aarch64 boot through the loader is held by the
boot cells on the [aarch64 page](../../docs/architectures/aarch64.md).
