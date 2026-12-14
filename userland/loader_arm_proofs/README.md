# loader_arm_proofs

Host proofs for the aarch64 UEFI loader in `nonos-bootloader`: the pure rules
(device tree header, arm64 Image header, ID register fields, block placement,
handed-over regions, the entropy rule) against their specifications, the order
of the entry sequence read from source, and the set/way cache walk `walk.S`
assembled and run on aarch64 with stand-ins for the system registers. Every
file under test is the shipped loader source, mounted with `#[path]`
([`Cargo.toml`](Cargo.toml), [`src/lib.rs:6`](src/lib.rs#L6 "block_layout")).
No other crate depends on it.

## What it holds

| Path | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L6 "block_layout") | mounts `block_layout`, `fdt_header`, `geometry`, `handed`, `id_fields`, `image_header`, `image_rules` and `strong_rule` from the loader |
| [`src/walk.rs`](src/walk.rs#L12 "walk_harness") | assembles `walk.S` between `standin.S` and `harness.S`, aarch64 only |
| [`src/walk_model.rs`](src/walk_model.rs#L8 "Shape") | CLIDR_EL1, CCSIDR_EL1 (both layouts) and DC CISW operands from the Arm ARM, apart from the walk |
| [`src/source.rs`](src/source.rs#L5 "code") | reads loader source for the order it keeps |

## What it proves

| File | Property | Cite |
|---|---|---|
| `header_tests.rs` | a device tree is its big-endian magic and size; Image header and ID fields match their layouts | [fdt](src/header_tests.rs#L17 "a_tree_is_its_big_endian_magic_and_size") |
| `image_rules_tests.rs` | x86_64 keeps its two load ways and refuses the rest; a missing required header refuses | [rules](src/image_rules_tests.rs#L7 "x86_64_keeps_its_two_ways_and_refuses_the_rest") |
| `layout_tests.rs` | the self-relocating image keeps its offset in a whole 2 MiB block inside the allocation | [layout](src/layout_tests.rs#L13 "the_image_keeps_its_offset_in_a_whole_block_inside_the_allocation") |
| `rule_tests.rs` | only the loader memory types are cleaned and handed over; a demanding platform needs a strong entropy source | [handed](src/rule_tests.rs#L9 "only_the_loaders_own_memory_types_are_handed_over"), [entropy](src/rule_tests.rs#L16 "a_demanding_platform_needs_a_strong_source") |
| `enter_source_tests.rs` | entry masks, turns the data cache off, walks, turns the MMU off, then branches | [enter](src/enter_source_tests.rs#L10 "masks_then_data_cache_off_then_walk_then_mmu_off_then_branch") |
| `walk_source_tests.rs` | no load or store once the data cache is off; each level ends in a barrier | [walk source](src/walk_source_tests.rs#L10 "no_load_or_store_once_the_data_cache_is_off") |
| `walk_tests.rs`, `walk_width_tests.rs` (aarch64 only) | the walk cleans the levels the model names, skips absent and instruction-only ones, and reads CCSIDR fields at full width | [walk](src/walk_tests.rs#L9 "split_l1_and_unified_l2"), [width](src/walk_width_tests.rs#L8 "the_wide_layout_reaches_past_the_narrow_fields") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/loader_arm_proofs/Cargo.toml
```

Run on 2026-12-14 on an x86_64 host: 19 tests passed, 0 failed. The 8 walk
tests are compiled only for `target_arch = "aarch64"`
([`src/lib.rs:22`](src/lib.rs#L22 "walk")), so they did not run here. The flake
check runs this crate only on x86_64 Linux
([`tools/nix/checks.nix`](../../tools/nix/checks.nix)), and
`nonos-ci/check-proofs-every-arch.sh` only type-checks it for aarch64.

## Limits

The `Cargo.toml` header says the walk runs under qemu-user; no runner for that
was found wired in the tree, so the walk tests were not run. Source-order
checks prove the written order, not the order a CPU executes.
