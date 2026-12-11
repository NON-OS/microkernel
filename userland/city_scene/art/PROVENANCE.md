# Where the street art of the City comes from

The Street of the City draws two kinds of image. Those drawn for NØNOS are
computed by scripts in this repository, from no image file; the table names
each, and its script. The rest come from **Warped City** and **Warped City
2**, pixel art packs by Luis Zuno (@ansimuz). Their licence, as the packs
publish it, is copied beside this file as `LICENSE-warped-city.txt`; the copy the sources
sit beside is `userland/nonos_scene/art/city/src/LICENSE.txt`.

- Warped City: "Public domain and free to use on whatever you want, personal
  or commercial. Credit is not required but appreciated."
- Warped City 2: "You may use these assets in personal or commercial
  projects. You can modify these assets to suit your needs. You can
  re-distribute the file."

The packs' music is the only part that asks for credit, and none of it is
used. The publisher pages the licence names are ansimuz.itch.io and
pixelgameart.org. The repository keeps the source images as published, in
`userland/nonos_scene/art/city/src`, and does not record which of the two
packs each file came in; both are under the terms above.

## Each image the Street draws

The baked `.npx` files are made from those sources by Pillow scripts, which
crop, split into frames, recolour and add an unlit twin of each window
pane; they add no drawing of their own.

| In `city_scene` (`src/art.rs`) | Baked file | Made from (`nonos_scene/art/city/src`) | Baked by |
|---|---|---|---|
| `sky` (the night and the far city) | `nonos_scene/art/city/baked/sky-1..3.npx` | drawn for NØNOS: a dithered night with stars, a far and a near skyline with lit windows and masts | `nonos_scene/art/city/draw_sky.py` |
| `walk` (the catwalk) | `nonos_scene/art/city/baked/catwalk.npx` | drawn for NØNOS: a deck plate with a lit edge, tread and rail | `nonos_scene/art/city/draw_sky.py` |
| `strut` | `nonos_scene/art/city/baked/strut.npx` | drawn for NØNOS: a braced truss with a service light | `nonos_scene/art/city/draw_sky.py` |
| `lamp` | `nonos_scene/art/city/baked/lamp.npx` | drawn for NØNOS: a post, an arm and two heads whose glow breathes | `nonos_scene/art/city/draw_signs.py` |
| `board` (the jobs board) | `nonos_scene/art/city/baked/board.npx` | drawn for NØNOS: a screen in a frame with lit or dim brackets, on two legs | `nonos_scene/art/city/draw_signs.py` |
| `antenna` | `nonos_scene/art/city/baked/antenna.npx` | drawn for NØNOS: a mast with rungs on a base | `nonos_scene/art/city/draw_props.py` |
| `owner` (the shinobi, run and idle) | `nonos_scene/art/city/baked/hero-run.npx`, `hero-idle.npx` | `Run1.png` to `Run8.png`, `Idle1.png` to `Idle4.png`, recoloured | `nonos_scene/art/city/bake.py` |
| `keeper` (the keeper of the hall) | `nonos_scene/art/city/baked/vendor.npx` | `cop1.png`, with a breathing frame made from it | `nonos_scene/art/city/bake.py` |
| `towers` (seven) | `city_scene/art/baked/tower-0..6.npx` | drawn for NØNOS: stepped slabs, paired panes, ledges, crown, mast and signs, computed with no source image | `city_scene/art/draw.py` |
| `worker` (run and idle) | `city_scene/art/baked/worker-run.npx`, `worker-idle.npx` | drawn for NØNOS: a worker in jacket, trousers, visor and tool belt, stroked on a skeleton, with each agent six colours | `city_scene/art/people.py` |
| `builder` (run and idle, under a hard hat) | `city_scene/art/baked/builder-run.npx`, `builder-idle.npx` | drawn for NØNOS: the same worker under a hard hat with a brim | `city_scene/art/people.py` |

The isometric view of the City (`nonos_city` renderer) draws no image: every
shape in it is computed from the event log, so it has no art to source.
