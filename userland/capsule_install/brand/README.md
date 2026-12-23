# nonos_brand

The look of the installer and of first-boot setup: the faces, palette, mark and frame, the same as the screens of the bootloader ([`src/lib.rs:17`](src/lib.rs#L17 "installer")). Every colour is a token of [`nonos-brand-spec`](../../../nonos-brand-spec), the one source the loader screens and the desktop draw from too ([`src/palette.rs:18`](src/palette.rs#L18 "nonos-brand-spec")). Users: [`capsule_install`](../README.md) and `capsule_setup_wizard` ([`../Cargo.toml:31`](../Cargo.toml#L31 "nonos_brand"), [`Cargo.toml`](../../capsule_setup_wizard/Cargo.toml)); `app_skeleton` and `capsule_wm` mount `scale_rule.rs` alone by path ([`chrome.rs:34`](../../app_skeleton/src/runner/chrome.rs#L34 "scale_rule")).

## What it holds

| File | Holds |
|---|---|
| [`src/faces.rs`](src/faces.rs) | Geist at 400 and 500 for text, JetBrains Mono for labels, hashes and numbers ([`faces.rs:17`](src/faces.rs#L17 "Geist")) |
| [`src/palette.rs`](src/palette.rs) | the palette on dark grounds, by the names setup and the installer use |
| [`src/mark.rs`](src/mark.rs), [`src/pixels.rs`](src/pixels.rs) | the mark from `assets/mark-*.nxm`, lit in cyan with its glow or unlit in grey; header and blending |
| [`src/logo.rs`](src/logo.rs) | the mark with the wordmark beside it, one flat colour, from `assets/logo-132.nxm` |
| [`src/frame.rs`](src/frame.rs) | the 9 by 10 tile outline with a soft glow around the mark |
| [`src/labels.rs`](src/labels.rs), [`src/type_set.rs`](src/type_set.rs) | mono capitals tracked wide, the section marker, text in the faces |
| [`src/scale.rs`](src/scale.rs), [`src/scale_rule.rs`](src/scale_rule.rs) | one scale by the short side of the canvas: 1.25 from 1000, 1.5 from 1440, 2 from 2160 ([`scale.rs:21`](src/scale.rs#L21 "1.25")) |
| [`src/release.rs`](src/release.rs) | the release label, from `VERSION` |
| [`assets/`](assets) | static Geist and JetBrains Mono faces, six `NXM1` coverage marks, the logo, and the script that makes them from the loader assets |

## How it works

Type is drawn at its size, never stretched; a panel of 2560 by 1440 or more gets a canvas half its size, doubled by the compositor, so setup text comes out the same size on the glass as on a 1080p panel ([`src/scale.rs:22`](src/scale.rs#L22 "compositor")). The capsule rebuilds when any brand file but the Python changes ([`../Capsule.mk:22`](../Capsule.mk#L22 "brand")).

## Run it

```sh
cargo build --manifest-path userland/capsule_install/brand/Cargo.toml
```

The crate has no tests of its own. Not built here on 2026-12-14: the offline registry has no version of `owned_ttf_parser` matching `^0.25`.

## Limits

- It draws nothing by itself; it supplies values and glyphs to the toolkit of the capsule.
- The fonts and marks are committed outputs of [`make_assets.py`](assets/make_assets.py#L16 "assets"), cut from the files the loader carries; the Python is not run by the build.
