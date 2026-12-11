# nonos_scene

`nonos_scene` draws the world of the terminal: a neon city street at dusk, in
pixel art, two square pixels to a character cell, along which the
the shinobi of player runs to the places the machine is used from. It is a
`no_std` library with `alloc`, no `unsafe` (`#![forbid(unsafe_code)]`)
and no floating-point library, and has no capsule, service or capability
word of its own. `capsule_terminal` uses it.

## The art

The sky, the far and near skylines, the catwalk and its struts are drawn
for NØNOS by `art/city/draw_sky.py`, and the towers and their window map
by `art/city/draw_towers.py`, and the props (the antenna of the console,
monitor and control boxes, the sign of the hotel, the banners, the street lamps
and the jobs board) by `art/city/draw_props.py` and `art/city/draw_signs.py`,
in code with no source image. The towers'
windows are bands of floors, 36 in all, numbered west to east; every pane
has an unlit twin, so a window can be dark. The
rest of the city is Warped City and Warped City 2 by Luis Zuno (@ansimuz),
public domain and free to modify and redistribute
(`art/city/src/LICENSE.txt`; only the packs' music asks for credit, and
none is used). `art/city/src` holds the source images as published;
`art/city/bake.py` (Pillow) turns them into `art/city/baked/*.npx`, which
the crate builds in. The bake:

- dresses the runner of the pack as a shinobi: a round hood over the spiked
  hair, the eye band in the cyan of the brand, a mask, slate tunic, navy
  trousers and wrapped arms, and a red scarf that hangs when standing and
  streams back when running;
- makes the keeper the android of the pack at rest, breathing: its pack idle
  draws and aims a rifle, and a shopkeeper does not.

An `.npx` is palette-indexed and run-length coded; `npx::Image::read`
checks every index against the palette and refuses short or mis-sized
data. Art that does not decode is not drawn and is named by
`Renderer::broken_art`, which the terminal logs.

## How a frame is made

- `backdrop`: the dusk and two layers of far blocks slide slower than the
  street the farther they are; in front, the towers, then the catwalk on
  its struts. This is drawn again only when the camera or a window changes.
- `motes`, `lamps`, `props`, `work`, `steam`: what moves, over the
  backdrop.
- `walk`, `dust`, `hint`: the figure and the dust its feet kick up as it
  sets off, turns or stops, then the few words of the world, in a three by
  five pixel font (`font`).
- `encode`: cells to ECMA-48 bytes at 24-bit, 256-colour or no colour,
  a cell as an upper half block (its upper pixel the foreground, its lower
  the background), writing only the cells that changed.

The camera keeps the figure in the middle and the ends of the city on screen.
Six places can be used: the console, the signboard, the hotel door, the
almanac, the market stall and the jobs board. `spot` names the one in reach, and a single
`[E]` shows over it with what the place is for in a word (`[E] SHELL`,
`[E] JOBS`); the keeper greets the player who comes near.

## What drives it

The renderer reads no clock and no counters. `drive::Drive` turns sampled
totals into its inputs, in one place, so every caller maps them alike. Each
thing in the street that lights or moves on its own has a cause:

- the towers' windows are the context-switch rate: six groups, spread
  along the city, step on with a 4 s moving average of the rate on a log
  scale (100 a second lights the first), and the windows of a group light one
  after another as it comes on;
- motes are surges of IPC, one per doubling of the rate over its own 10 s
  average, per second, each arcing from one lit window to another, and the
  the monitor of the console steps a face with each surge;
- the street lights are the network: the traffic lights of one way its lights
  and pools their glow on the catwalk, held 10 s after the last of it;
- the vent of the console steams with the processors' load (busy scheduler
  ticks over ticks passed, smoothed over 2 s), a puff for each sixth, and
  the lights of the signboard run as fast as the processors are busy; an idle
  the vent of the machine is still and its sign holds;
- the sign of the hotel burns with the apps open on the machine, the rooms it
  lets, lit with one (the Terminal itself is one) and full with two, and
  dim with none (`Inputs::apps`,
  which the terminal reads from the desktop shell list);
- the jobs board blinks its brackets and runs its lights while any of
  the tabs of the console has jobs running, and runs their commands across its
  screen in turn (`ticker`), and stands blank and still with none
  (`Inputs::jobs` and `Renderer::board_text`, from the terminal job
  tables);
- the antenna of the console carries a beacon for the anonymity network, green
  while the Nym mixnet holds a gateway, amber and blinking while its
  client has none, red while it is not running (`Inputs::net`, which the
  terminal asks of net.nym every five seconds);
- the almanac and the banners of the market scroll while the player is near.

On NONOS the totals are `MkProcStat` `context_switches`,
`ipc_messages` and `total_ticks`, the capsules' summed `run_ticks`, and
the `net.*` capsules' summed `ipc_rx` and `ipc_tx`. A light settles on
its level, so a machine at its usual pace gives a still street but for the
the breath of the figure, which costs few bytes.

## Host harness and tests

```sh
cargo test --release
cargo run --release --example host_demo -- --keys   # run: a d
cargo run --release --example host_demo -- --bench
```

`host_demo` runs on Linux and says so on its status line; `--bench` prints
build and frame time and bytes per frame at three sizes and colour depths.
`cells_dump` prints one frame with its colours (`CCRRGGBB` and the two
pixels, a cell), for drawing it to an image off the machine. The tests
under `tests/` hold the art to decoding, the street to its places, every
counter to showing, and `Drive` to its rules. To change the art, edit
one of the `art/city/draw_*.py` scripts or `art/city/bake.py` (and its
sources) and run it from `art/city`.
