# files_screen_proofs

The Files window mounted on the host from its own source. Every module the capsule declares in [`fm/mod.rs`](../capsule_file_manager/src/fm/mod.rs#L17 "mod") is mounted public by `#[path]` ([`fm.rs:23`](src/fm_mount/fm.rs#L23 "part_a")), so a test can build the state a screen is painted from. The kernel calls of the window are answered by the `demo_screen_proofs` libc shim, and its policy reads by the policy shim of that crate ([`Cargo.toml:32`](Cargo.toml#L32 "demo_screen_proofs_libc_shim")).

## What it holds

| File | Role |
|---|---|
| [`src/fm_mount/fm.rs`](src/fm_mount/fm.rs#L17 "file manager") | the mount, in four parts that keep each file short |
| [`tests/screens/census.rs`](tests/screens/census.rs#L17 "every module") | the mount held to the modules the capsule declares |
| [`tests/screens/columns.rs`](tests/screens/columns.rs#L17 "list columns") | the list columns on every pane width |
| [`tests/opening.rs`](tests/opening.rs#L17 "every") | the window as it opens on each canvas |

## What it proves

| Property | Test |
|---|---|
| The mount names each module of the file manager once, and no other | [`census.rs:34`](tests/screens/census.rs#L34 "the_mount_names") |
| The name column keeps 120 logical pixels while any meta column shows, and Type, Size and Modified give way in that order | [`columns.rs:29`](tests/screens/columns.rs#L29 "the_name_column") |
| The window opens on a 1080p, 1440p and 2160p canvas with every list column shown | [`opening.rs:30`](tests/opening.rs#L30 "the_window_opens") |

## Run it

```sh
cargo test --manifest-path userland/files_screen_proofs/Cargo.toml
```

## Limits

- The window refresh is never run: its store calls go through the real libc of `app_skeleton`, which has no store to reach on the host.
- The census reads `mod` lines only; a module the capsule mounts by `#[path]` inside another file is mounted with that file.
