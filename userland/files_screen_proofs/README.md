# files_screen_proofs

The Files window mounted on the host from its own source. Every module the capsule declares in [`fm/mod.rs`](../capsule_file_manager/src/fm/mod.rs#L17 "mod") is mounted public by `#[path]` ([`fm.rs:23`](src/fm_mount/fm.rs#L23 "part_a")), so a test can build the state a screen is painted from. The kernel calls of the window are answered by the `demo_screen_proofs` libc shim, and its policy reads by the policy shim of that crate ([`Cargo.toml:32`](Cargo.toml#L32 "demo_screen_proofs_libc_shim")).

## What it holds

| File | Role |
|---|---|
| [`src/fm_mount/fm.rs`](src/fm_mount/fm.rs#L17 "file manager") | the mount, in four parts that keep each file short |
| [`tests/screens/census.rs`](tests/screens/census.rs#L17 "every module") | the mount held to the modules the capsule declares |
| [`tests/columns.rs`](tests/columns.rs#L17 "list columns") | the list columns on every pane width |
| [`tests/opening.rs`](tests/opening.rs#L17 "every") | the window as it opens on each canvas |
| [`tests/large_text.rs`](tests/large_text.rs#L17 "every Text size") | The wordmark, Home, the sidebar, the list names, the info panel, the grid and the key help at every Text size on each canvas, and eleven frames at the largest, its own binary |
| [`tests/location.rs`](tests/location.rs#L17 "short name") | one list row, its location line |
| [`tests/screens/files.rs`](tests/screens/files.rs#L17 "Each state") | six screens drawn on three canvases and checked |
| [`tests/screens/states.rs`](tests/screens/states.rs#L18 "fixed tree") | the states, built from one fixed tree |
| `tests/goldens/` | 29 frames: 6 screens at 1478x643, 1778x783 and 2378x1063 pixels; and at the largest Text size Home, a list, the grid and each page of the key help, five frames at 1478x607 and six at 879x467 |

## What it proves

| Property | Test |
|---|---|
| The mount names each module of the file manager once, and no other | [`census.rs:34`](tests/screens/census.rs#L34 "the_mount_names") |
| The name column keeps 120 logical pixels while any meta column shows, and Type, Size and Modified give way in that order | [`columns.rs:30`](tests/columns.rs#L30 "the_name_column") |
| The window opens on a 1080p, 1440p and 2160p canvas with every list column shown | [`opening.rs:30`](tests/opening.rs#L30 "the_window_opens") |
| The location under a short name runs on to the end of the name column | [`location.rs:35`](tests/location.rs#L35 "the_location_runs") |
| Home, a list, a grid, a silent store, a new folder being named and the key help each match their golden | [`files.rs:71`](tests/screens/files.rs#L71 "the_files_window") |
| At every Text size on each canvas, Home stacks its date, category row, journal and storage row without one reaching the next, and gives up the greeting only above the usual size | [`large_text.rs:109`](tests/large_text.rs#L109 "home_stacks") |
| At every Text size on each canvas, beside each of the six screens, each sidebar row stands clear of the one above it, and each group label is as tall as the header it draws | [`large_text.rs:133`](tests/large_text.rs#L133 "side_stacks") |
| At every Text size on each canvas, the rail's wordmark is a whole word: the whole name where it fits and always at the usual size, else Files beside the mark | [`large_text.rs:152`](tests/large_text.rs#L152 "brand_whole") |
| At every Text size on each canvas, a list row says its name whole while Type, Size or Modified is left to give way to it; a name cut once all three have, the info panel says whole when the cursor is on its row | [`large_text.rs:163`](tests/large_text.rs#L163 "list_names_whole") |
| At every Text size on each canvas, the info panel beside a list stacks its title, location, rule and headings clear, on a file and on a folder, and each of a file's values fits beside its label or, under it, the panel | [`large_text.rs:194`](tests/large_text.rs#L194 "info_stacks") |
| At every Text size on each canvas, a grid card holds whole each root name it holds at the usual size, its width growing with the text over fewer columns | [`large_text.rs:223`](tests/large_text.rs#L223 "grid_holds") |
| At every Text size on each canvas, the key help says every key once and in order, what each does whole and inside its column, above the foot; at the usual size and below it is one page | [`large_text.rs:233`](tests/large_text.rs#L233 "help_says_every_key") |
| At the largest Text size, `?` opens the help on its first page, Space turns to each page and round to the first, any other key closes it, and it opens again on its first page | [`large_text.rs:267`](tests/large_text.rs#L267 "space_turns_the_help") |
| At the largest Text size on the 1080p and the 1024x768 canvas, Home, a list, the grid and each page of the key help match their goldens | [`large_text.rs:294`](tests/large_text.rs#L294 "files_at_every_text_size") |

## Run it

```sh
cargo test --manifest-path userland/files_screen_proofs/Cargo.toml
```

Each screen is drawn into the content area the runner gives the window on a 1920x1080, 2560x1440 and 3840x2160 canvas, at the scale it learns from that canvas ([`files.rs:49`](tests/screens/files.rs#L49 "fit_display")). `SETUP_GOLDEN=update` refreshes the frames, since the golden check is the one of `setup_screen_proofs`.

## Limits

- The window refresh is never run: its store calls go through the real libc of `app_skeleton`, which has no store to reach on the host.
- The frames prove layout and rendering of fixed states only. The folder sizes and place counts a sync would ask the store for are not asked, so the info panel and the home show none ([`files.rs:50`](tests/screens/files.rs#L50 "sync")).
- The goldens hold on x86_64 only ([`checks.nix:40`](../../tools/nix/checks.nix#L40 "files_screen_proofs")).
- The census reads `mod` lines only; a module the capsule mounts by `#[path]` inside another file is mounted with that file.
