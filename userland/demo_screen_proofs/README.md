# demo_screen_proofs

The screens of the desktop, drawn on the host through the shipping code before any
boot. It mounts these whole by `#[path]`:
- About (`capsule_about/src/about`);
- the terminal (`capsule_terminal/src`);
- the desktop shell (`capsule_desktop_shell/src`): its menubar and desk, and
  the dock only in the `desktop-dock` lane (`Cargo.toml:93-95`), as no image
  builds the dock (`../capsule_desktop_shell/Capsule.mk:33-40`), painted by its own `paint_chrome` over a context its own `build_context`
  makes;
- the wallpaper capsule decode and cover-scale, over the first wallpaper of the catalog;
- the placement of the window manager (`cascade`, `clamp_to_display`).

`libc_shim` answers their kernel calls from one fixed machine: 9 processes,
a measured boot, 24 October 2026 10:00, no battery unless a test sets
one, the display mode and driver a test picks, and nothing else running. The libc files that make no
call (the procstat header, the worker handoff, the deadline) are mounted
unchanged. `policy_shim` stands in for an absent policy store. These frames
prove layout and rendering only, never the values shown. A scene of
`tests/screens/proofs_scenes.rs` gives the shim another boot for the Proofs
window: verified, without a TPM, a development kernel, refused, more programs
than fit, a name wider than its page, and silent. `route_shim` stands in for the route choice.

`tests/screens` runs on each mode the recording may use (1024x768, 1280x720,
1280x800, 1920x1080), under virtio-gpu and bga:
- it opens each app at the size app_skeleton `fit_rule` gives it, frames
  it as the runner does, and checks that the app paints nothing outside its
  content rectangle;
- it draws the Proofs of each scene, in a window and enlarged from 1280x720 to
  3840x2160, and holds eleven of the frames, two of them at 640x480, to the pictures in `tests/goldens`
  (`SETUP_GOLDEN=update` writes them again);
- it paints every About section, and the terminal as it opens and after
  `help`;
- it holds the terminal centred and roomy at 1920x1080, centred where the
  fit rule shrinks it, and its prompt under the last output
  (`terminal_geometry.rs`);
- it holds a key that changes only the input line to repainting that row,
  pixel for pixel what a whole repaint draws (`terminal_damage.rs`);
- it composes whole screens as the compositor stacks them (wallpaper, desk,
  window, chrome), checking the menubar, and in the `desktop-dock` lane the dock, are drawn and that no
  chrome pixel lands on the window.

The unit-test build of the lib is off: under `cfg(test)` the terminal files
compile their host-test variants instead of what ships.

```sh
cargo test --release --config profile.release.overflow-checks=true
DEMO_SHOTS=/some/dir cargo test --release     # also writes every frame as PNG
cargo clippy --release --lib --tests -- -D warnings
```

What a picture cannot show is the device: how the frame reaches the screen
through bga or virtio-gpu is proved in bga_proofs, virtio_gpu_proofs and
gfx_pool_proofs.
