# processes_screen_proofs

The process manager drawn on the host through its own paint code. The `pm` module of `capsule_process_manager` is mounted whole at the crate root, where its files name it ([`lib.rs:23`](src/lib.rs#L23 "pm")). Its kernel calls are answered by [a libc shim](libc_shim/src/lib.rs#L18 "demo shim") over the `demo_screen_proofs` one, whose process table a test can take a pid out of, as the kernel table reads once that process has ended ([`userland/processes_screen_proofs/libc_shim/src/gone.rs:59`](libc_shim/src/gone.rs#L59 "drop_from")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L17 "mounted whole") | the mounted window |
| [`libc_shim/src/gone.rs`](libc_shim/src/gone.rs#L17 "One pid") | one pid taken out of the shim table |
| [`tests/frames.rs`](tests/frames.rs#L17 "every frame") | the window against the table, frame by frame |
| [`tests/rows.rs`](tests/rows.rs#L17 "rows the process manager") | the rows against the table, pid for pid |
| [`tests/screens/window.rs`](tests/screens/window.rs#L17 "Each screen") | six screens and the key help drawn on three canvases and checked |
| `tests/goldens/` | 21 frames: 7 states at 1528x827, 1838x1113 and 2458x1503 pixels |

## What it proves

| Property | Test |
|---|---|
| Two frames of one table are the same, and a process that ends is gone from the next frame, with no tick between them | [`userland/processes_screen_proofs/tests/frames.rs:41`](tests/frames.rs#L41 "a_process_that_ends") |
| The rows held for each frame are the pids the kernel table lists: at the first frame, after a process ends, after one starts, after one ends as another starts; a table the kernel will not give holds none | [`rows.rs:55`](tests/rows.rs#L55 "the_rows_are_the_table") |
| Overview, Processes, CPU, Memory, Authority and Security, each reached with its number key, and the key help, match their goldens | [`window.rs:71`](tests/screens/window.rs#L71 "the_process_manager") |

The window holds its rows to the table before each paint ([`app.rs:46`](../capsule_process_manager/src/pm/app.rs#L46 "sync_rows")), and rebuilds them when a pid has started or ended ([`sync.rs:49`](../capsule_process_manager/src/pm/state/sync.rs#L49 "refresh")).

## Run it

```sh
cargo test --manifest-path userland/processes_screen_proofs/Cargo.toml
```

Each state is drawn into the content area the runner gives the window on a 1920x1080, 2560x1440 and 3840x2160 canvas, at the scale it learns from that canvas ([`window.rs:51`](tests/screens/window.rs#L51 "fit_display")). `SETUP_GOLDEN=update` refreshes the frames, since the golden check is the one of `setup_screen_proofs`.

## Limits

- The frames prove layout and rendering of the fixed demo machine only: 9 processes, no rates, since a window open for one sample has none to show.
- The goldens hold on x86_64 only ([`checks.nix:40`](../../tools/nix/checks.nix#L40 "processes_screen_proofs")).

- `rows.rs` holds which processes are listed, not what each row says of them (name, rates, authority).
- The City reads the same table once a second (`capsule_city/src/city/app.rs`), so the two can still differ for up to a second; this crate covers the process manager only.
