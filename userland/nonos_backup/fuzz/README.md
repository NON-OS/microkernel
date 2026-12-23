# nonos_backup fuzz

A cargo-fuzz target for the header reader of [nonos_backup](../README.md).

| Target | Property checked | CI list |
|---|---|---|
| [`header`](fuzz_targets/header.rs#L26 "fuzz_target!") | Any bytes as a backup file: the reader never panics, a header it takes is inside the bounds and writes back to the same bytes, and its file is exactly one header, its words and a tag. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

```sh
cd userland/nonos_backup/fuzz && cargo +nightly-2026-01-16 fuzz run header
```
