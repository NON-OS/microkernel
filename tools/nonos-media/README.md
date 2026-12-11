# nonos-media: the NØNOS films

Every frame of a NØNOS film is the screen of a booted development image,
filmed lossless, cut by an edit decision list kept as code, titled and
graded from `nonos-brand-spec`, and encoded to fixed presets. A film
rebuilds byte for byte from its masters, and its manifest names the commit,
the image sha256 and the command behind every take and every number shown.

```
scenes/*.steps ──capture──▶ takes/<scene>-<raster>/ master.mkv marks.tsv take.json
films/*.toml ───build────▶ edit.mkv (FFV1 + FLAC) ──encode──▶ *.mp4 *.png *.vtt
                                                    ──check───▶ fields and text
                                                    ──manifest▶ manifest.json
```

| Part | What it is |
|---|---|
| `media` | the command line, one stage per subcommand (`media --help`) |
| `nonos_media/brand.py` | palette, type ramp and motion, parsed from the crate source |
| `nonos_media/kit.py` | the official mark, the kit SVG rasterised as it is, never redrawn |
| `nonos_media/title.py`, `plate.py` | title cards and grid plates at any raster, with their entrance; `GRID`, the grid tokens |
| `nonos_media/capture.py` | a take: Xvfb, QEMU full screen, x11grab at 60 fps, the step marks |
| `nonos_media/edl.py` | the edit decision list and the one ffmpeg graph that cuts it |
| `nonos_media/presets.py`, `encode.py` | masters, web encodes, posters |
| `nonos_media/clean.py`, `meta.py`, `leaks.py` | fields taken out, fields checked, text checked |
| `nonos_media/captions.py` | WebVTT and burned ASS captions from i18n keys |
| `nonos_media/sound.py` | the film sound, synthesised; CC0-1.0 per asset |
| `nonos_media/lut.py` | the grades, `neutral` and `film`, as .cube files |
| `nonos_media/manifest.py` | the record of a film |
| `nonos_media/storyboard.py` | a shot list per film with lengths, step lines and cards, before any take |
| `scenes/` | one step script per scene, in the `nonos-drive` step language |
| `films/make.py` | writes every film EDL in `films/` from its shot lists |
| `i18n/<locale>/media.json` | caption strings, in the website i18n layout |

## The capture path

The guest is given the master raster (`nonos-qemu --size 1920x1080` or
`3840x2160`) and shown full screen in a GTK window on an Xvfb display of
the same raster, so one guest pixel is one screen pixel. Its GPU is
virtio-gpu, which pushes each frame it draws; nothing polls a framebuffer
at 30 Hz. ffmpeg grabs that display with x11grab on a 60 Hz clock and
encodes it lossless (libx264rgb at qp 0, the one lossless encoder that
keeps 4K at 60 fps on a many-core host), then the grab is transcoded to an
FFV1 master and compared frame by frame (framemd5 in bgr24).

A take is kept only when ffmpeg reports no frame dropped and none
duplicated: a host that fell behind its clock fails the take. QMP
screendump stepping cannot hold 60 frames a second at 4K, and a VNC
recording is lossy and paced by its client, so neither films motion;
screendump stays the source of stills and posters.

Only the guest is on that display: no window manager, no host desktop, no
host pointer. The serial log goes to a file. Each step is logged with the
frame it began on (`marks.tsv`), so an edit names in and out points by step,
`@shot:desktop+30`, and a new take of a scene lines up with the last.

The guest is the city development image booted live: its user is `nonos`,
its home `/home/nonos`. A scene types nothing that names the host: `media
capture` stops before boot when a typed line holds a path, an address, a
prompt or the name of the host or its user (`leaks.py`).

## Capturing a scene

On the KVM build host, from a clean checkout at the film commit, with the
image built by `make dev-image PROFILE=city`, and 250 GB free beside the
takes (the command refuses with less):

```sh
image=target/dev/tree/target/release/city-dev/nonos.img
for scene in boot desktop city tide python docs kernel linux privacy; do
  for raster in 1080p60 2160p60; do
    tools/nonos-media/media capture --image "$image" --scene "$scene" \
      --raster "$raster" --out "tools/nonos-media/takes/$scene-$raster"
  done
done
tools/nonos-media/media capture --image "$image" --scene nsh --raster 1080p60 \
  --set server=NAME --out tools/nonos-media/takes/nsh-1080p60
```

`nsh` films a second local QEMU guest named `vault` on a private bridge
(`--set server=vault`), never a real host. `transfer` films a shielded
payment on a local anvil chain with the pool deployed by the test kit
(`nox/vyper/tests/shield_node.py`) and its published development key; no
public chain is touched, and the Wallet names the chain `local dev chain`.
`apple` films the aarch64 image under QEMU, labelled as emulation. All
three wait on the items below. Each take leaves `master.mkv`, `marks.tsv`, `serial.log`, the stills
of its `shot:` steps and `take.json` (commit, image sha256, step script
sha256, command, frames and the clock verdict).

## Cutting, encoding and checking

```sh
cd tools/nonos-media
./media sound bed --seconds 90 --out sound/bed.wav
./media sound pulse --seconds 30 --out sound/pulse.wav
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
the loudness of the website boot sound. A stat card carries no typed figure: it names a take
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
Cyan marks the focus only, a solid block behind the chapter label. The mark
is the kit file `nonos-bootloader/assets/brand/nonos-mark-cyan.svg`,
rasterised as it is. Readouts are take data from the manifest. The bars at
the foot are the bits of the image sha256 with the digest under them; they
are a decal, not a scannable code.

| Grid token (px at 1080, linear with the short side) | Value |
|---|---|
| columns, gutter | 12, none |
| outer margin | 48 |
| line weight (every line) | 1 |
| hairline | white at 6% |
| registration cross | 12 across, white at 25% |
| telemetry | JetBrains Mono 15, tracking 0.18 em, `text-3`, baseline 18 above the frame |
| baseline unit | 10 |

The same tokens serve the loader and the website; once they are in
`nonos-brand-spec` (`grid.rs`), `plate.GRID` reads them from there. The
`film` grade is a soft luma S-curve at a fifth, black held at black; every
palette token stays within 12/255 of itself.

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

## Open items

- The boot ledger golden from the loader screens: hero shot 2 holds it as
  a still (`films/make.py`, `LEDGER`); the boot clips wait for the loader
  to draw it.
- The website i18n source (`NON-OS/nonos.software`, `i18n/<locale>/media.json`,
  20 locales): captions read the same layout here until the website copy
  is filled.
- The website boot sound parameters (`sound.json`): `sound.WEB_CHIME` holds
  the proposal until then.
- The film licence: the EDLs say `CC-BY-4.0` as a placeholder.
- `nsh`: the `vault` guest and its private bridge as a lane.
- `transfer`: anvil and the test kit pool reachable from the guest, the
  Wallet showing it as `local dev chain`, and the keys of a shield payment
  (`{shield_steps}`).
- `apple`: an aarch64 image with a display under QEMU; the aarch64 path in
  the tree boots the kernel alone, on the serial console.
- `docs`, `audit` and `about` as Terminal commands, and the qwen speed line
  a stat card reads, are confirmed by the first rehearsal of each scene
  (`tools/nonos-drive --steps scenes/<scene>.steps`, stills only).
