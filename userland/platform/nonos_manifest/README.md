# nonos_manifest

The host model of a capsule project manifest, `Nonos.toml`: name, namespace, version, target, publisher certificate, required and optional capabilities by name, IPC endpoints and signing seed paths ([`model.rs:20`](src/model.rs#L20 "Manifest")). It resolves capability names to the bit layout of the kernel and builds the exact argument vector the hybrid signer takes. An unknown key or capability name is an error, so nothing is granted by default ([`mask.rs:24`](src/caps/mask.rs#L24 "unknown capability")). It is used by [`nonos_sign_bridge`](../nonos_sign_bridge/README.md) and [`nonos_capsule`](../nonos_capsule/README.md).

## What it holds

| File | Role |
|---|---|
| [`parse/document.rs`](src/parse/document.rs#L23 "parse_document") | a line parser for the subset of TOML the manifest uses; `#` starts a comment, `[[endpoint]]` opens an endpoint |
| [`parse/strings.rs`](src/parse/strings.rs#L17 "unquote"), [`parse/array.rs`](src/parse/array.rs#L19 "parse_str_array"), [`parse/version.rs`](src/parse/version.rs#L17 "parse_version") | quoted strings, string arrays, and a version of exactly three numbers |
| [`parse/endpoint.rs`](src/parse/endpoint.rs#L19 "finish_endpoint") | an endpoint is `service` or `reply` and must have a name |
| [`caps/bit.rs`](src/caps/bit.rs#L17 "cap_bit") | capability name to bit, `CoreExec` (bit 0) through `Enrol` (bit 51) |
| [`caps/mask.rs`](src/caps/mask.rs#L19 "cap_mask") | ORs a list of names into a mask |
| [`sign_args.rs`](src/sign_args.rs#L21 "build_sign_args") | `sign-manifest --cert --namespace --version --target --elf --required-caps --optional-caps`, then `--endpoint`, `--pub-seed`, `--out` |

The bit table matches the kernel enum: `Enrol` is `1 << 51` in both ([`bit.rs:75`](src/caps/bit.rs#L75 "Enrol"), [`defs.rs:101`](../../../src/capabilities/types/defs.rs#L101 "Enrol")). A comment in the table records that names from `SpawnBroker` on were once missing and had to be given as a raw mask ([`bit.rs:44`](src/caps/bit.rs#L44 "rejected")).

## Run it

```sh
cargo test --manifest-path userland/platform/nonos_manifest/Cargo.toml
```

Run on 2026-12-14: it builds and runs 0 tests; the crate has none.

## Limits

- The bit table is a copy, not generated from the kernel enum; a capability added to the kernel needs a line here too.
- The parser is not a TOML parser: no tables other than `[[endpoint]]`, no multi-line values, no escapes in strings.
- See [manifests and capabilities](../../../docs/userland/manifests-and-capabilities.md) for the signed binary manifest this feeds.
