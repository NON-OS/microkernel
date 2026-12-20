# capsule_linux: Wayland and Qwen tiers

The Wayland server a guest window talks to, and how a shipped Qwen tier is installed; part of [capsule_linux](../README.md).

## Wayland

[`src/linux/wayland/`](../src/linux/wayland) is the server a guest window talks to. What it does, plainly:
- A window is shown whole and takes input everywhere, so a region (`region.rs`) and a
  surface opaque and input regions, transform and scale change nothing. They are still
  objects a client can name, destroy and reuse.
- The commit of Only a toplevel reaches the screen (`commit.rs`). Subsurfaces are kept as
  objects; their pixels are not composed onto the window yet.
- An XRGB8888 buffer is shown opaque (`opaque.rs`); only ARGB8888 and XRGB8888 are taken.
- A guest selection and primary selection are its own (`clip/`): offered to all its devices,
  read by its clients, never offered to another guest. Text alone goes to and from the user
  clipboard service, only within 5 s of a key or button the focused window got (`clip/desk.rs`).
  A drag is cancelled at once, and a cursor shape a guest asks for changes nothing: the
  cursor is the compositor.
- Decorations are always server-side (`decoration.rs`): the window manager frames a guest
  window like any other.
- zxdg_output_manager_v1 says the one screen logical place and size, as wl_output does.
  wp_viewporter makes viewports, but their source and destination change nothing: a buffer is
  shown at its own size (`route_output.rs`).
- xdg_activation_v1 issues tokens, done on commit, but activating changes nothing: a guest has
  one window and focus is that of the person. A single-pixel buffer is a real wl_buffer, but only
  pixels from shared memory are shown, so a commit of one shows nothing (`route_misc.rs`).
- A popup is dismissed as soon as it is asked for (`route_rest.rs`): the window of a guest is one
  surface, and a menu it opens is not shown. Moving, resizing and minimizing are the window
  those of manager, which the person drives, so a guest asking does nothing. The cursor is the
  compositor, so a cursor surface is taken and never shown, and touch is never sent
  (`route_seat.rs`). Every object a request makes is made, so a request naming an id the
  client never made, or one already gone, is its own mistake: it is answered with
  wl_display.error (invalid_object), which ends the client, and nothing more from it is
  served (`display_error.rs`).
- Keys are sent as the evdev keys of a US board, with the xkb modifier masks (`evdev.rs`,
  `xkb_mods.rs`); buttons as BTN_LEFT onward, the wheel as axis events (`pointer_codes.rs`).
  Other layouts need the scancode in the input event. No leave events are sent: the router
  sends input only while the window has focus.

## Installing a shipped Qwen tier

A name in the `qwen-` namespace is never looked up in a package index
(`install/family.rs`, `apps.rs::wanted`). A shipped tier installs its program from the store
(BLAKE3 equal to the pin of the market) and treats its model as a dependency
(`install/model_dep.rs`): a file the data volume holds under its pin is kept, one it lacks
is imported from the disk plan when the disk carries it, and otherwise the tier word
(`App::tier`) is handed to `tool.model-fetch` as `get <tier>` (`install/fetcher.rs`), its
output drained and never logged. The exit status of the fetcher (`capsule_model_fetch/src/exit.rs`,
included by `#[path]`) and then the import record of each file, which must be its pin, decide
the result: reasons 10 to 18 (no data volume, locked, no network, unknown tier, SHA-256
mismatch, download stopped, no room, another download running, file names too long for the
volume). A name in the namespace that is no shipped tier is reason 13. Proofs:
`userland/model_fetch_proofs`.
