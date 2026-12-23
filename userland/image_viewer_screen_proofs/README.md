# image_viewer_screen_proofs

The image viewer mounted on the host from its own source. Every module the capsule declares in [`viewer/mod.rs`](../capsule_image_viewer/src/viewer/mod.rs#L1 "mod") is mounted public by `#[path]` ([`viewer_mount.rs:21`](src/viewer_mount.rs#L21 "path")), so a test can build the state a screen is painted from. The kernel calls of the viewer are answered by the `demo_screen_proofs` libc shim ([`Cargo.toml:32`](Cargo.toml#L32 "demo_screen_proofs_libc_shim")), where no surface is served, so an attach is refused.

## What it holds

| File | Role |
|---|---|
| [`src/viewer_mount.rs`](src/viewer_mount.rs#L17 "viewer modules") | the mount, one `#[path]` per module |
| [`tests/screens/census.rs`](tests/screens/census.rs#L17 "every module") | the mount held to the modules the capsule declares |

## What it proves

| Property | Test |
|---|---|
| The mount names each module of the viewer once, and no other | [`census.rs:38`](tests/screens/census.rs#L38 "the_mount_names") |

## Run it

```sh
cargo test --manifest-path userland/image_viewer_screen_proofs/Cargo.toml
```

## Limits

- Nothing is decoded: the codec service and the surface the decoder attaches are not on the host, so a screen's picture is set on the state by the test.
- The census reads `mod` lines only; a module the capsule mounts inside another file, as the gallery's, is mounted with that file.
