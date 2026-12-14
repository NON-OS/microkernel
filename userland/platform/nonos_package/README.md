# nonos_package

The on-disk shape of an installable capsule on the host: a name, a three-part version, a target, and the paths of the payload ELF and the signed manifest ([`model.rs:20`](src/model.rs#L20 "Package")). It adds no trust of its own; the signature artifacts travel intact. It is used by [`nonos_install`](../nonos_install/README.md) and [`nonos_capsule`](../nonos_capsule/README.md).

## What it holds

| File | Role |
|---|---|
| [`model.rs`](src/model.rs#L20 "Package") | the `Package` record |
| [`dir.rs`](src/dir.rs#L19 "package_dir") | the store directory of a package, `<store>/<name>-<a>.<b>.<c>` |

## Run it

```sh
cargo test --manifest-path userland/platform/nonos_package/Cargo.toml
```

Run on 2026-12-14: it builds and runs 0 tests; the crate has none.

## Limits

- It neither reads nor checks files; the paths may name anything.
- Two packages of one name and version share a directory ([`dir.rs:20`](src/dir.rs#L20 "join")).
