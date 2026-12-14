# boot_screen_proofs

The loader screens, drawn on the host through the loader paint code before
any boot. It mounts by `#[path]` the display stack of `nonos-bootloader`
(`display/fx`, `display/ink`, the GOP drawing primitives and state, the text
and version helpers), the boot menu but for its three firmware files (input,
intro, run), the quiet boot screen and its start rule, and the refusal card with every advice table. Only the
framebuffer is local: `src/screen.rs` points the GOP state at a host buffer
whose rows are longer than the picture, as GOP strides often are, and fails
a frame that writes past a row.

`tests/screens` draws at 800x600, 1024x768, 1280x720, 1920x1080, 2560x1440
and 3840x2160, and holds:
- the menu above its footer clear of every edge, on a full platform and on
  a bare one, for every line selected on the small screens;
- the platform facts never touching: the second column moves right of the
  widest first column value, and every fact takes its own row when the two
  cannot share one;
- a description of two lines and a spec folded after a middle dot, never
  drawn over each other;
- the unmet requirements line ending inside the column, the names that do
  not fit counted as +N MORE;
- each line selected drawing a different frame, Down and Up walking every
  line and wrapping, and a countdown tick changing only the footer;
- every refusal the advice tables name, and one they do not, fitting every
  mode, each with what happened and what to do as sentences;
- the same frame drawn twice being the same, pixel for pixel;
- the goldens: the menu at 1024x768, 1920x1080 and 3840x2160, on a bare
  platform at 1920x1080, and the refusal card at 1920x1080 and 3840x2160,
  checked in under `tests/goldens` and matched with up to 8 per channel, or
  more on at most 1 pixel in 2000;
- the quiet boot: only an installed machine after a clean boot starts
  quietly; the quiet screen fits every mode, its bar grows with the steps
  done and reddens on a failure, a key changes only the hint line, and its
  goldens at 1920x1080 and 3840x2160;
- no byte string in the loader source carrying an apostrophe s, and the
  release the screens name being the one in the repository VERSION file.

The goldens are PNG written by the test rig itself (`tests/screens/png.rs`,
DEFLATE with fixed codes in `deflate.rs`) and read back through
`userland/inflate`, so the comparison needs no outside crate.

```sh
cargo test --release
BOOT_SHOTS=/some/dir cargo test --release     # also writes every frame as PNG
BOOT_GOLDEN=update cargo test --release golden # writes the goldens again
```

How the frame reaches a real screen (the mode choice, EDID and the latched
framebuffer) is proved in `nonos-bootloader/boot_proofs`.
