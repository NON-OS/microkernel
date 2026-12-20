# files_screen_proofs

The Files window mounted on the host from its own source. Every module the capsule declares in [`fm/mod.rs`](../capsule_file_manager/src/fm/mod.rs#L17 "mod") is mounted public by `#[path]` ([`fm.rs:23`](src/fm_mount/fm.rs#L23 "part_a")), so a test can build the state a screen is painted from. The kernel calls of the window are answered by the `demo_screen_proofs` libc shim, and its policy reads by the policy shim of that crate ([`Cargo.toml:32`](Cargo.toml#L32 "demo_screen_proofs_libc_shim")).

## What it holds

| File | Role |
|---|---|
| [`src/fm_mount/fm.rs`](src/fm_mount/fm.rs#L17 "file manager") | the mount, in four parts that keep each file short |
| [`tests/screens/census.rs`](tests/screens/census.rs#L17 "every module") | the mount held to the modules the capsule declares |
| [`tests/columns.rs`](tests/columns.rs#L17 "list columns") | the list columns on every pane width |
| [`tests/opening.rs`](tests/opening.rs#L17 "every") | the window as it opens on each canvas |
| [`tests/location.rs`](tests/location.rs#L17 "short name") | one list row, its location line |
| [`tests/screens/files.rs`](tests/screens/files.rs#L17 "Each state") | six screens drawn on three canvases and checked |
| [`tests/screens/states.rs`](tests/screens/states.rs#L18 "fixed tree") | the states, built from one fixed tree |
| `tests/goldens/` | 18 frames: 6 screens at 1478x643, 1778x783 and 2378x1063 pixels |

## What it proves

| Property | Test |
|---|---|
| The mount names each module of the file manager once, and no other | [`census.rs:34`](tests/screens/census.rs#L34 "the_mount_names") |
| The name column keeps 120 logical pixels while any meta column shows, and Type, Size and Modified give way in that order | [`columns.rs:30`](tests/columns.rs#L30 "the_name_column") |
| The window opens on a 1080p, 1440p and 2160p canvas with every list column shown | [`opening.rs:30`](tests/opening.rs#L30 "the_window_opens") |
| The location under a short name runs on to the end of the name column | [`location.rs:35`](tests/location.rs#L35 "the_location_runs") |
| Home, a list, a grid, a silent store, a new folder being named and the key help each match their golden | [`files.rs:68`](tests/screens/files.rs#L68 "the_files_window") |

## Run it

```sh
cargo test --manifest-path userland/files_screen_proofs/Cargo.toml
```

Each screen is drawn into the content area the runner gives the window on a 1920x1080, 2560x1440 and 3840x2160 canvas, at the scale it learns from that canvas ([`files.rs:46`](tests/screens/files.rs#L46 "fit_display")). `SETUP_GOLDEN=update` refreshes the frames, since the golden check is the one of `setup_screen_proofs`.

## Limits

- The window refresh is never run: its store calls go through the real libc of `app_skeleton`, which has no store to reach on the host.
- The frames prove layout and rendering of fixed states only. The folder sizes and place counts a sync would ask the store for are not asked, so the info panel and the home show none ([`files.rs:47`](tests/screens/files.rs#L47 "sync")).
- The goldens hold on x86_64 only ([`checks.nix:39`](../../tools/nix/checks.nix#L39 "files_screen_proofs")).
- The census reads `mod` lines only; a module the capsule mounts by `#[path]` inside another file is mounted with that file.
