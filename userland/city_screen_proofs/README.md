# city_screen_proofs

The City as the capsule paints a frame, drawn on the host at the canvas of a 1080p, 1440p and 2160p panel. First the look the app starts in, ASCII ([`frames.rs:47`](tests/screens/frames.rs#L47 "looks.draw")), then the grade of its first art direction ([`frames.rs:48`](tests/screens/frames.rs#L48 "grade")), then the HUD, as the capsule's own frame does ([`userland/capsule_city/src/city/paint.rs:86`](../capsule_city/src/city/paint.rs#L86 "looks.draw")). The looks and the recorded City are those of `city_proofs` ([`lib.rs:21`](src/lib.rs#L21 "city_proofs")), and the HUD is the one it mounts from `capsule_city` ([`main.rs:25`](tests/screens/main.rs#L25 "city")). The flake runs it on x86_64 Linux only, where its text rounds as recorded ([`checks.nix:41`](../../tools/nix/checks.nix#L41 "city")).

## What it holds

| File | Role |
|---|---|
| [`src/lib.rs`](src/lib.rs#L21 "replay") | the recorded City and the looks of `city_proofs` |
| [`tests/screens/frames.rs`](tests/screens/frames.rs#L59 "One test") | a frame drawn as the capsule draws it, on three canvases, and checked |
| [`tests/screens/proofs.rs`](tests/screens/proofs.rs#L52 "STATES") | the proof panel, open over Work |
| [`tests/screens/views.rs`](tests/screens/views.rs#L43 "STATES") | Watch with its legend, Command and Spectate |
| [`tests/large_contrast/main.rs`](tests/large_contrast/main.rs#L17 "largest") | the City at the largest Text size and in high contrast, in its window on 1024x768, full screen there and at 1080p, with the toolkit watching its text, its own binary |
| [`tests/screens/main.rs`](tests/screens/main.rs#L27 "deflate") | the deflate, PNG, shot and golden files of `boot_screen_proofs` and `setup_screen_proofs`, mounted as they are |
| `tests/goldens/` | 23 frames: 5 states at 1920x1080, 2560x1440 and 3840x2160 pixels; and 8 of `tests/large_contrast/`: Watch, the Agora with a message drafted, the proofs and a receipt with a failed link, in high contrast at the largest Text size, in the City's window on 1024x768 and at 1920x1080 |

## What it proves

| Property | State |
|---|---|
| A measured program shows its digest, and one the registry did not measure says so | [`userland/city_screen_proofs/tests/screens/proofs.rs:53`](tests/screens/proofs.rs#L53 "city_01_proofs_running") |
| A program that ends leaves the panel, and the count follows | [`userland/city_screen_proofs/tests/screens/proofs.rs:53`](tests/screens/proofs.rs#L53 "city_02_proofs_ended") |
| Watch shows the figures of the City and the legend over the street | [`userland/city_screen_proofs/tests/screens/views.rs:44`](tests/screens/views.rs#L44 "city_03_watch_legend") |
| Command lists every agent with the first picked | [`userland/city_screen_proofs/tests/screens/views.rs:45`](tests/screens/views.rs#L45 "city_04_command") |
| Spectate with no visit made says so, and where visits come from | [`userland/city_screen_proofs/tests/screens/views.rs:46`](tests/screens/views.rs#L46 "city_05_spectate") |
| In its window on 1024x768, full screen there and at 1080p, at the usual Text size and the largest, in the first theme and in high contrast, no word of the City is cut in any of eighteen views and overlays (Watch, the legend, Command, Spectate, the street near a building and at the hall, Work and its second page, the proofs, a receipt plain, sealed, with a failed link and on its second sheet, the recordings and none kept, a recording playing, the Agora open and drafting): no line laid short, cut with no mark or broken, no glyph past the window or past the panel it is drawn in. It found the proofs and the receipt wider than the window, and the overlays leaving slivers of the panels they half covered; the two now lay their rows in lines on sheets that Page Down turns, and every overlay stands on a scrim | [`userland/city_screen_proofs/tests/large_contrast/main.rs:217`](tests/large_contrast/main.rs#L217 "no_word_of_the_city") |
| In high contrast the City takes the high-contrast roles, as the desktop does: solid panels, and every colour it writes type in at 7:1 on them. It drew in its own dark Ink whatever was set | [`userland/city_screen_proofs/tests/large_contrast/main.rs:277`](tests/large_contrast/main.rs#L277 "in_high_contrast") |

Each canvas is drawn at the scale the skeleton sets for it, 5, 6 and 8 quarters, and the test fails if the skeleton sets another ([`frames.rs:43`](tests/screens/frames.rs#L43 "the scale")). The key help at the foot names the look the app starts in, as the app sets it ([`frames.rs:36`](tests/screens/frames.rs#L36 "LOOK")). The 15 frames of `tests/screens/` are one test, because the scale is one setting for the process ([`frames.rs:59`](tests/screens/frames.rs#L59 "One test")).

## Run it

```sh
cargo test --release --manifest-path userland/city_screen_proofs/Cargo.toml
```

Run on 2026-12-21 on x86_64 Linux: 1 passed, 0 failed, in 6.2 s to write the frames. Leaving the unmeasured program running put 9564 pixels of `city_02_proofs_ended` off its golden at 1920x1080 and failed the test. `SETUP_GOLDEN=update` refreshes the frames, since the golden check is the one `setup_screen_proofs` uses ([`main.rs:30`](tests/screens/main.rs#L30 "golden")).

## Limits

- The check allows one pixel in two thousand to differ. A change of one short word of small text can pass; a row added, dropped or moved does not.
- The frames prove layout and rendering of fixed states only. The programs are started and ended by events handed to the City in the test, not by a kernel ([`proofs.rs:28`](tests/screens/proofs.rs#L28 "start")).
- Each frame is the first a fresh set of looks draws, so the grade has no earlier frame to trail.
- The HUD's panels are translucent glass, so the street shows faintly through them, and the key help at the foot is drawn on the street with nothing behind it.
- Street, the Agora, receipts and the recordings list are not drawn here.
- The goldens hold on x86_64 only.
