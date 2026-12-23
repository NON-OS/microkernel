# chrome_screen_proofs

The window chrome of the toolkit, held at every display scale. The title bar is `TITLEBAR_H` at the display scale ([`frame_rect.rs:54`](../toolkit/src/decorations/frame_rect.rs#L54 "titlebar_h_at")), and a tab placed in the bar's widget area is `TABS_H` tall.

## What it proves

| Property | Test |
|---|---|
| At scales 1, 1.25, 1.5 and 2 and the usual text size, the bar is `TITLEBAR_H` at the scale, and a tab placed in the bar widget area is `TABS_H` tall and stays inside the area | [`usual_size.rs:29`](tests/usual_size.rs#L29 "at_the_usual_text_size") |

## Run it

```sh
cargo test --manifest-path userland/chrome_screen_proofs/Cargo.toml
```

Run on 2026-12-23 on x86_64 Linux: 1 passed.

## Limits

- It measures the geometry the painters use, not drawn pixels.
- It holds the usual text size only; the larger sizes come with the change that grows the bar.
