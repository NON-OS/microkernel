# simplex_screen_proofs

The SimpleX window's paint mounted on the host from its own source. The model, the protocol and the transports of [`capsule_simplex_ui`](../capsule_simplex_ui) are mounted by `#[path]` under the names the capsule gives them, and each painting module of its `ui/mod.rs` is mounted public ([`src/ui_mount.rs`](src/ui_mount.rs)), so a test can build a model and paint it. The modules that call the kernel, the chat program or another window are not mounted. The kernel calls of the toolkit are answered by the `demo_screen_proofs` libc shim.

| File | Role |
|---|---|
| [`src/ui_mount.rs`](src/ui_mount.rs) | the mount of the window's paint and of where a press lands |
| [`tests/screens/census.rs`](tests/screens/census.rs) | the mount held to the modules the capsule declares |
| [`tests/screens/fit.rs`](tests/screens/fit.rs) | text cut and wrapped to a width, and the keys under the list laid on whole lines |
| [`tests/screens/field.rs`](tests/screens/field.rs) | an empty field's caret clear of its hint |
| [`tests/press.rs`](tests/press.rs) | the window walked with the pointer alone: rows, the compose line, the search hint and the keys under the list, its own binary since the screens change the display scale |
| [`tests/screens/simplex.rs`](tests/screens/simplex.rs) | eight screens drawn on a 720p and a 1080p canvas and checked |
| [`tests/screens/states.rs`](tests/screens/states.rs) | the models, built from the chat program's answers and events |
| `tests/goldens/` | 16 frames: a chat of 200 messages, a group of 50, a picture, a file waiting, a file failed, no route to the relays, the first start asking a name and the first start with no chat, at 958x536 and 1203x768 pixels |

Run with `cargo test --offline`; `SETUP_GOLDEN=update` writes the frames again. They are drawn on x86_64, where their text rounds as recorded.
