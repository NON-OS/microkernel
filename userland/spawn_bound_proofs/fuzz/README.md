# spawn_bound_proofs fuzz

A cargo-fuzz target for the environment a caller hands a start, through the kernel files
[spawn_bound_proofs](../README.md) holds its tests to, mounted here by path as they ship.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`start_env`](fuzz_targets/start_env.rs#L63 "fuzz_target!(") | Nothing panics; a blob [`parse`](../../../src/process/core/start_env.rs#L51 "pub fn parse") takes is exactly its entries ([`start_env.rs:73`](fuzz_targets/start_env.rs#L73 "the blob taken")), each a name, `=` and a value within every bound and no name twice ([`start_env.rs:40`](fuzz_targets/start_env.rs#L40 "fn holds")); the header the kernel writes for it reads back through [`of_header`](../../../src/process/core/start_header.rs#L45 "pub fn of_header") as the same variables ([`start_env.rs:59`](fuzz_targets/start_env.rs#L59 "the header read back")); and a header of any words is read only by the same rule. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The spawn that carries the environment, and the start of the program that reads it, are not
  fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/spawn_bound_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run start_env -- -max_total_time=1800
```
