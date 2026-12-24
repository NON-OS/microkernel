# nonos_toolchain_bundle fuzz

cargo-fuzz targets for the `nonos-tc/1` bundle parser and the tools partition readers of [nonos_toolchain_bundle](../README.md) ([`Cargo.toml:21`](Cargo.toml#L21 "nonos_toolchain_bundle")). For `bundle` each input is a whole bundle file, body and chunk hashes; for `region_list` it is a records file, a partition length and a region list; for `starts` it is a release table of toolchain starts.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`bundle`](fuzz_targets/bundle.rs#L16 "Record::of") | Any bytes, as a bundle file: the parser never panics; a file it admits has a table that is sorted, finds each of its paths, and names only bytes inside the body, no two files over one byte, and every chunk passes against the hashes the root covers. | nightly ([list](../../../fuzz/targets.json)) |
| [`region_list`](fuzz_targets/region_list.rs#L34 "fuzz_target!(") | Any bytes, as the records file and region list of a tools partition: a records file [`parse_records`](../src/record_bytes.rs#L80 "pub fn parse_records") takes is written back byte for byte ([`region_list.rs:42`](fuzz_targets/region_list.rs#L42 "read, then written back")); a list [`parse_list`](../src/region.rs#L50 "pub fn parse_list") takes places each bundle on the boundary, past the list, inside the partition, after the one before and named once among the records ([`region_list.rs:21`](fuzz_targets/region_list.rs#L21 "fn placed_hold")); and the list [`lay_out`](../src/region_write.rs#L22 "pub fn lay_out") writes reads back as the bundles it placed ([`region_list.rs:47`](fuzz_targets/region_list.rs#L47 "laid out, read back")). | nightly ([list](../../../fuzz/targets.json)) |
| [`starts`](fuzz_targets/starts.rs#L17 "fuzz_target!(") | Any bytes, as a release table of toolchain starts: [`parse_starts`](../src/starts.rs#L33 "pub fn parse_starts") never panics, and a table it takes holds at most 64 rows in strictly rising order, each image on a page, not empty, at most 256 MiB and with an end that does not wrap, and [`write_starts`](../src/starts.rs#L74 "pub fn write_starts") writes it back byte for byte ([`starts.rs:26`](fuzz_targets/starts.rs#L26 "read, then written back")). | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/nonos_toolchain_bundle/fuzz
cargo +nightly-2026-01-16 fuzz run bundle    # or region_list, or starts
```
