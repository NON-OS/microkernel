# Writing an app

Write a windowed app [capsule](../overview/glossary-boot-root-record.md#capsule) on `nonos_app_skeleton` and test it, step by step on `capsule_hello`, the minimal app the tree keeps as its reference.

## What you build

`capsule_hello` opens a 360 by 220 window titled `Hello NONOS` ([`userland/capsule_hello/src/hello/manifest.rs:27-38`](../../userland/capsule_hello/src/hello/manifest.rs#L27-L38 "manifest"), `manifest`), draws four labels ([`userland/capsule_hello/src/hello/paint.rs:27-45`](../../userland/capsule_hello/src/hello/paint.rs#L27-L45 "paint"), `paint`) and closes on `Esc` ([`userland/capsule_hello/src/hello/event.rs:19-24`](../../userland/capsule_hello/src/hello/event.rs#L19-L24 "on_event"), `on_event`). Every path below is the copy in hello; a new app adds the same pieces under its own name. This page covers the program and its tests, and [Shipping an app](shipping-an-app.md) covers the rest, from the declaration to the row the shell opens by name.

| Piece | Where | What it is | Page |
|---|---|---|---|
| Crate | `userland/capsule_hello/` | the `no_std` program and its `README.md` | this one |
| [Proof crate](../overview/glossary-peer-list.md#proof-crate) | `userland/apps_proofs/` | host tests on the shipping source | this one |
| Declaration | `userland/capsule_hello/Capsule.mk` | identity, [endpoints](../overview/glossary-dma-pool.md#endpoint), [capability word](../overview/glossary-boot-root-record.md#capability-word) | [Shipping an app](shipping-an-app.md) |
| Include | `mk/20-build.mk` | the line that makes the build see the capsule | [Shipping an app](shipping-an-app.md) |
| Catalogue | `tools/nix/capsules.json` | what the flake builds and the [seal](../overview/glossary-rollback-index.md#seal) signs | [Shipping an app](shipping-an-app.md) |
| Feature | `Cargo.toml` | `nonos-capsule-hello`, and the feature set that turns it on | [Shipping an app](shipping-an-app.md) |
| [Kernel mirror](../overview/glossary-hardware-broker.md#kernel-mirror) | `src/userspace/capsule_hello/` | embeds the capsule and spawns it | [Shipping an app](shipping-an-app.md) |
| Spawn | `src/userspace/init/spawn_plan/apps.rs` | starts it at boot | [Shipping an app](shipping-an-app.md) |
| Launcher row | [`userland/capsule_desktop_shell/src/state/apps/table.rs:23`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23 "LAUNCHER_APPS") | the label a Terminal opens it by | [Shipping an app](shipping-an-app.md) |

hello has every piece but the proof crate and the launcher row. Nothing in userland names its service `app.hello`, so an image that carries hello spawns it at boot, and it then waits for a focus frame that no part of the desktop sends. [Shipping an app](shipping-an-app.md) says which images carry it and adds the row that opens it.

## Choose the right path first

Every capsule with a row in `LAUNCHER_APPS`, the table of the apps the shell opens (the dock and the Launchpad that also read it are in no image, [`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")), is built on `nonos_app_skeleton` and the toolkit under it. The one row that is not a capsule is Qwen, `tool.qwen`, a window of the [Linux personality](../overview/glossary-linux-personality.md#linux-personality) ([`userland/capsule_desktop_shell/src/state/apps/table.rs:23-25`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L23-L25 "LAUNCHER_APPS"), `LauncherIcon::Qwen`). Of the 116 entries in `tools/nix/capsules.json`, 31 have a `Cargo.toml` that names `nonos_app_skeleton`, and none names `nonos_runtime` or a crate of `userland/sdk/` (counted on this tree).

- The SDK under `userland/sdk/` and the runtime `nonos_runtime` are not used by any shipped app. No `Capsule.mk` builds an SDK crate, so no SDK app is signed, enrolled or in an image; the one capsule crate that uses one, `capsule_gui_proof`, has no `Capsule.mk` either ([`userland/sdk/README.md:21-23`](../../userland/sdk/README.md#L21-L23 "capsule_gui_proof"), `capsule_gui_proof`). The examples in `userland/nonos_examples/` and `userland/sdk/examples/` are in the same position. [libc and the Rust runtimes](libc.md) describes both.
- `tools/nonos-app` is the path for an unmodified crates.io command-line program. Its `add` cross-compiles the crate, makes its [publisher](../overview/glossary-peer-list.md#publisher) keys, writes its `Capsule.mk` and include line, records it in `userland/apps.list`, and rewrites the kernel tool registry and the desktop `TOOL_APPS` table (`tools/nonos-app:276-287`, `cmd_add`). Such a tool runs in the Terminal, not in a window of its own: it is typed at the prompt, and on a `desktop-dock` build its Launchpad tile hands the Terminal its command line ([`userland/capsule_desktop_shell/src/state/tool_apps.rs:17-27`](../../userland/capsule_desktop_shell/src/state/tool_apps.rs#L17-L27 "TOOL_APPS"), `tool_command`). [Userland](README.md) lists the seven.
- An unmodified Linux program runs as a [guest](../overview/glossary-dma-pool.md#guest) of the Linux personality, not as a capsule of its own. See [The Linux personality](linux-personality.md).

Use this page for a program with its own window.

## 1. The crate

Put the crate directly under `userland/`, named `capsule_<name>` like the others. The build runs `cargo` in the crate directory with `--target ../x86_64-nonos-user.json`, so the crate must sit one level down ([`nonos-mk/capsule.mk:236-248`](../../nonos-mk/capsule.mk#L236-L248 "USERLAND_LIBC"), `USERLAND_LIBC`).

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
- A `README.md`. The static checks fail on any `userland/capsule_*` directory without one ([`nonos-ci/run-static-checks.sh:4955-4974`](../../nonos-ci/run-static-checks.sh#L4955-L4974 "missing_readmes"), `missing_readmes`).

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

The skeleton also exports clipboard calls from its root ([`userland/app_skeleton/src/lib.rs:35`](../../userland/app_skeleton/src/lib.rs#L35 "clipboard_copy"), `clipboard_copy`), and its `clients` module talks to the desktop services, `vfs` for files among them.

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

### Painting

`paint` gets a `PaintBuffer` over the window pixels, 32-bit ARGB words with a stride, a width and a height ([`userland/toolkit/src/paint/buffer.rs:17-22`](../../userland/toolkit/src/paint/buffer.rs#L17-L22 "PaintBuffer"), `PaintBuffer`). An app draws on it with the toolkit shared widgets and takes its colours from the roles of the theme, so the screen follows the theme chosen in Settings and the display scale without code of its own.

- The widgets are in `nonos_toolkit::widgets`: `Label`, `Card`, `Row`, `Button`, `Switch`, `Slider`, `Field`, `Tabs` and the rest, each built with `new` and builder calls, measured with `size` and drawn with `draw` into a `Rect` ([`userland/toolkit/src/widgets/mod.rs:64-86`](../../userland/toolkit/src/widgets/mod.rs#L64-L86 "Field"), `Label`). [The widget list](design-system/widget-list.md) says what each one is for.
- The colours are `nonos_toolkit::theme::roles()`: the ground `bg`, `surface`, `text`, `muted`, `accent` and the other roles, with the text roles checked to read on every ground in every scheme. [Colours](design-system/colours.md) lists them. An app names a role, never an ARGB value; `scripts/check_ui_literals.py` fails on a new one in a migrated app drawing code.
- The sizes are `nonos_toolkit::design::size`: the spacing scale `SPACE` and the shared heights and radii, scaled with `scale().px`. [Sizes](design-system/sizes.md) lists them.

hello paints its ground and an accent bar, then stacks four labels from the top, each as tall as its own line:

```rust
pub fn paint(fb: &mut PaintBuffer) {
    let (r, s) = (roles(), scale());
    let space = |gap: u16| s.px(u32::from(gap));
    fb.clear(r.bg.argb());
    fb.fill_rect(0, 0, fb.width, space(SPACE.xs), r.accent.argb());
    let lines = [
        Label::new("hello, NONOS").role(TextRole::Headline).ink(Ink::Accent),
        Label::new("a signed, attested capsule"),
        Label::new("built from the quickstart"),
        Label::new("press Esc to close").ink(Ink::Quiet),
    ];
    let (x, w) = (space(SPACE.xl), fb.width.saturating_sub(space(SPACE.xl) * 2));
    let mut y = x;
    for label in lines {
        let h = label.size().1;
        label.draw(fb, Rect { x, y, w, h });
        y += h + space(SPACE.sm);
    }
}
```

The skeleton reads the chosen theme from the policy store at most once a second and repaints the whole window when it changes ([`userland/app_skeleton/src/runner/theme_follow.rs:45-65`](../../userland/app_skeleton/src/runner/theme_follow.rs#L45-L65 "follow"), `follow`), so `paint` needs no theme handling. A widget the toolkit lacks is added to the shared list, not kept in the app: a folder under `userland/toolkit/src/widgets/` and its two lines in `mod.rs`, as [Widgets](design-system/widgets.md) describes.

### Controls that take the pointer

An app with buttons, switches or anything else to click keeps one `Controls<A>` from `nonos_toolkit::widgets`, where `A` is the enum of actions the app defines ([`userland/toolkit/src/widgets/mod.rs:62`](../../userland/toolkit/src/widgets/mod.rs#L62 "Controls"), `Controls`). It owns the pointer and the box of every control, so hover, press, leave and the click all come from the boxes the paint laid out, and the app writes no hit test of its own. `capsule_gui_demo` is the reference: two buttons, a switch, a checkbox and a status line, built from nothing but shared widgets.

In `paint`, `clear` the boxes, then give each control its box and action with `place`, which returns the `State` the widget draws with. `place_disabled` adds a control that draws unavailable and never acts ([`userland/toolkit/src/widgets/controls/place.rs:34-38`](../../userland/toolkit/src/widgets/controls/place.rs#L34-L38 "place_disabled"), `place`):

```rust
let c = &mut d.controls;
c.clear();
let count = Button::new("Count").kind(Kind::Primary);
let at = Rect { w: count.size().0, ..col.next(count.size().1) };
count.state(c.place(at, Action::Count)).draw(fb, at);
```

In `on_event`, hand every event to `feed` from `nonos_app_skeleton`, which maps pointer moves, presses, releases and the router leave onto `Controls` ([`userland/app_skeleton/src/input/feed.rs:28`](../../userland/app_skeleton/src/input/feed.rs#L28 "Controls"), `feed`). It answers `Step::Act(action)` for a click, `Step::Repaint` when what is lit changed, and `Step::Idle` otherwise ([`userland/capsule_gui_demo/src/gui_demo/event.rs:28-32`](../../userland/capsule_gui_demo/src/gui_demo/event.rs#L28-L32 "Repaint"), `on_event`):

```rust
match feed(&mut demo.controls, &event) {
    Step::Act(a) => demo.act(a),
    Step::Repaint => {}
    Step::Idle => return EventOutcome::Idle,
}
EventOutcome::Repaint
```

A click acts on release over the control the press began on, so a press dragged onto another control acts on nothing. An app whose controls act the moment they are pressed builds `Controls::acting_on_press()` instead. Where boxes overlap, the one placed last is on top, and a disabled box still covers what lies under it. `apps_proofs` mounts gui_demo to prove each control acts where it is drawn; a new app proof crate does the same.

## 3. How a window opens

```mermaid
sequenceDiagram
    participant S as desktop shell
    participant K as kernel
    participant A as app
    participant W as wm
    S->>K: mk_spawn_instance
    K-->>S: ENOENT
    S->>A: focus frame
    A->>W: open_window
    A->>A: paint
```

A click on the app tile makes the desktop shell ask the kernel for a new window with `mk_spawn_instance`. For an app the kernel keeps no extra-window entry for, it answers `ENOENT`, and the shell sends the running app a focus frame instead; [Shipping an app](shipping-an-app.md) has the details. The app then opens its window: `open_window` maps a surface and asks the `wm` to place it ([`userland/app_skeleton/src/setup/open.rs:26-43`](../../userland/app_skeleton/src/setup/open.rs#L26-L43 "open_window"), `announce`), and the app paints.

`run` sets up the heap, then waits in `idle::wait` ([`userland/app_skeleton/src/runner/entry.rs:35-46`](../../userland/app_skeleton/src/runner/entry.rs#L35-L46 "heap_init"), `heap_init`). The wait ends only on an 8-byte `NCTL` focus frame whose sender is the desktop shell pid ([`userland/app_skeleton/src/runner/idle.rs:24-42`](../../userland/app_skeleton/src/runner/idle.rs#L24-L42 "DESKTOP_SHELL"), `DESKTOP_SHELL`). The Terminal `run` command sends the same frame from the pid of the Terminal itself (`userland/capsule_terminal/src/command/builtin/nox/run.rs:44-49`, `mk_ipc_send_to_pid`), which the skeleton drops, so `run` does not open an app built on the skeleton.

On the first focus frame the app looks up the `compositor`, `wm`, `input_router` and `toolkit` services, up to `READY_ATTEMPTS`, 256 times ([`userland/app_skeleton/src/discover/require.rs:22-44`](../../userland/app_skeleton/src/discover/require.rs#L22-L44 "READY_ATTEMPTS"), `require_peers`), and keeps what it found; a lookup that fails is tried again on the next focus frame ([`userland/app_skeleton/src/runner/open_peers.rs:29-37`](../../userland/app_skeleton/src/runner/open_peers.rs#L29-L37 "open_peers"), `open_peers`). It then builds the app and runs its frame loop ([`userland/app_skeleton/src/runner/entry.rs:48-70`](../../userland/app_skeleton/src/runner/entry.rs#L48-L70 "open_peers"), `frame_loop`). Before the loop, `boot` fits the window to the display, calls `open_window`, subscribes to input and paints the first frame ([`userland/app_skeleton/src/runner/boot.rs:37-40`](../../userland/app_skeleton/src/runner/boot.rs#L37-L40 "open_window"), `prime_frame`).

When the window closes, an app started at boot goes back to waiting. An instance the kernel started for an extra window carries the argument `--nonos-window-instance` and exits instead, so its memory is cleared and its slot freed ([`userland/app_skeleton/src/runner/ephemeral.rs:27-28`](../../userland/app_skeleton/src/runner/ephemeral.rs#L27-L28 "INSTANCE_ARG"), `INSTANCE_ARG`). An app that fails says so in one `[APP-FAIL]` line ([`userland/app_skeleton/src/runner/ephemeral.rs:27-30`](../../userland/app_skeleton/src/runner/ephemeral.rs#L27-L30 "INSTANCE_ARG"), `say`), but the kernel takes that line only from a capsule holding Debug ([`src/syscall/contract/cap_table/mk_device.rs:45`](../../src/syscall/contract/cap_table/mk_device.rs#L45 "can_debug"), `can_debug`).

## 4. The proof crate

No check requires a proof crate for an app; `check_driver_proofs.py` covers [driver capsules](../overview/glossary-dma-pool.md#driver-capsule) only ([`scripts/check_driver_proofs.py:42-54`](../../scripts/check_driver_proofs.py#L42-L54 "unproved"), `unproved`). The apps that have tests keep their decisions in small files with no drawing or IPC in them, and host tests mount those files unchanged with `#[path]`. Apps without a crate of their own share `userland/apps_proofs`, which mounts, for example, the Calculator files (`userland/apps_proofs/src/lib.rs:31-81`, `calc`). It depends on `nonos_app_skeleton` without default features, so the types of the skeleton build on the host ([`userland/apps_proofs/Cargo.toml:21`](../../userland/apps_proofs/Cargo.toml#L21 "nonos_app_skeleton"), `nonos_app_skeleton`).

hello has no tests in this release. Its `on_event` is such a file, and a test of it in `apps_proofs` would look like this. It is not in the tree and was not compiled for this release:

```rust
// lib.rs
#[path = "../../capsule_hello/src/hello/event.rs"]
pub mod hello_event;
#[cfg(test)]
mod hello_tests;

// hello_tests.rs
use crate::hello_event::on_event;
use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind, KEY_ENTER, KEY_ESC};

fn key(code: u32) -> InputEvent {
    InputEvent { kind: InputKind::KeyDown, flags: 0, code, x: 0, y: 0, delta_x: 0, delta_y: 0, timestamp_ns: 0 }
}

#[test]
fn esc_closes_and_other_keys_do_nothing() {
    assert!(on_event(key(KEY_ESC)) == EventOutcome::Close);
    assert!(on_event(key(KEY_ENTER)) == EventOutcome::Idle);
}
```

At this commit `proofs-apps_proofs` passes with 252 tests, and `proofs-desktop_proofs`, which mounts and tests the launcher table and the shell colours, with 237. A crate of your own goes directly under `userland/` with a name ending in `_proofs` and a committed `Cargo.lock`, or the flake does not run it ([`tools/nix/checks.nix:18-19`](../../tools/nix/checks.nix#L18-L19 "_proofs"), `proofDirs`). [Tests and proofs](../contributing/tests-and-proofs.md) covers the rest, from regenerating `inputs.json` to passing clippy.

## 5. Into the image

The program and its tests are half the work. [Shipping an app](shipping-an-app.md) takes the crate the rest of the way: the `Capsule.mk` and its capability word, the include line, the Cargo feature and profile, the kernel mirror, the spawn-plan entry, the `LAUNCHER_APPS` row, the publisher keys and a [development image](../overview/glossary-claim-epoch.md#development-image) to boot it in.

## See also

- [Shipping an app](shipping-an-app.md)
- [Userland](README.md)
- [Manifests and capabilities](manifests-and-capabilities.md)
- [Signing and publisher keys](signing-and-publisher-keys.md)
- [IPC services](ipc-services.md)
- [Writing a driver](../drivers/writing-a-driver.md)
- [Processes and capsule spawn](../kernel/processes-and-spawn.md)
- [The desktop](../using/desktop.md)
- [Tests and proofs](../contributing/tests-and-proofs.md)
