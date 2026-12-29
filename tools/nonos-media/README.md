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
| `nonos_media/kit.py` | the kit marks rasterised as they are, never redrawn: `MARK` the tile, `ICON` the bare zero |
| `nonos_media/companion.py` | a browser on a second display filmed beside the guest, on the same clock |
| `nonos_media/typist.py` | typing into a VM at a typing pace, as key presses: `typed:`, `typed-slip:`, `wrote:`, `keyed:`, `idle:`, `read:` |
| `nonos_media/pace.py` | whether a scene goes at the pace of a person, read off its steps before any take |
| `nonos_media/beats.py` | the beat grid of a music track, measured from the file: tempo, beats, downbeats, bar loudness |
| `break-it/README.md` | the runbook of BREAK IT, filmed on a Kali VM (`--machine vm`) |
| `nonos_media/measure.py` | speed timings from a take, and the clock burned in from frame numbers |
| `nonos_media/title.py`, `plate.py` | title cards and grid plates at any raster, with their entrance; `GRID`, the grid tokens |
| `nonos_media/capture.py` | a take: Xvfb, QEMU full screen, x11grab at 60 fps, the step marks |
| `nonos_media/edl.py` | the edit decision list and the one ffmpeg graph that cuts it |
| `nonos_media/presets.py`, `encode.py` | masters, web encodes, posters |
| `nonos_media/clean.py`, `meta.py`, `leaks.py` | fields taken out, fields checked, text checked |
| `nonos_media/captions.py` | WebVTT and burned ASS captions from i18n keys |
| `nonos_media/sound.py` | the film sound, synthesised; CC0-1.0 per asset |
| `sound/web-sound.json` | the website boot sound parameters, copied from its `tokens/sound.json` |
| `nonos_media/lut.py` | the grades, `neutral` and `film`, as .cube files |
| `nonos_media/manifest.py` | the record of a film |
| `nonos_media/storyboard.py` | a shot list per film with lengths, step lines and cards, before any take |
| `scenes/` | one step script per scene, in the `nonos-drive` step language |
| `films/make.py` | writes every film EDL in `films/` from its shot lists |
| `i18n/<locale>/media.json` | caption strings, in the website i18n layout |

## Parts

- [The capture path, and capturing a scene](docs/capture.md)
- [Cutting, encoding and checking, and the style](docs/cutting.md)
- [Tests, the films, and the open items](docs/films.md)
