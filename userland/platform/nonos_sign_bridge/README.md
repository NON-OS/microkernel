# nonos_sign_bridge

Drives the hybrid capsule signer for a manifest. It builds the argument vector with [`nonos_manifest`](../nonos_manifest/README.md) and runs the signer binary, so every package carries the Ed25519 and ML-DSA signature the signer makes ([`sign_manifest.rs:27`](src/sign_manifest.rs#L27 "build_sign_args")). It performs no cryptography itself. Its one user is [`nonos_capsule`](../nonos_capsule/README.md).

## What it holds

| File | Role |
|---|---|
| [`sign_manifest.rs`](src/sign_manifest.rs#L21 "sign_manifest") | arguments from the manifest, then the run |
| [`run.rs`](src/run.rs#L19 "run_signer") | launches the binary; a failed launch or a non-zero exit is an error |

## Run it

```sh
cargo test --manifest-path userland/platform/nonos_sign_bridge/Cargo.toml
```

Run on 2026-12-14: it builds and runs 0 tests; the crate has none.

## Limits

- It does not check what the signer wrote; [`nonos_install`](../nonos_install/README.md) verifies at install time.
- The signer is whichever binary the caller names (`capsule-sign` by default in [`signer.rs`](../nonos_capsule/src/env/signer.rs#L18 "capsule-sign")). See [signing and publisher keys](../../../docs/userland/signing-and-publisher-keys.md).
