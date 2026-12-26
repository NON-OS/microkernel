# desktop_screen_proofs

The menus and the power-off prompt of the desktop, drawn on the host through the desktop shell's paint code. The shell is the one `demo_screen_proofs` mounts, named again here so both crates draw the same copy with the same shims ([`lib.rs:21`](src/lib.rs#L21 "desk")). The frame is painted by `paint_seen`, which builds the context with the shell's constructor and paints the chrome ([`userland/demo_screen_proofs/src/desk.rs:57`](../demo_screen_proofs/src/desk.rs#L57 "paint_seen")). The chrome draws the menu of the desk, then the menubar menu over it ([`userland/capsule_desktop_shell/src/render/chrome.rs:64`](../capsule_desktop_shell/src/render/chrome.rs#L64 "menus")). It draws the power-off prompt over every app prompt ([`userland/capsule_desktop_shell/src/render/chrome.rs:74`](../capsule_desktop_shell/src/render/chrome.rs#L74 "PowerOff")). The flake runs it on x86_64 Linux only, where its text rounds as recorded ([`checks.nix:41`](../../tools/nix/checks.nix#L41 "desktop")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L21 "demo_screen_proofs") | the shell, as `demo_screen_proofs` mounts it |
| [`userland/desktop_screen_proofs/tests/screens/desktop.rs:212`](tests/screens/desktop.rs#L212 "STATES") | four states drawn on three canvases and checked, and the bar with its battery tooltip at two Text sizes |
| [`userland/desktop_screen_proofs/tests/screens/main.rs:25`](tests/screens/main.rs#L25 "deflate") | the deflate, PNG, shot and golden files of `boot_screen_proofs` and `setup_screen_proofs`, mounted as they are |
| [`userland/desktop_screen_proofs/tests/switch/main.rs:46`](tests/switch/main.rs#L46 "fifty") | the window switcher with fifty windows open at two Text sizes, its own binary |
| [`userland/desktop_screen_proofs/tests/toasts/main.rs:59`](tests/toasts/main.rs#L59 "three") | the toasts' panel full, one notice of each level, at two Text sizes, its own binary |
| [`tests/band/main.rs`](tests/band/main.rs#L17 "band") | the shell kept as two backings a surface walked through the frames that change part of the screen, each held to the same state drawn whole, its own binary |
| [`tests/cut_text/main.rs`](tests/cut_text/main.rs#L17 "cut") | every state of the desktop painted with the toolkit watching its text, at the usual Text size and the largest, in the first theme and in high contrast, on 1024x768 and 1080p; in the dock's lane (`--features desktop-dock`) with the dock drawn, its own binary |
| [`userland/desktop_screen_proofs/tests/reshape/main.rs:19`](tests/reshape/main.rs#L19 "reshape") | the desktop moved onto a canvas of a new size, a display pulled out or plugged in, held to a desktop started fresh at that size, its own binary |
| [`userland/desktop_screen_proofs/tests/canvases/main.rs:54`](tests/canvases/main.rs#L54 "CANVASES") | the desktop on the 1024x768 canvas of a screen with no GPU, and on the 3840x2160 canvas, its own binary |
| `tests/goldens/` | 52 frames: 4 states at 1920x1080, 2560x1440 and 3840x2160 pixels, the top quarter of 2 battery frames at 1920x1080, 2 switcher frames and 2 toast frames at 1920x1080; and 20 of `tests/canvases/`: every menu, power off, both battery tooltips, the switcher and the toasts at the usual Text size and the largest on the 1024x768 canvas, and the tooltips, switcher and toasts on the 3840x2160 canvas; and 2 of `tests/reshape/`: the desktop after a display was pulled out, at 1920x1080, and after one was plugged in, at 3840x1080; and 12 of `tests/cut_text/`: the desk, the first drop-down and three toasts in high contrast at the largest Text size, on 1024x768 and 1920x1080, without the dock and (`_dock`) with it |

## What it proves

| Property | State |
|---|---|
| The first menubar menu lists its four items under its title | [`userland/desktop_screen_proofs/tests/screens/desktop.rs:213`](tests/screens/desktop.rs#L213 "desktop_01_first_menu") |
| The third menubar menu opens under its own title | [`userland/desktop_screen_proofs/tests/screens/desktop.rs:214`](tests/screens/desktop.rs#L214 "desktop_02_third_menu") |
| A right click on the desk opens its menu where it was clicked | [`userland/desktop_screen_proofs/tests/screens/desktop.rs:215`](tests/screens/desktop.rs#L215 "desktop_03_desk_menu") |
| Power off asks first, and says that memory is wiped | [`userland/desktop_screen_proofs/tests/screens/desktop.rs:216`](tests/screens/desktop.rs#L216 "desktop_04_power_off") |
| At the largest Text size a battery at 8% with the charger out and a rate held shows "8% 25 min left" in the warning colour, and its tooltip says "Battery 8%, low: plug in the charger" whole | [`userland/desktop_screen_proofs/tests/screens/desktop.rs:83`](tests/screens/desktop.rs#L83 "desktop_05_battery_tip_low_largest") |
| At the usual size a charging battery shows "57% Charging", and its tooltip says "Battery 57%, charging" | [`userland/desktop_screen_proofs/tests/screens/desktop.rs:88`](tests/screens/desktop.rs#L88 "desktop_06_battery_tip_charging") |
| At the largest Text size on every canvas, every line the battery can be said in is whole in the bar's tooltip and fits the lock screen's width | [`userland/desktop_screen_proofs/tests/screens/desktop.rs:188`](tests/screens/desktop.rs#L188 "every_battery_line_is_whole") |
| With fifty windows open, after four presses of Alt+Tab, the switcher rings the fifth and says under its row "Music  5 of 50", at the usual size and at the largest, where its cells grow so each name reads whole | [`userland/desktop_screen_proofs/tests/switch/main.rs:70`](tests/switch/main.rs#L70 "desktop_07_switch_fifty") |
| With three notices up, an info, a warning and an error as long as a toast holds, the panel lists them oldest at the top, each whole in its box, at the usual size and at the largest, where the two long ones wrap onto a second line | [`userland/desktop_screen_proofs/tests/toasts/main.rs:76`](tests/toasts/main.rs#L76 "desktop_09_toasts_three") |
| On a 1024x768 framebuffer canvas each menu, power off, the battery tooltips, the switcher and the toasts read whole at the usual Text size and at the largest, where the power-off prompt wraps its title rather than cut it; on 3840x2160 the tooltips, switcher and toasts too. A 4K screen with no EDID size gets the 1920x1080 canvas drawn twice over, which the other frames hold | [`userland/desktop_screen_proofs/tests/canvases/main.rs:180`](tests/canvases/main.rs#L180 "the_desktop_on") |
| At 1024x768 and 1920x1080, with each surface kept as two backings and the compositor taking each new frame but every third, every frame the shell draws as the band of rows it changed is, on the desk and on the chrome, pixel for pixel the same state drawn whole: a drop-down opened, its rows lit as the cursor moves over them, another title's, closed; the desk menu and its rows; the bar icon's tooltip shown and taken away; toasts put up over an open drop-down and taken down; an icon dragged across the desk and dropped. Seven host mutants that miss a band row, skip or overwrite the hidden backing, or lose a refused frame, each fail it (verification/host_mutants/desktop-band-frame.json) | [`userland/desktop_screen_proofs/tests/band/main.rs:389`](tests/band/main.rs#L389 "every_band_frame") |
| With a display pulled out (3840x1080 to 1920x1080, 1920x2160 to 1920x1080, 1920x1080 to 1024x768) or plugged in (1920x1080 to 3840x1080), with icons on the desk, two toasts up and the desk menu opened near the right edge of the wider canvas, the frame shown on the new canvas, the next repaint and the frame after the menu closes are pixel for pixel a desktop started fresh at that size: the clock and tray at the new right edge, the menu and toasts on screen; and back again. The four new backings are placed desk first, each surface's painted one last, the chrome in the trusted band while a prompt is up; the old handles are given back and their memory unmapped only after. A register refused at any of the four steps leaves the size, the frames and the old handles as they were, the old surfaces put back in their bands. A size refused is said once and tried again after 10 ticks. Ten host mutants each fail it (verification/host_mutants/desktop-canvas-reshape.json) | [`userland/desktop_screen_proofs/tests/reshape/main.rs:298`](tests/reshape/main.rs#L298 "the_desktop_follows") |
| On 1024x768 and 1920x1080, at the usual Text size and the largest, in the first theme and in high contrast, no word the desktop draws is cut in any state a person brings up: the bare desk with five icons, each of the five drop-downs, the desk's menu for the desk and for an icon, power off, both bar tooltips, the switcher with fifty windows and three toasts. The toolkit watching its text (toolkit text/watch.rs) fails it on any line laid short with an ellipsis, any run cut with no mark, any word broken across lines and any glyph past its clip or the screen's edge, and is held first to see each kind. It found the icon names cut with no mark at every size ("Screenshots" as "Screens", "budget-2026.ods" as "budget-"); they now wrap at spaces and after `-`, `_` and `.`, on up to three lines, the columns as wide as the widest piece. With the dock built in, the dock fits each canvas with every tile on it. Eleven host mutants each fail it or the City's (verification/host_mutants/text-cut-watch.json) | [`userland/desktop_screen_proofs/tests/cut_text/main.rs:198`](tests/cut_text/main.rs#L198 "no_word_of_the_desktop") |

Each canvas is drawn at the scale the shell picks for it, 5, 6 and 8 quarters, and the test fails if the shell picks another ([`userland/desktop_screen_proofs/tests/screens/desktop.rs:229`](tests/screens/desktop.rs#L229 "the scale")). The 14 frames of the menus, prompt and battery are one test, because the scale is one setting for the process; the switcher's, the toasts' and the two canvases' are binaries of their own for the same reason ([`userland/desktop_screen_proofs/tests/screens/desktop.rs:238`](tests/screens/desktop.rs#L238 "One test")).

## Run it

```sh
cargo test --manifest-path userland/desktop_screen_proofs/Cargo.toml
```

Run on 2026-12-21 on x86_64 Linux: 1 passed, 0 failed, in 89 s. `SETUP_GOLDEN=update` refreshes the frames, since the golden check is the one `setup_screen_proofs` uses ([`userland/desktop_screen_proofs/tests/screens/main.rs:28`](tests/screens/main.rs#L28 "golden")).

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

- The frames prove layout and rendering of fixed states only. No item is chosen and nothing is powered off: each state is set on the context in the test ([`userland/desktop_screen_proofs/tests/screens/desktop.rs:47`](tests/screens/desktop.rs#L47 "first_menu")).
- The clock is the fixed one of the `demo_screen_proofs` libc shim, 24 October 2026 10:00.
- Where the chrome and the desk are both clear, the wallpaper would show; the frame is black there ([`userland/desktop_screen_proofs/tests/screens/desktop.rs:220`](tests/screens/desktop.rs#L220 "black")).
- The 2560x1440 and 3840x2160 frames are the canvases of panels the compositor draws at one canvas pixel per screen pixel. A panel of 2560x1440 or more with no size in its EDID, as under QEMU, gets a canvas half as wide and half as tall ([`canvas_scale.rs:30`](../compositor/src/setup/canvas_scale.rs#L30 "scale_for")).
- The goldens hold on x86_64 only.
