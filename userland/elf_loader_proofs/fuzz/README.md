# elf_loader_proofs fuzz

cargo-fuzz targets for the kernel ELF loader passes of [elf_loader_proofs](../README.md), over the host machine of `src/phys` ([`Cargo.toml:31`](Cargo.toml#L31 "elf_loader_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`relocate`](fuzz_targets/relocate.rs#L67 "fuzz_target!(") | Any bytes as a capsule ELF, raw or as edits of a well-formed image with relocations, through the RELATIVE relocation pass as it ships ([`relocate.rs:54`](../../../src/elf/loader/core/relocate.rs#L54 "apply_relative_relocations")) over one data page mapped writable ([`fuzz_glue.rs:38`](../src/fuzz_glue.rs#L38 "relocate_any")): the pass never panics, and every word of the page it changes holds the load base plus the addend of a RELATIVE entry that names that word's exact offset. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/elf_loader_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run relocate
```
