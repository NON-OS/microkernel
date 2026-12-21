# capsule_gui_proof

`gui_proof` is a parked proof-of-concept app: a window built on `nonos_app_skeleton` whose state
lives in containers from `nonos_std`, the `no_std` library shaped like `std` under `userland/sdk`.
It is meant to show that a GUI app compiles against that library, as a command-line capsule does
([`userland/capsule_gui_proof/Cargo.toml:4-6`](Cargo.toml#L4-L6 "nonos_std"),
[`userland/capsule_gui_proof/Cargo.toml:25`](Cargo.toml#L25 "nonos_std")).

## Status

The directory has no `Capsule.mk`, so the build declares no slug, endpoint or capability word for
it: it is not built by make, not signed, not enrolled and in no image
([`docs/code-map/capsules.md:7`](../../docs/code-map/capsules.md#L7 "capsule_gui_proof"),
[`userland/sdk/nonos_std/README.md:18`](../sdk/nonos_std/README.md#L18 "capsule_gui_proof")).
It stays parked until a `Capsule.mk` declares a service endpoint and `CAPSULE_REQUIRED_CAPS`.
A capsule made from it must own no hardware: its GUI authority goes through the graphics system
calls and IPC surfaces alone. Not tested in this release.

## What it holds

| Crate | Use | Source |
|---|---|---|
| `nonos_app_skeleton` | entry, window and event loop | [`userland/capsule_gui_proof/Cargo.toml:23`](Cargo.toml#L23 "nonos_app_skeleton") |
| `nonos_std` | `HashMap` and `format!` | [`userland/capsule_gui_proof/Cargo.toml:25`](Cargo.toml#L25 "nonos_std"), [`userland/sdk/nonos_std/src/lib.rs:21`](../sdk/nonos_std/src/lib.rs#L21 "format"), [`userland/sdk/nonos_std/src/lib.rs:27`](../sdk/nonos_std/src/lib.rs#L27 "collections") |
| `nonos_toolkit` | theme colour roles | [`userland/capsule_gui_proof/Cargo.toml:24`](Cargo.toml#L24 "nonos_toolkit") |
| `nonos_userland_libc` | the C library layer, as `nonos_libc` | [`userland/capsule_gui_proof/Cargo.toml:22`](Cargo.toml#L22 "nonos_userland_libc") |

## What it does

1. `_start` is a `no_std`, `no_main` entry that calls `nonos_app_skeleton::run` with
   `GuiProof::new`
   ([`userland/capsule_gui_proof/src/main.rs:17-30`](src/main.rs#L17-L30 "run(app::GuiProof::new)")).
2. `GuiProof` holds a `u32` click count and a `HashMap<u32, &str>` with one label at key 0,
   "nonos_std drives this GUI"
   ([`userland/capsule_gui_proof/src/app.rs:24-34`](src/app.rs#L24-L34 "HashMap")).
3. A button press adds one click and asks for a repaint; Esc closes the window; any other event
   is ignored
   ([`userland/capsule_gui_proof/src/app.rs:42-51`](src/app.rs#L42-L51 "KEY_ESC")).
4. `paint` clears to the theme background, fills a 320 by 60 pixel accent bar at (20, 20), draws
   the label read back from the map, and draws `clicks: N` built with `format!`
   ([`userland/capsule_gui_proof/src/app.rs:53-61`](src/app.rs#L53-L61 "format!")).

It serves no IPC request; its window and input traffic is what the skeleton carries.

## Window

Title "std GUI proof", id `0x5354_4447`, content 360 by 200 pixels plus the frame `window_for`
adds, at (160, 140), input mask key down (bit 0) and button down (bit 5)
([`userland/capsule_gui_proof/src/manifest.rs:19-35`](src/manifest.rs#L19-L35 "window_for")).

## Checks that read it

- `demo_screen_proofs` mounts `src/manifest.rs` by path and checks that the window keeps its
  whole content area on 1920 by 1080, 2560 by 1440, 1280 by 800 and 1024 by 768 displays
  ([`userland/demo_screen_proofs/tests/screens/app_windows.rs:41-52`](../demo_screen_proofs/tests/screens/app_windows.rs#L41-L52 "gui_proof")).
- `scripts/check_ui_literals.py` scans `src` for ARGB colour literals, so its colours come from
  the theme roles; the baseline, a list that may only shrink, holds one line of it
  ([`scripts/check_ui_literals.py:17-22`](../../scripts/check_ui_literals.py#L17-L22 "may only shrink"),
  [`scripts/check_ui_literals.py:53`](../../scripts/check_ui_literals.py#L53 "capsule_gui_proof"),
  [`scripts/baselines/ui-literals.txt:3`](../../scripts/baselines/ui-literals.txt#L3 "capsule_gui_proof")).

## Build profile

Release: abort on panic, `opt-level = 2`, no LTO, stripped; dev: abort on panic, `opt-level = 0`,
debug info
([`userland/capsule_gui_proof/Cargo.toml:27-37`](Cargo.toml#L27-L37 "profile.release")).
The binary is `gui_proof`
([`userland/capsule_gui_proof/Cargo.toml:17-19`](Cargo.toml#L17-L19 "gui_proof")).
