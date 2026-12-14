# nonos_registry

The index of the host capsule store: one tab-separated line per installed package with name, version, target, namespace and the fingerprint of the publisher certificate ([`encode.rs:21`](src/encode.rs#L21 "format")). Every write sorts by name and then version, so one set of installs always yields the same file ([`save.rs:25`](src/save.rs#L25 "sort_by")). It is used by [`nonos_capsule`](../nonos_capsule/README.md).

## What it holds

| File | Role |
|---|---|
| [`entry.rs`](src/entry.rs#L18 "RegistryEntry") | the record |
| [`encode.rs`](src/encode.rs#L19 "encode"), [`decode.rs`](src/decode.rs#L19 "decode") | one line each way; a line without exactly five fields or a three-part version is dropped |
| [`load.rs`](src/load.rs#L23 "load") | reads the index; a missing file is an empty registry |
| [`save.rs`](src/save.rs#L23 "save") | sorts and writes the whole file |
| [`add.rs`](src/add.rs#L25 "retain") | replaces any entry of the same name and version |
| [`find.rs`](src/find.rs#L23 "find"), [`remove.rs`](src/remove.rs#L25 "retain") | first entry of a name; remove every entry of a name |

## Run it

```sh
cargo test --manifest-path userland/platform/nonos_registry/Cargo.toml
```

Run on 2026-12-14: it builds and runs 0 tests; the crate has none.

## Limits

- No lock: two writers at once can lose an entry.
- A malformed line is skipped without a warning ([`load.rs:28`](src/load.rs#L28 "filter_map")).
- `find` returns the first entry of a name, the lowest version after a sort, not the newest.
