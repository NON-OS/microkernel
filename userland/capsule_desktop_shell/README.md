# capsule_desktop_shell

## Role

`capsule_desktop_shell` is the userland desktop chrome capsule. It owns
two full-screen surfaces: the desk at `z` 1, under every application
window (which the compositor stacks at `z` 2), with the desktop icons;
and the chrome at `z` 3 000 000, over every window, with the menu bar,
the tray, menus, toasts and dialogs, and in a build with the dock the dock
and the Launchpad. The
layering, input grabs and work area are described in
[0.9.2-notes.md](../../docs/using/desktop.md).
The dock and the Launchpad are the Cargo feature `desktop-dock`, off in every
image ([`Capsule.mk:33-40`](Capsule.mk#L33-L40 "desktop-dock")). Off, the shell draws neither,
registers no window with the wm, sets no band at the foot of the screen,
answers `OP_SPOTLIGHT_OPEN` as an op it does not serve, and runs no dock sync
or dock timers; the menu bar keeps its menus, status and clock, without the
Launchpad magnifier and menu rows; the Terminal opens once at login and the
brand brings it forward ([`src/server/terminal_reach.rs:25`](src/server/terminal_reach.rs#L25 "at_login")). On, the shell registers the dock popup
window and tells the wm the band of the dock (`OP_BOTTOM_BAND_SET`), which new
windows are placed and sized clear of.
It consumes the compositor, wm and input router services and coordinates
with the wallpaper and market capsules. No graphics hardware is touched directly. The page is
[Applications, window manager and desktop shell](../../docs/userland/writing-an-app.md).

```text
desktop_shell (this capsule)
    |
    | desk surface (z = 1) and chrome surface (z = 3 000 000), full-screen
    v
compositor --> driver.virtio_gpu0 --> display
    ^
    |
wm / wallpaper / market (peer IPC)
```

## Parts

- [The microkernel contract and the interface contract](docs/contract.md)
- [The lock screen, kept release roots and the trust prompt](docs/lock_and_trust.md)
- [Authority, privacy, the runtime lifecycle, failures and the implemented surface](docs/runtime.md)
- [The wire, state, chrome text, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

- The Launchpad search (`desktop-dock` only) covers apps, tools and installed programs, not
  files or the content of other capsules.
- No tray icons beyond text label (deferred until toolkit images).
- No notification persistence across restart.
- Two global chords, reserved by the input router: Ctrl+Alt+Esc brings
  Process Manager forward, and Ctrl+Alt+Delete, the secure attention chord,
  opens the prompt of the system (Hide screen, or go back) and shows a hidden
  screen again (`state/attention.rs`, `server/handlers/attention.rs`).
  Hiding is not a lock: there are no accounts yet, so anyone at the
  keyboard can show the screen with the chord.
- The trusted path (`server/trusted_band.rs`): while a permission prompt,
  the system prompt or the hidden screen is up, the chrome is placed in
  the compositor trusted band (z 0x4000_0000) and taken from its own; no
  window can cover it, no screenshot holds it, and the router gives the
  shell every key and click. Input frames are believed from the input
  router the registry names, by its pid; only the router of the image can
  hold that name (the publisher gate, L52), so a restarted router is
  believed at once (`state/input_source_rule.rs`, `server/input_source.rs`).
