# store_screen_proofs

The Agora window drawn on the host through its own paint code. The `store` module of `capsule_app_store` is mounted whole, with the five `capsule_model_fetch` files its main.rs mounts at the crate root ([`lib.rs:22`](src/lib.rs#L22 "store")); the build script is the one of the capsule ([`Cargo.toml:26`](Cargo.toml#L26 "build")). The kernel calls are answered by [its libc shim](libc_shim/README.md) and the `demo_screen_proofs` policy shim ([`Cargo.toml:34`](Cargo.toml#L34 "store_screen_proofs_libc")). The flake runs it on x86_64 Linux only, where its text rounds as recorded ([`checks.nix:32`](../../tools/nix/checks.nix#L32 "store")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L17 "Agora") | the mounted window |
| [`tests/screens/window.rs`](tests/screens/window.rs#L17 "catalogue") | four states drawn at three scales and checked |
| [`tests/screens/main.rs`](tests/screens/main.rs#L21 "deflate") | the deflate, PNG, shot and golden files of `boot_screen_proofs` and `setup_screen_proofs`, mounted as they are |
| `tests/goldens/` | 12 frames: 4 states at 1250x850, 1500x1020 and 2000x1360 pixels |

## What it proves

| Property | Test |
|---|---|
| A catalogue of three listings with a ready one selected matches its golden | [`window.rs:100`](tests/screens/window.rs#L100 "store_01_ready") |
| A community listing with two of its 11 gates refused matches its golden | [`window.rs:101`](tests/screens/window.rs#L101 "store_02_refused") |
| An empty catalogue matches its golden | [`window.rs:102`](tests/screens/window.rs#L102 "store_03_empty") |
| An installed listing with a four-star review being written matches its golden | [`window.rs:103`](tests/screens/window.rs#L103 "store_04_review") |

Each state is drawn at 5, 6 and 8 quarters, the scales the shell picks for a 1080p, 1440p and 2160p panel ([`window.rs:36`](tests/screens/window.rs#L36 "SCALES")). All twelve frames are one test, because the scale is one setting for the process ([`window.rs:96`](tests/screens/window.rs#L96 "One test")).

## Run it

```sh
cargo test --manifest-path userland/store_screen_proofs/Cargo.toml
```

Run on 2026-12-19 on x86_64 Linux: 1 passed, 0 failed, in 2.5 s. `SETUP_GOLDEN=update` refreshes the frames, since the golden check is the one of `setup_screen_proofs` ([`main.rs:18`](tests/screens/main.rs#L18 "SETUP_GOLDEN")).

## Limits

- The frames prove layout and rendering of fixed states only. No catalogue is fetched and no gate is checked; the listings are built in the test ([`window.rs:38`](tests/screens/window.rs#L38 "listing")).
- Launch, proof and enrol calls answer -1 from the shim; a frame never reaches them.
- The goldens hold on x86_64 only.
