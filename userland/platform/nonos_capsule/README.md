# nonos_capsule

The host command line that turns a Rust crate into a signed capsule package and keeps a local store of installed packages. It builds two binaries from one library, `nonos-capsule` and `nonos`, that share one dispatcher ([`Cargo.toml:24`](Cargo.toml#L24 "nonos-capsule"), [`dispatch.rs:19`](src/dispatch.rs#L19 "run")). It performs no cryptography: signing and verification go to the hybrid signer `capsule-sign`, and the kernel stays the only place a capability is enforced. No other crate in the tree depends on it; see the [platform index](../README.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    project["Nonos.toml and crate"] -->|build| elf["payload ELF"]
    elf -->|sign via capsule-sign| pkg["dist: manifest.nmf, payload.elf, package.meta"]
    pkg -->|install verifies| store["store and registry.index"]
    pkg -->|signature or hash fails| refusal["refused"]
    store -->|run verifies again| ready["spawn-ready report"]
    class project,elf ring3
    class pkg,store trusted
    class ready ring3
    class refusal refused
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## What it holds

| File | Role |
|---|---|
| [`dispatch.rs`](src/dispatch.rs#L22 "command") | maps the first argument to a command; anything else is an error |
| [`cmd/new.rs`](src/cmd/new.rs#L23 "run") | writes `Cargo.toml`, `main.rs`, `Nonos.toml` and `rust-toolchain.toml` from [`templates.rs`](src/templates.rs#L50 "NONOS_TOML") |
| [`cmd/build.rs`](src/cmd/build.rs#L33 "build-std") | runs `cargo build --release -Zbuild-std=core,alloc` for the manifest target |
| [`cmd/manifest.rs`](src/cmd/manifest.rs#L26 "cap_mask") | prints the manifest with its capability masks resolved |
| [`cmd/sign.rs`](src/cmd/sign.rs#L43 "sign_manifest") | signs the built ELF into `dist/` and writes `package.meta` |
| [`cmd/install.rs`](src/cmd/install.rs#L39 "install") | verifies and copies a package into the store, then adds a registry entry |
| [`cmd/run.rs`](src/cmd/run.rs#L34 "verify") | re-verifies an installed package; it does not spawn it |
| [`cmd/inspect.rs`](src/cmd/inspect.rs#L24 "find"), [`cmd/remove.rs`](src/cmd/remove.rs#L25 "remove_pkg") | show or delete an installed package |
| [`env/`](src/env/store.rs#L19 "store_dir") | the signer binary and store paths, from the environment |
| [`util/`](src/util/fingerprint.rs#L21 "blake3") | flag parsing, `package.meta` reading, a 16 hex digit BLAKE3 fingerprint of the publisher cert |

## How it works

`run` checks the manifest signature with the signer and then the payload hash against the signed manifest, and stops there: it prints that spawn is the job of the kernel verified-spawn path ([`run.rs:38`](src/cmd/run.rs#L38 "spawn")). `sign` refuses when the payload has not been built ([`sign.rs:30`](src/cmd/sign.rs#L30 "exists")).

## Interfaces

| Variable | Default | Read by |
|---|---|---|
| `NONOS_SIGNER` | `capsule-sign` | [`signer.rs:18`](src/env/signer.rs#L18 "NONOS_SIGNER") |
| `NONOS_STORE` | `$HOME/.nonos/store` | [`store.rs:20`](src/env/store.rs#L20 "NONOS_STORE") |
| `NONOS_TARGET_JSON` | `<target>.json` | [`build.rs:26`](src/cmd/build.rs#L26 "NONOS_TARGET_JSON") |
| `NONOS_RUSTC` | unset | [`build.rs:35`](src/cmd/build.rs#L35 "NONOS_RUSTC") |
| `NONOS_SDK_PATH` | `../sdk/nonos_sdk` | [`new.rs:25`](src/cmd/new.rs#L25 "NONOS_SDK_PATH") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/nonos-target cargo test --manifest-path userland/platform/nonos_capsule/Cargo.toml
```

Not run here on 2026-12-14: an offline build cannot resolve the `hex` crate that `nonos-sign` needs. The crate has no tests of its own.

## Limits

- Nothing in `mk/`, `tools/nix` or CI builds these crates; a capsule that ships is built and signed through its `Capsule.mk` ([platform index](../README.md), [writing an app](../../../docs/userland/writing-an-app.md)).
- The scaffolded `main.rs` calls `sdk_main!(app)` with no capability groups ([`templates.rs:47`](src/templates.rs#L47 "sdk_main")), while `Nonos.toml` lists graphics capabilities ([`templates.rs:55`](src/templates.rs#L55 "required_caps")); the two are not checked against each other.
- The store is a host directory, not the package store on a NONOS disk.
