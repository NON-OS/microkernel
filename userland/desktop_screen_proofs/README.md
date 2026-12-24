# desktop_screen_proofs

The menus and the power-off prompt of the desktop, drawn on the host through the desktop shell's paint code. The shell is the one `demo_screen_proofs` mounts, named again here so both crates draw the same copy with the same shims ([`lib.rs:21`](src/lib.rs#L21 "desk")). The frame is painted by `paint_seen`, which builds the context with the shell's constructor and paints the chrome ([`desk.rs:48`](../demo_screen_proofs/src/desk.rs#L48 "paint_seen")). The chrome draws the menu of the desk, then the menubar menu over it ([`chrome.rs:59`](../capsule_desktop_shell/src/render/chrome.rs#L59 "menus")). It draws the power-off prompt over every app prompt ([`chrome.rs:70`](../capsule_desktop_shell/src/render/chrome.rs#L70 "PowerOff")). The flake runs it on x86_64 Linux only, where its text rounds as recorded ([`checks.nix:41`](../../tools/nix/checks.nix#L41 "desktop")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L21 "demo_screen_proofs") | the shell, as `demo_screen_proofs` mounts it |
| [`tests/screens/desktop.rs`](tests/screens/desktop.rs#L80 "STATES") | four states drawn on three canvases and checked, and the bar with its battery tooltip at two Text sizes |
| [`tests/screens/main.rs`](tests/screens/main.rs#L21 "deflate") | the deflate, PNG, shot and golden files of `boot_screen_proofs` and `setup_screen_proofs`, mounted as they are |
| `tests/goldens/` | 14 frames: 4 states at 1920x1080, 2560x1440 and 3840x2160 pixels, and the top quarter of 2 battery frames at 1920x1080 |

## What it proves

| Property | State |
|---|---|
| The first menubar menu lists its four items under its title | [`desktop.rs:81`](tests/screens/desktop.rs#L81 "desktop_01_first_menu") |
| The third menubar menu opens under its own title | [`desktop.rs:82`](tests/screens/desktop.rs#L82 "desktop_02_third_menu") |
| A right click on the desk opens its menu where it was clicked | [`desktop.rs:83`](tests/screens/desktop.rs#L83 "desktop_03_desk_menu") |
| Power off asks first, and says that memory is wiped | [`desktop.rs:84`](tests/screens/desktop.rs#L84 "desktop_04_power_off") |
| At the largest Text size a battery at 8% with the charger out shows "8%" in the warning colour, and its tooltip says "Battery 8%, low: plug in the charger" whole | [`desktop.rs:62`](tests/screens/desktop.rs#L62 "desktop_05_battery_tip_low_largest") |
| At the usual size a charging battery shows "57% Charging", and its tooltip says "Battery 57%, charging" | [`desktop.rs:63`](tests/screens/desktop.rs#L63 "desktop_06_battery_tip_charging") |

Each canvas is drawn at the scale the shell picks for it, 5, 6 and 8 quarters, and the test fails if the shell picks another ([`desktop.rs:97`](tests/screens/desktop.rs#L97 "the scale")). All 14 frames are one test, because the scale is one setting for the process ([`desktop.rs:106`](tests/screens/desktop.rs#L106 "One test")).

## Run it

```sh
cargo test --manifest-path userland/desktop_screen_proofs/Cargo.toml
```

Run on 2026-12-21 on x86_64 Linux: 1 passed, 0 failed, in 89 s. `SETUP_GOLDEN=update` refreshes the frames, since the golden check is the one `setup_screen_proofs` uses ([`main.rs:24`](tests/screens/main.rs#L24 "golden")).

## Measure the repaint after a click

```sh
cargo run --release --example repaint --manifest-path userland/desktop_screen_proofs/Cargo.toml
```

The shell's part of the time from a click to the frame that shows it: the chrome painted again after a menubar menu opens and after it closes, 200 times at each size after 200 to warm up ([`repaint.rs:41`](examples/repaint.rs#L41 "paint_chrome")). The compositor's copy to the screen and the wait for the display are not in it.

Run on 2026-12-21 on a 4-core Xeon at 2.30 GHz, shared with a gate run:

| Canvas | Mean | p99 |
|---|---|---|
| 1920x1080 | 2.35 ms | 2.56 ms |
| 2560x1440 | 3.57 ms | 3.84 ms |
| 3840x2160 | 7.40 ms | 7.79 ms |

Means at 3840x2160 ranged from 6.7 to 8.0 ms between runs on that machine. Under callgrind, a quarter of the instructions went to the NØNOS logo in the menubar, scaled again from its 512x556 source on every paint. Most of the rest goes to clearing, comparing and copying whole surfaces, and the time follows that memory traffic more than the instruction count.

## Limits

- The frames prove layout and rendering of fixed states only. No item is chosen and nothing is powered off: each state is set on the context in the test ([`desktop.rs:35`](tests/screens/desktop.rs#L35 "first_menu")).
- The clock is the fixed one of the `demo_screen_proofs` libc shim, 24 October 2026 10:00.
- Where the chrome and the desk are both clear, the wallpaper would show; the frame is black there ([`desktop.rs:87`](tests/screens/desktop.rs#L87 "black")).
- The 2560x1440 and 3840x2160 frames are the canvases of panels the compositor draws at one canvas pixel per screen pixel. A panel of 2560x1440 or more with no size in its EDID, as under QEMU, gets a canvas half as wide and half as tall ([`canvas_scale.rs:30`](../compositor/src/setup/canvas_scale.rs#L30 "scale_for")).
- The goldens hold on x86_64 only.
