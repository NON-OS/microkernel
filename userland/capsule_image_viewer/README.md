# capsule_image_viewer

`image_viewer` is the desktop "Images" window: a thumbnail gallery of every PNG, JPEG, BMP and GIF
the vfs holds ([`ext.rs:7-11`](src/viewer/ext.rs#L7-L11 "eq_ic")), and a single image view with
zoom, pan, rotate, flip, fit modes, an info overlay and a slideshow
([`userland/capsule_image_viewer/src/viewer/keys.rs:26`](src/viewer/keys.rs#L26 "zoom_center")). It is for any desktop user, and the
desktop shell can hand it a path to open ([`arg.rs:48`](src/viewer/arg.rs#L48 "OP_TAKE_OPEN_ARG")).
The handbook page is [Audio and media](../../docs/using/audio.md).

## Role

A `no_std` application on `nonos_app_skeleton`. `src/main.rs` sizes the heap to 192 MiB and calls
`nonos_app_skeleton::run` ([`main.rs:39-41`](src/main.rs#L39-L41 "VIEWER_HEAP")). It decodes nothing
itself: it shares the file bytes with the `image_codec` service as a surface and copies back the ARGB
surface it returns ([`decode.rs:29`](src/viewer/decode.rs#L29 "build_request"),
[`decode.rs:45`](src/viewer/decode.rs#L45 "surface_attach_into")). The kernel embeds it under
`nonos-capsule-image-viewer` through the mirror at `src/userspace/capsule_image_viewer/`
([`embed.rs:21`](../../src/userspace/capsule_image_viewer/embed.rs#L21 "nonos")).

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x3859` and `CAPSULE_OPTIONAL_CAPS := 0x100`
([Capsule.mk](Capsule.mk#L11-L12 "CAPSULE_REQUIRED_CAPS"), bits in
[`caps.toml:6-19`](../../abi/caps.toml#L6-L19 "CORE_EXEC")):

- `0x0001` CoreExec and `0x0010` Memory: run, and hold decoded images.
- `0x0008` IPC: vfs, `image_codec`, `desktop_shell` and the window services
  ([Capsule.mk](Capsule.mk#L17 "CAPSULE_IPC_PEERS")).
- `0x0040` FileSystem: `list_paths` and `read_file` ([`load.rs:9`](src/viewer/load.rs#L9 "read_file"),
  [`scan.rs:16`](src/viewer/gallery/scan.rs#L16 "list_paths")).
- `0x0100` Debug, optional: the `[IMG-VIEWER]` markers of the self-test build
  ([`selftest.rs:82`](src/selftest.rs#L82 "emit")). Only a `capsule-serial-debug` build grants it, so
  the smoketest kernel profile must compile that feature for the markers to appear.
- `0x0800`, `0x1000`, `0x2000` graphics: its window, plus registering, sharing and attaching the
  codec input and output surfaces ([`decode_surface.rs:5`](src/viewer/decode_surface.rs#L5 "surface_register")).

Endpoints: service `service:4746:app.image_viewer`, reply
`reply:4747:endpoint.app.image_viewer.reply` ([Capsule.mk](Capsule.mk#L8-L9 "CAPSULE_SERVICE_ENDPOINT")).

## Interface

It serves no IPC requests; it is a client of three services:

- `image_codec`: magic `NIMG` ([`decode.rs:14`](src/viewer/decode.rs#L14 "NIMG")), ops `0x0002` PNG,
  `0x0003` BMP, `0x0005` JPEG, `0x0006` GIF, chosen by file extension
  ([`decode_op.rs:1-19`](src/viewer/decode_op.rs#L1-L19 "OP_PNG")).
- `desktop_shell`: magic `NDSH`, op `0x0008` take-open-argument
  ([`arg.rs:34-35`](src/viewer/arg.rs#L34-L35 "NDSH")); a path in the reply opens straight into the
  single view. In its first 3 s it asks on every 150 ms tick; after that it asks every 850 ms
  ([`arg_cadence.rs:28-38`](src/viewer/arg_cadence.rs#L28-L38 "TICK_MS")).
- vfs: `/` is scanned for images at the first gallery tick
  ([`scan.rs:15-16`](src/viewer/gallery/scan.rs#L15-L16 "scan")) and thumbnails are made one per
  tick, the tiles on screen first ([`thumbs.rs:30`](src/viewer/gallery/thumbs.rs#L30 "decode_next")).
  Only the thumbnails of the rows on screen and one row either side are held, the rest are made
  again when scrolled back to ([`userland/capsule_image_viewer/src/viewer/gallery/layout.rs:98`](src/viewer/gallery/layout.rs#L98 "kept")).

The window is 720 by 520 ([`manifest.rs:10-11`](src/viewer/manifest.rs#L10-L11 "width")). Keys:
Left and Right step ([`userland/capsule_image_viewer/src/viewer/keys.rs:41`](src/viewer/keys.rs#L41 "KEY_LEFT")), `+ - 0` zoom,
`f 1 w` fit, actual size and fill, `r` rotate, `h v` flip, `i` info, `?` help, space slideshow,
`[` faster and `]` slower by half a second within 1 to 15 s
([`userland/capsule_image_viewer/src/viewer/keys.rs:26`](src/viewer/keys.rs#L26 "zoom_center")), Esc or Backspace back to the
gallery ([`userland/capsule_image_viewer/src/viewer/app.rs:65`](src/viewer/app.rs#L65 "KEY_ESC")). Wheel zooms, drag pans, a wide horizontal
swipe or the side buttons step ([`nav.rs:12-27`](src/viewer/nav.rs#L12-L27 "button_rects")).
`src/viewer/target.rs` names what is under a point for the painter, the click and the hover alike
([`target.rs:69`](src/viewer/target.rs#L69 "target_at")). The help overlay lists the same keys
([`caption.rs:28`](src/viewer/caption.rs#L28 "KEYMAP")), and the info overlay gives the scale the
image is drawn at ([`caption.rs:45`](src/viewer/caption.rs#L45 "base_scale")). A slideshow needs
more than one image and says so ([`userland/capsule_image_viewer/src/viewer/keys.rs:77`](src/viewer/keys.rs#L77 "status")).

## State and privacy

Everything is in memory ([`state.rs:16`](src/viewer/state.rs#L16 "ViewerState")). Files over
16 MiB are refused, read with a limit one byte past that so a cut-off file is told apart, and a
decoded image over 20 million pixels is refused before it is copied into the heap
([`budget.rs:28-35`](src/viewer/budget.rs#L28-L35 "MAX_IMAGE_BYTES"),
[`decode.rs:67`](src/viewer/decode.rs#L67 "refuse_pixels")). The image on screen is dropped
before the next is read ([`userland/capsule_image_viewer/src/viewer/load.rs:22`](src/viewer/load.rs#L22 "img")). The viewer claims its own
pid from `mk_getpid` as owner with the vfs ([`userland/capsule_image_viewer/src/viewer/app.rs:28`](src/viewer/app.rs#L28 "mk_getpid")); a
gallery whose listing failed says why, and a decoder that is not running is said once over the
gallery ([`says.rs:22-65`](src/viewer/says.rs#L22-L65 "gallery_note")). It writes nothing to the
vfs, so rotations and flips are never saved, and it holds no Network bit
([Capsule.mk](Capsule.mk#L11 "CAPSULE_REQUIRED_CAPS")).

## Build and test

- `make nonos-mk-image-viewer` and `make nonos-mk-image-viewer-sign` (the slug is `image-viewer`,
  [Capsule.mk](Capsule.mk#L1 "CAPSULE_SLUG")).
- `make nonos-mk-image-viewer-test` rebuilds it with `nonos-image-viewer-smoketest`
  ([`mk/20-build.mk:1518-1520`](../../mk/20-build.mk#L1518-L1520 "nonos")), whose `src/selftest.rs`
  runs transforms and the gallery grid on baked pixels and prints `[IMG-VIEWER] PASS` or `FAIL`
  ([`selftest.rs:82`](src/selftest.rs#L82 "PASS")).

`userland/apps_proofs` includes `budget.rs`, `says.rs`, `arg_cadence.rs`, `caption.rs`, `hover.rs`,
`nav.rs`, `target.rs`, `viewport.rs` and the gallery layout
([`lib.rs:162-194`](../apps_proofs/src/lib.rs#L162-L194 "path")) and checks them in
`image_view_tests`, `image_arg_tests`, `image_controls_tests` and `image_hover_tests`
([`lib.rs:425-433`](../apps_proofs/src/lib.rs#L425-L433 "image_arg_tests")).

## Open

- `src/viewer/arg.rs` still polls `desktop_shell`, about once a second once the window shows
  something ([`arg_cadence.rs:34`](src/viewer/arg_cadence.rs#L34 "EVERY_MS")). The shell has no way
  to tell an app that a path is waiting for it; ending the poll needs that notification in
  `capsule_desktop_shell`.
