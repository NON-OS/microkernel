# processes_screen_proofs

The process manager drawn on the host through its own paint code. The `pm` module of `capsule_process_manager` is mounted whole at the crate root, where its files name it ([`lib.rs:23`](src/lib.rs#L23 "pm")). Its kernel calls are answered by [a libc shim](libc_shim/src/lib.rs#L18 "demo shim") over the `demo_screen_proofs` one, whose process table a test can take a pid out of, as the kernel table reads once that process has ended ([`gone.rs:45`](libc_shim/src/gone.rs#L45 "drop_from")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L17 "mounted whole") | the mounted window |
| [`libc_shim/src/gone.rs`](libc_shim/src/gone.rs#L17 "One pid") | one pid taken out of the shim table |
| [`tests/frames.rs`](tests/frames.rs#L17 "every frame") | the window against the table, frame by frame |

## What it proves

| Property | Test |
|---|---|
| Two frames of one table are the same, and a process that ends is gone from the next frame, with no tick between them | [`frames.rs:39`](tests/frames.rs#L39 "a_process_that_ends") |

The window holds its rows to the table before each paint ([`app.rs:46`](../capsule_process_manager/src/pm/app.rs#L46 "sync_rows")), and rebuilds them when a pid has started or ended ([`sync.rs:50`](../capsule_process_manager/src/pm/state/sync.rs#L50 "refresh")).

## Run it

```sh
cargo test --manifest-path userland/processes_screen_proofs/Cargo.toml
```

## Limits

- The shim can end a process but not start one; the started case takes the same path in `sync.rs`.
- The test compares frames, not the rows drawn: it proves the frame changes when the table does, not what each row says.
- The City reads the same table once a second (`capsule_city/src/city/app.rs`), so the two can still differ for up to a second; this crate covers the process manager only.
