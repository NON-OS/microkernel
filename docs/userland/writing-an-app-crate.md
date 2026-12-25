# Writing an app: the crate and the App trait

Steps 1 and 2: the crate of the app, and the App trait with its window and events; part of [Writing an app](writing-an-app.md).

## 1. The crate

Put the crate directly under `userland/`, named `capsule_<name>` like the others. The build runs `cargo` in the crate directory with `--target ../x86_64-nonos-user.json`, so the crate must sit one level down ([`nonos-mk/capsule.mk:231-243`](../../nonos-mk/capsule.mk#L231-L243 "USERLAND_LIBC"), `USERLAND_LIBC`).

The hello `Cargo.toml` names one binary, `hello`, and three dependencies, `nonos_libc`, `nonos_app_skeleton` and `nonos_toolkit` for its widgets and colours, and builds its release with `panic = "abort"` ([`userland/capsule_hello/Cargo.toml:22-34`](../../userland/capsule_hello/Cargo.toml#L22-L34 "nonos_toolkit"), `nonos_toolkit`). Its whole program is one call:

```rust
#![no_std]
#![no_main]

extern crate alloc;

mod hello;

use nonos_app_skeleton::run;

#[no_mangle]
pub unsafe extern "C" fn _start() -> ! {
    run(hello::Hello::new)
}
```

`_start` hands `run` a function that builds the app ([`userland/capsule_hello/src/main.rs:29-31`](../../userland/capsule_hello/src/main.rs#L29-L31 "_start"), `_start`). `run` exists only with the `runtime` feature of the skeleton, which is on by default; a `std` capsule turns it off and drives `run_loop` itself ([`userland/app_skeleton/Cargo.toml:17-22`](../../userland/app_skeleton/Cargo.toml#L17-L22 "run_loop"), `runtime`).

Two files go with the crate:

- A committed `Cargo.lock`. The flake builds each capsule from its own directory against its own lock ([`tools/nix/capsules.nix:98-103`](../../tools/nix/capsules.nix#L98-L103 "lockFiles"), `lockFiles`), with `cargo build --frozen` ([`tools/nix/capsules.nix:98-100`](../../tools/nix/capsules.nix#L98-L100 "lockFiles"), `userTarget`).
- A `README.md`. The static checks fail on any `userland/capsule_*` directory without one ([`nonos-ci/run-static-checks.sh:4939-4958`](../../nonos-ci/run-static-checks.sh#L4939-L4958 "missing_readmes"), `missing_readmes`).

## 2. The App trait

The skeleton exports the trait and its types from the crate root ([`userland/app_skeleton/src/lib.rs:34`](../../userland/app_skeleton/src/lib.rs#L34 "AppManifest"), `AppManifest`). An app implements three methods, `manifest`, `on_event` and `paint` ([`userland/app_skeleton/src/app/behavior.rs:25-28`](../../userland/app_skeleton/src/app/behavior.rs#L25-L28 "paint"), `App`). Everything else has a default. `on_tick` is called every `tick_interval_ms`, 1000 by default, and returns true when the window needs a repaint ([`userland/app_skeleton/src/app/behavior.rs:31-37`](../../userland/app_skeleton/src/app/behavior.rs#L31-L37 "tick_interval_ms"), `tick_interval_ms`). `busy`, `take_damage`, `wants_full_screen` and `close_requested` cover background work, partial repaints, full screen and a close that would lose work, and `titlebar_accessory_w` with its two companions puts a widget of the own of the app in the title bar. hello implements the three and nothing else:

```rust
impl App for Hello {
    fn manifest(&self) -> AppManifest {
        manifest()
    }
    fn on_event(&mut self, event: InputEvent) -> EventOutcome {
        on_event(event)
    }
    fn paint(&mut self, fb: &mut PaintBuffer) {
        paint(fb);
    }
}
```

The skeleton also exports clipboard calls from its root ([`userland/app_skeleton/src/lib.rs:36`](../../userland/app_skeleton/src/lib.rs#L36 "clipboard_copy"), `clipboard_copy`), and its `clients` module talks to the desktop services, `vfs` for files among them.

### The window

`AppManifest` describes the window, not the signed [manifest](../overview/glossary-linux-personality.md#manifest): a title, a 32-bit window id, a kind, an origin, a size and an input mask ([`userland/app_skeleton/src/app/manifest.rs:20-29`](../../userland/app_skeleton/src/app/manifest.rs#L20-L29 "AppManifest"), `AppManifest`). The kind is `Normal`, `Dialog`, `Tooltip` or `Popup` ([`userland/app_skeleton/src/app/window_kind.rs:23-24`](../../userland/app_skeleton/src/app/window_kind.rs#L23-L24 "Popup"), `WindowKind`). The window id of hello is the four bytes of `HELO`:

```rust
AppManifest {
    title: b"Hello NONOS",
    window_id: WINDOW_ID,
    kind: WindowKind::Normal,
    initial_x: 360,
    initial_y: 240,
    width: 360,
    height: 220,
    input_kind_mask: INPUT_KEY_DOWN_BIT,
}
```

The size is the whole window, frame included, as drawn at one to one. For a `Normal` window on a display drawn at a larger scale, the skeleton grows the window by what the frame takes beyond that, so the content area stays the same. It then caps the window at `WINDOW_FRACTION`, 88 percent of the display width and of the height between the menu bar and the band kept for a dock, which is 0 with no dock ([`userland/app_skeleton/src/runner/chrome.rs:57-60`](../../userland/app_skeleton/src/runner/chrome.rs#L57-L60 "band_for")), a cap that never drops below 480 by 360. A window it had to shrink is centred; any other keeps its origin, pulled fully on screen ([`userland/app_skeleton/src/runner/fit_rule.rs:31-68`](../../userland/app_skeleton/src/runner/fit_rule.rs#L31-L68 "WINDOW_FRACTION"), `WINDOW_FRACTION`).

The window stays on screen when the display changes under it, for example when a second display is pulled out or plugged in. Every two seconds between frames the skeleton asks the compositor the size of its canvas. A window that runs past the new right or bottom edge is pulled back until all of it is on screen. It is shrunk only when it is larger than the area between the menu bar and the dock's band, and never below its floor (`min_size.rs`) while that area holds it ([`userland/app_skeleton/src/runner/canvas_rule.rs:38-51`](../../userland/app_skeleton/src/runner/canvas_rule.rs#L38-L51 "back_on"), `back_on`). A full-screen window takes the full-screen rect of the new canvas. A window that has to shrink is drawn whole at its new size before it is shown, so the app is repainted at the new `fb.width` and `fb.height` as after a resize. A minimised window, or one being dragged, is left until it is shown or let go ([`userland/app_skeleton/src/runner/display_follow.rs:37`](../../userland/app_skeleton/src/runner/display_follow.rs#L37 "follow_display"), `follow_display`); a minimised one shown again from the dock is brought back onto the canvas the same way, shrunk and drawn whole if it must be ([`userland/app_skeleton/src/runner/window_ops/restore.rs:57`](../../userland/app_skeleton/src/runner/window_ops/restore.rs#L57 "bring_to"), `bring_to`). Bringing a window back moves it and nothing more, so the window a person was typing in keeps the focus. An app needs no change for this.

Bit n of `input_kind_mask` asks for `InputKind` n. The skeleton always adds absolute pointer, wheel, button and touch events, and key-up whenever key-down is asked for ([`userland/app_skeleton/src/setup/input_mask.rs:28-40`](../../userland/app_skeleton/src/setup/input_mask.rs#L28-L40 "input_kind_mask"), `input_mask`).

### Events

An `InputEvent` carries a kind, flags, a code, a position, a wheel delta and a timestamp ([`userland/app_skeleton/src/input/event.rs:20-29`](../../userland/app_skeleton/src/input/event.rs#L20-L29 "InputEvent"), `InputEvent`). The kinds are key down and up, relative and absolute pointer, wheel, button down and up, and touch ([`userland/app_skeleton/src/input/kind.rs:19-28`](../../userland/app_skeleton/src/input/kind.rs#L19-L28 "InputKind"), `InputKind`). Key codes are constants such as `KEY_ESC` and `KEY_ENTER`. The input router sends the volume keys and the power button to the desktop shell whatever has focus ([`userland/capsule_input_router/src/route/shell_keys.rs:42-45`](../../userland/capsule_input_router/src/route/shell_keys.rs#L42-L45 "is_shell_key"), `is_shell_key`), so an app never sees `KEY_MUTE` to `KEY_POWER` ([`userland/app_skeleton/src/input/keys.rs:44-50`](../../userland/app_skeleton/src/input/keys.rs#L44-L50 "KEY_POWER"), `KEY_POWER`).

Positions arrive in content coordinates, with the frame already taken off ([`userland/app_skeleton/src/app/behavior.rs:24-26`](../../userland/app_skeleton/src/app/behavior.rs#L24-L26 "on_event"), `on_event`). `on_event` answers with an `EventOutcome`, which has five variants ([`userland/app_skeleton/src/app/event_outcome.rs:18-24`](../../userland/app_skeleton/src/app/event_outcome.rs#L18-L24 "EventOutcome"), `EventOutcome`). Only `Idle`, `Repaint` and `Close` count there; `Minimize` and `Maximize` from `on_event` are ignored, and only the title bar buttons minimise or maximise. A frame whose sender is not the input router never reaches the app, so another capsule cannot type into it ([`userland/app_skeleton/src/app/behavior.rs:24-27`](../../userland/app_skeleton/src/app/behavior.rs#L24-L27 "on_event"), `from_router`). hello closes on `Esc`:

```rust
pub fn on_event(event: InputEvent) -> EventOutcome {
    if event.kind == InputKind::KeyDown && event.code == KEY_ESC {
        return EventOutcome::Close;
    }
    EventOutcome::Idle
}
```
