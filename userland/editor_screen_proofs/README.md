# editor_screen_proofs

The text editor mounted on the host from its own source. Every module the capsule declares in [`editor/mod.rs`](../capsule_text_editor/src/editor/mod.rs#L17 "mod") is mounted public by `#[path]` ([`part_a.rs:20`](src/editor_mount/part_a.rs#L20 "path")), and the document model whole ([`lib.rs:25`](src/lib.rs#L25 "doc")), so a test can build the state a screen is painted from. The kernel calls of the editor are answered by the `demo_screen_proofs` libc shim ([`Cargo.toml:32`](Cargo.toml#L32 "demo_screen_proofs_libc_shim")).

## What it holds

| File | Role |
|---|---|
| [`src/editor_mount/editor.rs`](src/editor_mount/editor.rs#L21 "part_a") | the mount, in three parts that keep each file short |
| [`tests/screens/words.rs`](tests/screens/words.rs#L17 "one match") | the words a screen says, held to how a person says them |
| [`tests/screens/census.rs`](tests/screens/census.rs#L17 "every module") | the mount held to the modules the capsule declares |

## What it proves

| Property | Test |
|---|---|
| The find bar counts one match, and many matches | [`words.rs:23`](tests/screens/words.rs#L23 "the_find_count") |
| The mount names each module of the editor once, and no other | [`census.rs:38`](tests/screens/census.rs#L38 "the_mount_names") |

## Run it

```sh
cargo test --manifest-path userland/editor_screen_proofs/Cargo.toml
```

## Limits

- No file is opened or saved: the file store is not on the host, so a screen's document is set on the state by the test.
- The census reads `mod` lines only; a module the capsule mounts inside another file is mounted with that file.
