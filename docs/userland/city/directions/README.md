# City art directions: host renders

Rendered on the host from the shipped renderer, not a booted capture.

Each picture is the 16-agent recorded run (`userland/city_proofs/vectors/terminal16.nevl`)
drawn by the renderers the City ships, with no HUD, then graded in one art
direction by the grade of the City itself (`userland/capsule_city/src/city/grade.rs`,
tokens in `userland/toolkit/src/design/city_theme.rs`):

- `overview-ascii`: the overview set in type, the look the City opens in
  (`city_neon` ascii.rs): the neon picture one step closer, each 4x8 of its
  pixels one character of an 8x16 face, as bright as the cell or a stroke
  along an edge through it.
- `overview-neon`: the overview in the neon look (`city_neon`), a 960x540
  picture scaled 2x onto a 1080p screen and 4x onto a 4K screen.
- `overview-model`: the overview in the model look (`nonos_city`).
- `street`: a street frame (`city_scene`), its picture scaled 4x at 1080p
  and 9x at 4K, as the City scales Street.

The terminal street (`nonos_scene`) is rendered the same way, at
1920x1080, by `userland/city_proofs/examples/terminal_street.rs`: the world
in 5 by 10 cells, the terminal cell at its default font size there, each
cell its two square pixels and any glyph over them:

- `terminal-glacier-street-1920x1080.png`: in glacier, the terminal
  default look.
- `terminal-street-1920x1080.png`: in the colours of the street itself, the
  palette "Change Street Look".

The terminal draws glyphs in its monospace face; these renders use the
the 3x5 pixel of the scene font instead.

## The directions

| Direction | Palette | Motion |
|---|---|---|
| `glacier` | Ice-white light on black; only refusals and warnings carry colour. The City opens in it. | A faint trail; no scanline. |
| `neon-noir` | The neon of the city itself over a deep night: cyan for healthy, magenta for agents at work, red and amber for refusals and warnings. | A short persistence on whatever moves; bloom on lit tubes. |
| `phosphor` | One green at the brightness of each record; refusals stay red and warnings amber. | A long phosphor trail behind moving agents and IPC; a fine scanline. |

The trail is motion across frames, so a single still shows a direction
colour and scanline but not its trail. Each theme lifts its ink by its own
`lift` token so the night city blocks and streets read.

The neon overview shows the whole city; in the City, + and - step the view
closer and back.

## How they were made

At on the host (Linux, 4 CPUs, release build):

```
cd userland/city_proofs
cargo run --release --example directions -- <dir>
cargo run --release --example terminal_street -- <dir>
python3 -I <script> <dir> docs/userland/city/directions
```

The example writes binary PPMs; each was written as a PNG with the Sub
filter and zlib level 9, pixel for pixel.

| Picture | 1920x1080 | 3840x2160 |
|---|---|---|
| neon-noir | [model](neon-noir-overview-model-1920x1080.png) · [neon](neon-noir-overview-neon-1920x1080.png) · [street](neon-noir-street-1920x1080.png) | [model](neon-noir-overview-model-3840x2160.png) · [neon](neon-noir-overview-neon-3840x2160.png) · [street](neon-noir-street-3840x2160.png) |
| phosphor | [model](phosphor-overview-model-1920x1080.png) · [neon](phosphor-overview-neon-1920x1080.png) · [street](phosphor-street-1920x1080.png) | [model](phosphor-overview-model-3840x2160.png) · [neon](phosphor-overview-neon-3840x2160.png) · [street](phosphor-street-3840x2160.png) |
| glacier | [model](glacier-overview-model-1920x1080.png) · [neon](glacier-overview-neon-1920x1080.png) · [street](glacier-street-1920x1080.png) | [model](glacier-overview-model-3840x2160.png) · [neon](glacier-overview-neon-3840x2160.png) · [street](glacier-street-3840x2160.png) |
