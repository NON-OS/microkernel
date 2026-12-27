# lock_screen_proofs

The lock screen and the passphrase prompt drawn on the host through the desktop shell paint code. The shell is the one `demo_screen_proofs` mounts, named again here so both crates draw the same copy with the same shims ([`lib.rs:21`](src/lib.rs#L21 "desk")). The frame is painted by `paint_seen`, which builds the context with the shell constructor and paints the chrome ([`userland/demo_screen_proofs/src/desk.rs:57`](../demo_screen_proofs/src/desk.rs#L57 "paint_seen")); the chrome draws the lock screen alone while it covers the canvas ([`chrome.rs:35`](../capsule_desktop_shell/src/render/chrome.rs#L35 "paint_screen")) and the prompt over everything else ([`userland/capsule_desktop_shell/src/render/chrome.rs:79`](../capsule_desktop_shell/src/render/chrome.rs#L79 "paint_prompt")). The flake runs it on x86_64 Linux only, where its text rounds as recorded ([`tools/nix/checks.nix:46`](../../tools/nix/checks.nix#L46 "lock")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L17 "demo_screen_proofs") | the shell, as `demo_screen_proofs` mounts it |
| [`tests/screens/lock.rs`](tests/screens/lock.rs#L17 "locked") | seven states drawn on three canvases and checked, and the battery under the field at two Text sizes |
| [`userland/lock_screen_proofs/tests/screens/main.rs:24`](tests/screens/main.rs#L24 "deflate") | the deflate, PNG, shot and golden files of `boot_screen_proofs` and `setup_screen_proofs`, mounted as they are |
| `tests/goldens/` | 23 frames: 7 states at 1920x1080, 2560x1440 and 3840x2160 pixels, and 2 battery frames at 1920x1080 |

## What it proves

| Property | State |
|---|---|
| The locked screen with an empty field matches its golden | [`userland/lock_screen_proofs/tests/screens/lock.rs:128`](tests/screens/lock.rs#L128 "lock_01_locked") |
| Seven characters typed show as seven dots | [`userland/lock_screen_proofs/tests/screens/lock.rs:129`](tests/screens/lock.rs#L129 "lock_02_typing") |
| The screen says it checks while the keyring answers | [`userland/lock_screen_proofs/tests/screens/lock.rs:130`](tests/screens/lock.rs#L130 "lock_03_checking") |
| Three wrong entries show the count and the wait | [`userland/lock_screen_proofs/tests/screens/lock.rs:131`](tests/screens/lock.rs#L131 "lock_04_wrong_wait") |
| A silent keyring is said and the screen stays locked | [`userland/lock_screen_proofs/tests/screens/lock.rs:132`](tests/screens/lock.rs#L132 "lock_05_no_answer") |
| The first passphrase being chosen, over the menubar | [`userland/lock_screen_proofs/tests/screens/lock.rs:133`](tests/screens/lock.rs#L133 "lock_06_choose_first") |
| The passphrase being changed asks for the current one | [`userland/lock_screen_proofs/tests/screens/lock.rs:134`](tests/screens/lock.rs#L134 "lock_07_choose_change") |
| At the largest Text size a battery at 8% with the charger out says "Battery 8%, low: plug in the charger" in the warning colour, under the field's hint, which is said whole on the line under the field since it does not fit in it | [`userland/lock_screen_proofs/tests/screens/lock.rs:110`](tests/screens/lock.rs#L110 "lock_08_battery_low_largest") |
| At the usual size a battery on the charger says "Battery 57%, charging"; with no battery, as in every frame above, nothing is said | [`userland/lock_screen_proofs/tests/screens/lock.rs:110`](tests/screens/lock.rs#L110 "lock_09_battery_charging") |

Each canvas is drawn at the scale the shell picks for it, 5, 6 and 8 quarters, and the test fails if the shell picks another ([`userland/lock_screen_proofs/tests/screens/lock.rs:156`](tests/screens/lock.rs#L156 "the scale")). All 23 frames are one test, because the scale is one setting for the process ([`userland/lock_screen_proofs/tests/screens/lock.rs:170`](tests/screens/lock.rs#L170 "One test")).

## Run it

```sh
cargo test --manifest-path userland/lock_screen_proofs/Cargo.toml
```

Run on 2026-12-20 on x86_64 Linux: 1 passed, 0 failed, in 14.9 s. Changing one word of the wrong-entry note put 2284 pixels of `lock_04_wrong_wait` off its golden and failed the test. `SETUP_GOLDEN=update` refreshes the frames, since the golden check is the one of `setup_screen_proofs` ([`userland/lock_screen_proofs/tests/screens/main.rs:26`](tests/screens/main.rs#L26 "golden")).

## Limits

- The frames prove layout and rendering of fixed states only. No keyring is asked; each answer is handed to the lock state in the test ([`userland/lock_screen_proofs/tests/screens/lock.rs:69`](tests/screens/lock.rs#L69 "answered")).
- The clock is the fixed one of the `demo_screen_proofs` libc shim, 24 October 2026 10:00.
- Where the chrome and the desk are both clear the wallpaper would show; the frame is black there ([`userland/lock_screen_proofs/tests/screens/lock.rs:141`](tests/screens/lock.rs#L141 "black")).
- The login capsule overlay, a flat ground and an accent bar, is not drawn here; `login_proofs` mounts it.
- The 2560x1440 and 3840x2160 frames are the canvases of panels the compositor draws one canvas pixel per screen pixel on. A panel of 2560x1440 or more with no size in its EDID, as under QEMU, gets a canvas half as wide and tall ([`canvas_scale.rs:30`](../compositor/src/setup/canvas_scale.rs#L30 "scale_for")), so a booted 2160p shot there shows the 1920x1080 frame doubled.
- The goldens hold on x86_64 only.
