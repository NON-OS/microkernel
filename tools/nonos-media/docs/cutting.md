# nonos-media: cutting, encoding and style

This page covers how a film is cut, encoded and checked, and the style every
film follows.

## Cutting, encoding and checking

```sh
cd tools/nonos-media
./media sound bed --seconds 90 --out sound/bed.wav
./media sound pulse --seconds 30 --out sound/pulse.wav
./media sound song --bars 5,11,8,9,3 --out sound/new-year.wav
python3 films/make.py                        # pins the takes and sounds into the EDLs
./media build films/hero.toml --out out/hero-edit.mkv
./media encode films/hero.toml out/hero-edit.mkv --out out/hero --i18n i18n
./media check out/hero/*
./media manifest films/hero.toml out/hero/* --out out/hero/manifest.json
```

A build checks every master, still and sound against the sha256 in the
EDL and refuses a stranger. A still is a picture from the tree, a screen
golden, held for its frames: the boot ledger stands in the hero that way
until the loader draws it. The mix is normalised to -23 LUFS and -1 dBTP,
the loudness of the website boot sound. A film with `hold` in `[film]` says
why it may not be cut yet (a gate still open, a screen the system does not
draw yet) and every build refuses it.

A time-lapse (`speed = N` on a take shot) shows every Nth real frame, none
blended, and is allowed only with a clock, which keeps the true elapsed
time and says `×N`. A speed shot carries a clock: `timer = { label, start, stop }`. It starts on
a step mark (a key press, or frame 0 for power-on) and stops on a step mark,
where the screen holds still for 0.5 s (`settle`, ffmpeg freezedetect), or
on the first frame of what opened (`first-frame`, a scene change; City
never holds still). The clock is drawn from the master frame number, so a
wait cut out between two windows makes it jump to the true elapsed time;
an out point `timer+F` keeps a window open until the clock stops. Each
timing goes to the manifest with its frames and its rule.

`burn = ["h264:1920x1080"]` in `[film]` makes that web file again in every
locale in `i18n/`, captions burned in (the doc clips); every film also gets
a sidecar WebVTT a locale. Geist draws Latin, Greek and Cyrillic; Arabic,
Persian, Devanagari and CJK captions take their Noto faces, which the build
host provides (`fonts-noto-core`, `fonts-noto-cjk`), and Arabic and Persian
sit on the right margin, ordered and shaped by libass (fribidi, harfbuzz).

Two serial steps match exactly: `line:TEXT[:SECS]` waits for a serial line
that is TEXT whole (an install says `[LINUX] installing` first and
`[LINUX] installed but unvouched` when it is refused), and `absent:TEXT`
fails when any line holds TEXT. A stat card carries no typed figure: it names a take
and a pattern, and the build reads the number from that take serial log,
with its source line (commit, image, command). There are no speed changes;
a wait is cut out, never sped up.

| Output | Codec | Bitrate (kb/s) |
|---|---|---|
| master | FFV1 v3, RGB, intra, slice CRC; FLAC 48 kHz | lossless |
| editor master | ProRes 4444 with alpha | profile 4 |
| 3840x2160 | H.264 High / AV1 | 40,000 / 18,000 |
| 1920x1080 | H.264 High / AV1 | 12,000 / 6,000 |
| 1280x720 | H.264 High / AV1 | 5,000 / 2,500 |
| 1080x1920 (9:16) | H.264 High / AV1 | 10,000 / 5,000 |
| 1080x1080 (1:1) | H.264 High / AV1 | 8,000 / 4,000 |

Web encodes are two passes to the average, a ceiling of 1.5 times it over
a two second buffer, BT.709 limited range 4:2:0, a key frame every two
seconds, AAC-LC 256 kb/s. x264 runs sliced threads with a one-thread
lookahead: frame threads at an average bitrate do not repeat to the byte.

`clean.py` zeroes the MP4 compressor name and turns the Matroska ENCODER
tag into a Void element of the same size; the H.264 SEI units, where x264
writes its version and options, are dropped by a bitstream filter.
`media check` then allows a title, a licence and the fields a container
needs (MP4 brands and handler names, Matroska MuxingApp and WritingApp
`Lavf` without a version), and nothing else; a PNG poster may hold only
the chunks that draw it.

## Style

Engineering-plate clarity: no glow, no bloom, no particles, one line
weight, a flat ground. Plates draw the layout grid: the margin frame and
twelve columns as hairlines, a registration cross at each corner, a
telemetry row and a readout block in JetBrains Mono, upper case, tracked;
the headline in Geist Medium, flush left; every value in JetBrains Mono.
Cyan marks the focus only, a solid block behind the chapter label. The kit
files are rasterised as they are: the tile
(`nonos-bootloader/assets/brand/nonos-mark-cyan.svg`) is the brand mark on
title cards, the end card and the corner bug; the bare zero
(`nonos-icon-cyan.svg`) is the line-drawing form for diagrams, and a plate
shows it only with `icon = true`. Readouts are take data from the manifest. The bars at
the foot are the bits of the image sha256 with the digest under them; they
are a decal, not a scannable code.

| Grid token (px at 1080, linear with the short side) | Value |
|---|---|
| columns, gutter | 12, none |
| outer margin | 48 |
| line weight (every line) | 1 |
| hairline | white at 6% |
| registration cross | 12 across, white at 25% |
| telemetry | JetBrains Mono caps 15, tracking 0.18 em, `text` at 35%, baseline 18 above the frame |
| baseline unit | 10 |

`plate.GRID` reads these from `nonos-brand-spec` (`grid.rs`, `mod frame`),
the one copy the loader and the website read too. The
`film` grade is a soft luma S-curve at a fifth, black held at black; every
palette token stays within 12/255 of itself.
