# city_neon

The City as a neon megacity at night: the city the agents build, from the
NEVL event log, drawn isometric in software. Everything it draws follows
the art bible, [`docs/art-bible.md`](docs/art-bible.md). `no_std` with
`alloc`, no `unsafe`, no floats, so a frame is the same on every machine.
Milestone pictures are in `docs/shots/`.

## A frame (`Neon::render`)

1. Geometry goes into buffers (`gbuf`): albedo, emitted light, depth,
   the kind of surface and its height over the street.
   - Scale (`chunks`, `iso`): every block of the city is a chunk holding
     its buildings, so a frame visits only the chunks in sight. Ground is
     laid only where the city stands, with the street round it.
     - The view stands back by halves, up to `FARTHEST`, from a single
       street out to the whole city.
   - Detail by distance (`far`):
     - From halfway back, signs show as strips of their colour.
     - Farther back, a wall is its material, still lit by its record.
     - Lamp poles drop out, leaving their light.
   - The view is isometric 2:1 (`iso`). Boxes (`prism`) draw their top and
     two fronts, each pixel shaded by where on its face it lies.
   - Ground (`ground`): paved plots with kerbs, and wet asphalt streets
     with lane dashes and puddles, on the block grid of the city.
   - The harbour (`harbour`): its block is still water with three
     piers, and each recent build is a ship at a berth: cargo glowing cyan
     if the build was signed, a red mast light if it failed. A minute after
     its build the ship sails out.
   - The sea (`sea`): wherever nothing was drawn, the frame looks down onto
     open water at street level, worked back per pixel through the
     projection. The city stands as an island and its edge mirrors in it.
   - Buildings (`building`, `tower`, `facade`, `roof`, `style`, `sign`)
     are worked out from the record of their file:
     - lines give floors, size the footprint, edits the setbacks, and
       first write the weathering;
     - the district gives one of four styles (arcology, foundry, spire,
       hive);
     - windows light from the foot as tests pass, dim red where they fail,
       and warm where an agent works;
     - magenta trims burn while an agent works, and a magenta scaffold
       rises with new floors;
     - the antenna beacon is cyan when every test passes and red while
       tests fail;
     - a neon sign carries the name of the file in the lettering of the city
       (`glyphs`).
   - People (`crowd`, `paths`, `avatar`, `figures`, `plate`): every agent where its records
     put it.
     - It works at the door of the file it writes. After an edit it walks
       the street grid to the next door.
     - It stands blocked while halted, celebrates a moment when its task
       tests have just all passed, and waits by the hall with no file.
     - A builder wears an amber hard hat over a cyan visor and a pack; a
       planner a long coat, with a tablet glowing at its hand. Both are lit
       on one side and shaded on the other.
     - Belt and shoulders are lit in the colour of what it is doing, and it
       strides as it walks.
     - Over its head is a plate: a bar and its role letter (B or P) in that
       colour, its number in white, and a tick down to the head. Plates
       stand over everything, so a person behind a wall is still named.
     - Behind a wall it shows through as a silhouette; from far back it is
       a small figure, then a point.
   - Landmarks:
     - The town hall (`hall`): a stepped podium and a tower of warm
       chambers. A rib lights up its front for each law. Its crown burns
       amber and breathes while a sealed suite waits on the owner, and burns
       steady cyan once none do.
     - The power plant (`plant`): cooling towers that narrow to a waist,
       their cores glowing the colour of the load (cyan, amber, red), with steam
       rising while the engine reports load. Conduits down its streets pulse
       faster with the load, stand still with none, and stutter in a
       brownout.
   - The street (`ground`, `furniture`):
     - zebra crossings at every junction and lines along the kerbs;
     - vending machines lit while the grid holds;
     - steam vents that breathe with the load of the machine, and rest with none.
   - Windows also stay lit warm for ten minutes after a file is written,
     fading.
   - Street lamps (`lamps`) stand on the kerbs, powered by the plant, and
     flicker in a brownout. Their pools light the ground, never what stands
     in front.
2. Light and weather:
   - `wet` mirrors the light of each wall on the street below it, stretched
    and streaked as wet asphalt does.
   - `bloom` halves and blurs the light twice, a tight halo and a wide one.
     The wide one is also the light neon spills on nearby surfaces.
   - `light` lights each face by the sky as it is turned and by the spill,
     then adds the glow, the mirror, fog by distance, height haze and bloom.

## Tests and pictures

- `cargo test` covers:
  - the palette;
  - the projection and box faces;
  - the lettering and signs;
  - a building floors and state;
  - lamps and brownouts;
  - bloom and the wet mirror;
  - a frame drawn the same twice;
  - standing back, tiles in sight, and chunks (`tests/scale.rs`);
  - the crowd states, walks and figures (`tests/crowd.rs`);
  - the furniture (`tests/furniture.rs`), landmarks (`tests/landmarks.rs`)
    the harbour (`tests/harbour.rs`) and the sea (`tests/sea.rs`).
- `userland/city_proofs`:
  - `tests/frames/neon.rs` draws the busiest district of the fixture close up,
    halfway back, and the whole city; agents at their doors; and an agent
    walking the street; and the harbour with its ships.
  - `examples/neon_bench.rs` times frames at 16 and 64 agents.
  - `examples/neon_shots.rs` draws the pictures in `docs/shots` from a real
    NEVL log; `docs/shots/README.md` gives the log, commit and command.
