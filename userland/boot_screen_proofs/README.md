# boot_screen_proofs

The loader screens on a host framebuffer, driven as the loader drives them. It
mounts by `#[path]` the drawing and the scenes of `nonos-bootloader`
(`display/tui`, `display/scenes.rs`), the GOP primitives and state, the live
ledger of the checks, the advice tables of a refusal, and the boot menu but for
the files that read the firmware (`input`, `run`, `watch`).

Two things are local. `src/screen.rs` points the GOP state at a host buffer
whose rows are longer than the picture, as GOP strides often are, and fails a
frame that writes past a row. `src/term.rs` keeps the lines that go to the
serial port in the loader.

`tests/screens` holds:

- a square on a row fills only once its check has passed, and a verdict comes
  only when no check is left;
- a check left out is told as not checked, and the total is then not called
  verified;
- a refused check keeps the time of its own work, and nothing passes after it;
- a second kernel starts from empty lines;
- a menu drawn over the last one is the menu drawn whole, at every mode;
- each entry draws a frame of its own, a tick of the countdown changes only the
  foot, and the keys move the selection as they should;
- every refusal draws its own words, with what happened and what to do as
  sentences;
- a quiet boot shows the mark without the rows, and a key changes only the
  hint;
- no byte string in the loader source carries an apostrophe s, and the release
  the screens name is the one in the repository `VERSION` file.

The loader boots once, so its ledger cannot go back to an empty one. A test that
fills it runs in a process of its own (`tests/screens/alone.rs`).

The PNG files under `tests/goldens` are the stills the films hold. Every state
at three sizes is held as a hash in `nonos-bootloader/boot_proofs`, with the
contrast and the place of the text. They are written by the test rig
(`tests/screens/png.rs`, `deflate.rs`) and read back through
`userland/inflate`, so the comparison needs no outside crate.

```sh
cargo test --release
BOOT_SHOTS=/some/dir cargo test --release     # also writes every frame as PNG
BOOT_GOLDEN=update cargo test --release golden # writes the goldens again
```
