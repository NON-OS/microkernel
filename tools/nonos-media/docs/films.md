# nonos-media: tests, films and open items

This page covers the tests of the tool, the films it makes, and what is
still open.

## Tests

```sh
cd tools/nonos-media && python3 -m unittest discover -s . -p 'test_*.py' -t .
```

They need ffmpeg (with libx264 and libaom), numpy and Pillow, and boot
nothing: the mark from the kit file with no glow round it, the grid at its
token alphas, cards that repeat to the byte and keep inside 16:9, 9:16 and
1:1, the grade on every token, an edit rebuilt byte for byte from stand-in
takes, a still held and refused when it changes, a loop that ends where it
begins, web encodes that repeat and carry only their title and licence,
the capture encode lossless, the leak patterns, the captions and the sound,
and every film EDL current and pointing only at steps its scene takes.

## Films

`tools/nonos-media/films/make.py` writes 37 EDLs: the hero (16:9 at 1080 and 4K), its 30 s
and 15 s cuts in 16:9, 9:16 and 1:1, nine chapters, the speed film, three
developer films (Python; pip and Go held on gates O-R5 and O-R11), eleven
documentation clips of 20 to 60 s with captions on every window and no
music, the boot clip once and as a loop (held, as below), and proven
software, one take with no cut from `prove` to the verifier (held until
`prove` and the verifier land).

Proven software is filmed with `--companion`: a second Xvfb display at the
same raster, its own lossless grab, and a browser in kiosk mode (no address
bar, no window frame). `qr:` reads the QR code on the guest screen
(zbarimg) and opens its address there, `flip:PATH:OFFSET` flips one bit of
a file under the take folder, and the edit sets the two screens side by
side (`beside = { label }`), lined up by the offset between the two grabs,
the browser pane labelled `verifier, any browser`. The companion grab is
held to the same clock rule as the guest. It needs zbar-tools and a
Chromium on the build host.

`strip:` reads the code on the kernel consent strip (publish, grant,
enrol) from a screendump and types it with Enter; it needs no companion.
The digits are matched exactly against the kernel font parsed from
`src/sys/boot_log/font/num.rs`, the scale from the glyph height, the
count from `DIGITS`; anything else fails the run. The code is never
printed: the log says only `strip: typed the code (N digits)`.
`media storyboard` gives each a shot list with lengths.

`button:` clicks the primary button of the prompt on screen, for prompts
approved only with the pointer (the developer key trust prompt, the launch
consent prompts); it needs no companion, and the machine needs an absolute
pointer (`nonos-qemu --lane usb-tablet`). The fill is the accent of the
first theme (Ink, the default), parsed from the toolkit source
(`button/look.rs`, `schemes/table.rs`, `design/roles_set.rs`); the largest region of exactly
that colour shaped like a button (straight edges between rounded corners,
wider than tall, a control height, a label inside) is clicked at its
centre, scaled to the screendump. No such region, or two of the same size,
fails the run. The Secondary fill is derived, not written, so only the
primary button is found.

## Open items

- The boot ledger: the loader does not draw it yet, and the old boot screen
  is never filmed. Hero shot 2 holds its screen golden as a still
  (`tools/nonos-media/films/make.py`, `LEDGER`); the boot clips and the install, verify and
  Air-Gapped doc clips are held until the loader draws it.
- The website i18n source (`NON-OS/nonos.software`, `i18n/<locale>/media.json`,
  20 locales): captions read the same layout here until the website copy
  is filled.
- The film licence: the EDLs say `CC-BY-4.0` as a placeholder.
- Lanes: `vault`, the second guest for `nsh`; the aarch64 display image for
  the Apple chapter; the data disk for `install-disk`. `wallet-devchain`
  needs a dev-profile image, anvil with `nox/vyper/tools/devnet.py` on the
  host and `--qemu-arg=--dev-chain`; `nox-install` needs
  `tools/nonos-mirror-relay` running on the host before boot.
- The shielded payment (`transfer`; the shield chapter and its doc clip are
  held): the shield service on the depth-26 pool, a dev kit pool and
  recipient on Local dev chain, and keyboard keys for the five presses a
  payment now needs the pointer for.
- Scene values: `{shield_steps}`, `{package}` (a package the drive carries),
  `{passphrase}`.
- Every scene is rehearsed once, stills only, before it is filmed
  (`tools/nonos-drive --steps scenes/<scene>.steps`); the commands `docs`,
  `receipt`, `audit`, `about`, `nym` and the nano session are confirmed there.
