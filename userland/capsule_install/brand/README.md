# nonos_brand

The look of the installer and of first-boot setup: the faces, palette and logo, the parts their screens are made of, and the wallpapers those stand over ([`src/lib.rs:30`](src/lib.rs#L30 "screen")). Every colour is a token of [`nonos-brand-spec`](../../../nonos-brand-spec), the one source the loader screens and the desktop draw from too ([`src/palette.rs:21`](src/palette.rs#L21 "nonos_brand_spec")). Users: [`capsule_install`](../README.md) and [`capsule_setup_wizard`](../../capsule_setup_wizard/README.md); `app_skeleton` and `capsule_wm` mount `scale_rule.rs` alone by path.

## What it holds

| File | Holds |
|---|---|
| [`src/faces.rs`](src/faces.rs) | Geist at 400 and 500 for text, JetBrains Mono for hashes |
| [`src/type_set.rs`](src/type_set.rs) | text in those faces: drawn, measured, the height of a line and its baseline |
| [`src/palette.rs`](src/palette.rs) | the palette on dark grounds, by the names setup and the installer use |
| [`src/logo.rs`](src/logo.rs), [`src/pixels.rs`](src/pixels.rs) | the mark with the wordmark beside it, one flat colour, from `assets/logo-132.nxm`; its header and blending |
| [`src/pictures.rs`](src/pictures.rs) | a wallpaper read from the store of this boot, held to its SHA-256 pin before it is decoded |
| [`src/release.rs`](src/release.rs) | the release label, from `VERSION` |
| [`src/scale_rule.rs`](src/scale_rule.rs) | the display scale by the short side of the canvas, which the desktop shares |
| [`src/screen/`](src/screen/mod.rs) | the parts of a screen, listed below |
| [`assets/`](assets) | the static faces, the logo, and the script that makes them from the loader assets |

## The parts of a screen

| File | Holds |
|---|---|
| [`layout.rs`](src/screen/layout.rs), [`layout_rules.rs`](src/screen/layout_rules.rs), [`layout_geometry.rs`](src/screen/layout_geometry.rs) | where the rail, the column and the keys stand: `layout` for a whole screen, `window_layout` for a window, which has no rail |
| [`theme.rs`](src/screen/theme.rs), [`ink.rs`](src/screen/ink.rs) | the colours by what they are for, `REFUSED` being the amber, and the styles of type |
| [`art.rs`](src/screen/art.rs), [`picture.rs`](src/screen/picture.rs) | the picture behind a screen, shaded where text goes, and a picture cut to a box |
| [`chrome.rs`](src/screen/chrome.rs) | the logo, the rail of steps, the title and the line of keys |
| [`rows.rs`](src/screen/rows.rs), [`scroll.rs`](src/screen/scroll.rs), [`tick.rs`](src/screen/tick.rs) | a list with its cyan bar, the rows shown of a long one, and the mark of a kept one |
| [`field.rs`](src/screen/field.rs), [`facts.rs`](src/screen/facts.rs), [`lines.rs`](src/screen/lines.rs), [`wrap.rs`](src/screen/wrap.rs) | the text field, a label with its value, and text broken into lines |
| [`canvas.rs`](src/screen/canvas.rs), [`row_bands.rs`](src/screen/row_bands.rs) | what a screen is drawn on, and the rows of it that changed |

## How it works

Every length is a share of the short side of the canvas, so a screen keeps its proportions from 1280 by 720 to 3840 by 2160 ([`src/screen/layout.rs:24`](src/screen/layout.rs#L24 "layout")). Amber marks danger or a refusal and nothing else. A frame is drawn off the screen, and `copy_changed` copies the rows that differ and names them, so only those are sent to the compositor ([`src/screen/row_bands.rs:89`](src/screen/row_bands.rs#L89 "copy_changed")).

## Tests

The crate has none of its own. The screens drawn with it are held by [`setup_screen_proofs`](../../setup_screen_proofs/README.md) and [`install_screen_proofs`](../../install_screen_proofs/README.md), its layout, row bands and scale rule by [`setup_layout_proofs`](../../setup_layout_proofs/README.md).

## Limits

- A picture is read with the FileSystem capability of the capsule that asks. With no store, or a picture that does not match its pin, the ground is one plain colour.
- The fonts and the logo are committed outputs of [`make_assets.py`](assets/make_assets.py), cut from the files the loader carries; the Python is not run by the build.
