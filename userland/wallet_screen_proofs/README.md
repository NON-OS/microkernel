# wallet_screen_proofs

The wallet drawn on the host through its own paint code. The `wallet` module of `capsule_wallet_nonos` is mounted whole ([`lib.rs:21`](src/lib.rs#L21 "wallet")); the kernel calls are answered by [its libc shim](libc_shim/README.md) and the `demo_screen_proofs` policy shim ([`Cargo.toml:33`](Cargo.toml#L33 "wallet_screen_proofs_libc")). The flake runs it on x86_64 Linux only, where its text rounds as recorded ([`checks.nix:32`](../../tools/nix/checks.nix#L32 "wallet")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L17 "wallet") | the mounted wallet |
| [`tests/screens/views.rs`](tests/screens/views.rs#L17 "first screen") | nine screens drawn at three scales and checked |
| [`tests/screens/purchase.rs`](tests/screens/purchase.rs#L17 "purchase") | a mainnet escrow purchase of 4 x 10^18 base units, built at each of its steps |
| [`tests/screens/golden.rs`](tests/screens/golden.rs#L17 "golden") | the comparison: at most one pixel in twenty thousand off by more than 8 in a channel |
| `tests/goldens/` | 27 frames: 9 screens at 1600x1000, 1920x1200 and 2560x1600 pixels |

The tolerance is ten times tighter than the one of `setup_screen_proofs`, because a changed word of the small wallet text moves only a few hundred pixels ([`golden.rs:20`](tests/screens/golden.rs#L20 "tolerance")).

## What it proves

| Property | Test |
|---|---|
| The first screen, and home, receive and send of an opened account, match their goldens | [`views.rs:72`](tests/screens/views.rs#L72 "wallet_01_welcome") |
| A purchase at its consent, its funding and its failure matches its goldens | [`views.rs:76`](tests/screens/views.rs#L76 "wallet_05_purchase_consent") |
| A delivered package, whole or with chunk 3 failing the meter, matches its goldens | [`views.rs:80`](tests/screens/views.rs#L80 "wallet_08_purchase_delivered") |

Each screen is drawn at 5, 6 and 8 quarters, the scales the shell picks for a 1080p, 1440p and 2160p panel, at the 1280x800 window the manifest asks for ([`views.rs:36`](tests/screens/views.rs#L36 "SCALES")). All 27 frames are one test, because the scale is one setting for the process ([`views.rs:68`](tests/screens/views.rs#L68 "One test")).

## Run it

```sh
cargo test --manifest-path userland/wallet_screen_proofs/Cargo.toml
```

Run on 2026-12-19 on x86_64 Linux: 1 passed, 0 failed, in 10.1 s. `WALLET_GOLDEN=update` refreshes the frames ([`golden.rs:29`](tests/screens/golden.rs#L29 "WALLET_GOLDEN")).

## Limits

- The frames prove layout and rendering of fixed states only. No chain, market or escrow is reached; the purchase is built in the test ([`purchase.rs:29`](tests/screens/purchase.rs#L29 "buy")).
- Hashing answers -1 from the shim; a frame never asks it.
- The goldens hold on x86_64 only. The `dev-chain` feature only names the cfg of the capsule ([`Cargo.toml:65`](Cargo.toml#L65 "dev-chain")).
