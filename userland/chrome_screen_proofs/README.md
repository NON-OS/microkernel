# chrome_screen_proofs

The window chrome of the toolkit, held at every display scale and every text size, keyboard focus over its controls, and its shared bidi. The title bar grows with the chosen text size ([`frame_rect.rs:57`](../toolkit/src/decorations/frame_rect.rs#L57 "titlebar_h_at")), the title is centred by the line it is drawn on ([`title.rs:52`](../toolkit/src/decorations/title.rs#L52 "line_height")), and a tab is at least its label line tall ([`geometry.rs:53`](../toolkit/src/widgets/tabs/geometry.rs#L53 "line_height")).

## What it proves

| Property | Test |
|---|---|
| At scales 1, 1.25, 1.5 and 2 and the usual text size, the bar is `TITLEBAR_H` at the scale, and a tab placed in the bar widget area is `TABS_H` tall and stays inside the area | [`usual_size.rs:29`](tests/usual_size.rs#L29 "at_the_usual_text_size") |
| At those scales and every text size step, the title line fits the bar, and a tab placed in the bar widget area holds its label line and stays inside the area | [`userland/chrome_screen_proofs/tests/text_size.rs:36`](tests/text_size.rs#L36 "the_title_bar") |
| Keyboard focus walks the live controls in layout order, wrapping and skipping a disabled one; only the focused control draws focused, activating it acts on it, and a control no longer laid out loses it | [`focus.rs:42`](tests/focus.rs#L42 "focus_walks") |
| A line of words is shown in bidi order: left-to-right lines unchanged, right-to-left words reversed among themselves in place, numbers kept in order inside a right-to-left run, brackets mirrored, every word shown once | [`bidi.rs:44`](tests/bidi.rs#L44 "a_left_to_right_line") |

## Run it

```sh
cargo test --manifest-path userland/chrome_screen_proofs/Cargo.toml
```

Run on 2026-12-23 on x86_64 Linux: 15 passed. Against the toolkit before the bar and tabs grew, the every-size test fails at the fifth text step: a 23 px label in a 22 px tab at scale 1.

## Limits

- It measures the geometry the painters use, not drawn pixels.
- A window keeps its size when the text size grows, so its content area is shorter by what the bar grew.
