# nonos_install

Verify-before-install for the host capsule store. A package enters the store only after the hybrid signer accepts its manifest against a publisher certificate and a trust policy, and after the BLAKE3 hash of its payload equals the hash the signed manifest carries ([`install.rs:32`](src/install.rs#L32 "verify")). Its one user is the [`nonos_capsule`](../nonos_capsule/README.md) command line ([`Cargo.toml`](../nonos_capsule/Cargo.toml#L35 "nonos-install")).

## What it holds

| File | Role |
|---|---|
| [`verify.rs`](src/verify.rs#L22 "verify-manifest") | runs `<signer> verify-manifest --manifest --cert --policy`; a non-zero exit refuses |
| [`verify_payload.rs`](src/verify_payload.rs#L27 "payload_hash") | decodes the manifest with `nonos_capsule_sign` and compares the payload hash |
| [`install.rs`](src/install.rs#L35 "package_dir") | both checks, then copies `payload.elf`, `manifest.nmf` and a `package.meta` into `<store>/<name>-<a.b.c>` |
| [`remove.rs`](src/remove.rs#L27 "remove_dir_all") | deletes that directory; an absent one is an error |

The signature check itself (certificate, policy, Ed25519 and ML-DSA) lives in the signer, not here ([`Cargo.toml:25`](Cargo.toml#L25 "nonos-sign")). A payload changed after signing is refused here with "package tampered" ([`verify_payload.rs:28`](src/verify_payload.rs#L28 "tampered")).

## Run it

```sh
cargo test --manifest-path userland/platform/nonos_install/Cargo.toml
```

Not run here on 2026-12-14: an offline build cannot resolve the `hex` crate that `nonos-sign` depends on. The crate has no tests of its own.

## Limits

- It trusts the exit status of whatever binary it is given as the signer ([`verify.rs:31`](src/verify.rs#L31 "success")).
- The `package.meta` it writes into the store has three lines, without the namespace ([`install.rs:39`](src/install.rs#L39 "meta")), so it is not the four-line form `nonos install` reads from a `dist/` directory ([`read_meta.rs:29`](../nonos_capsule/src/util/read_meta.rs#L29 "namespace")); the store copy is never read back by that function.
- Nothing in the image build uses it; see the [platform index](../README.md).
