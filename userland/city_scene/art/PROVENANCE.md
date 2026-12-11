# Where the street art comes from

Every image the City Street and the street draw of the terminal is drawn for
NØNOS, in code, by the scripts named below. They use the Python standard
library only, read no image file, and write the palette-indexed `.npx`
files the crates build in (`userland/nonos_scene/art/npx_draw.py` holds
the shared drawing and writer). No third-party art is in the repository.

## Each image

| Image | Baked file | What it is | Drawn by |
|---|---|---|---|
| `sky` (the night and the far city) | `nonos_scene/art/city/baked/sky-1..3.npx` | a dithered night with stars; a far and a near skyline with lit windows and masts | `nonos_scene/art/city/draw_sky.py` |
| `walk` (the catwalk) | `nonos_scene/art/city/baked/catwalk.npx` | a deck plate with a lit edge, tread and rail | `nonos_scene/art/city/draw_sky.py` |
| `strut` | `nonos_scene/art/city/baked/strut.npx` | a braced truss with a service light | `nonos_scene/art/city/draw_sky.py` |
| the terminal towers and their windows | `nonos_scene/art/city/baked/towers.npx`, `towers-rooms.npx` | eight towers along the street; 36 windows, each a band of floors | `nonos_scene/art/city/draw_towers.py` |
| `antenna`, `monitor`, the control boxes, the sign of the hotel | `nonos_scene/art/city/baked/antenna.npx`, `monitor.npx`, `control-box-1..3.npx`, `hotel-sign.npx` | the console things and the sign of the hotel | `nonos_scene/art/city/draw_props.py` |
| `lamp`, `board` (the jobs board), its chasing lights, the banners | `nonos_scene/art/city/baked/lamp.npx`, `board.npx`, `busy.npx`, `neon.npx`, `scroll.npx`, `market.npx` | the street moving signs | `nonos_scene/art/city/draw_signs.py` |
| `owner` (the user, run and idle) | `nonos_scene/art/city/baked/hero-run.npx`, `hero-idle.npx` | a shinobi: hood, cyan eye band, mask, slate tunic, red scarf | `nonos_scene/art/city/draw_figures.py` |
| `keeper` (the keeper of the hall) | `nonos_scene/art/city/baked/vendor.npx` | a stocky android at rest, breathing | `nonos_scene/art/city/draw_figures.py` |
| `towers` (seven) | `city_scene/art/baked/tower-0..6.npx` | stepped slabs, paired panes, ledges, crown, mast and signs | `city_scene/art/draw.py` |
| `worker`, `builder` (run and idle) | `city_scene/art/baked/worker-*.npx`, `builder-*.npx` | a worker in jacket, visor and tool belt, and one under a hard hat, with the six colours of each agent | `city_scene/art/people.py` |

The City isometric view (`nonos_city` renderer) and its neon and ASCII
looks (`city_neon`) draw no image file: every shape in them is computed from
the event log.
