# The City: art bible

Every pixel the city draws follows this page. The city is a dense neon
megacity at night, seen from above at an isometric angle. It is original
work, built in code: no image, character or look is taken from any game
or film. Where this page and a picture disagree, the picture is wrong.

## 1. Mood

- It is always night, late, after rain. The air is thick, the streets
  are wet, and almost all light comes from the city itself.
- The city is dark at rest. Light means something is happening: a lit
  window is passing tests, a magenta trim is an agent at work, a red glow
  is a failure. Decoration that means nothing is not drawn.
- Dense, tall and layered: towers crowd the blocks, gear and signs crowd
  the roofs, and haze swallows the distance.

## 2. Palette

All colours come from these ramps, darkest first. Code names them in
`src/palette.rs`; nothing else writes a colour literal.

### Base: the night (deep blue-black)

| Name     | Hex       | Use                                     |
|----------|-----------|-----------------------------------------|
| `VOID`   | `#05060C` | sky at the zenith, deepest shadow       |
| `NIGHT`  | `#0A0D1A` | sky low, unlit ground                   |
| `DUSK`   | `#121730` | haze, far blocks                        |
| `SLATE`  | `#1C2340` | lit concrete, street                    |
| `STEEL`  | `#2C3558` | facades facing the sky glow             |
| `MIST`   | `#45507A` | edges catching light, rain              |

### Neon accents: fixed roles, never swapped

| Name      | Hex       | Means                                            |
|-----------|-----------|--------------------------------------------------|
| `CYAN`    | `#2CF2FF` | healthy: tests passing, signed, sealed, online   |
| `MAGENTA` | `#FF2BD6` | agents at work: trims, scaffolds in progress     |
| `AMBER`   | `#FFB02E` | warnings: load high, waiting on the owner        |
| `RED`     | `#FF3048` | failures and refusals: failed tests, kills       |

Each accent has a ramp of four: `core` (the hex above, emissive only),
`hot` (core toward white, the centre of a tube), `glow` (core at 45%, the
halo), `spill` (core at 15% over the base, light thrown on surfaces).
A neutral warm `LAMP` (`#FFD9A0`) lights interiors seen through windows
that are lit but carry no state of their own, such as the hall of a district.

## 3. Light model

- Two buffers per frame: albedo (what a surface is) and emissive (what
  it gives off). Lighting is computed per pixel from them.
- Ambient: a cold, faint sky light (`DUSK` at 18%) from above. Faces turned
  up take all of it, faces turned left 60%, faces turned right 35%.
- Emissive sources (windows, signs, trims, lamps, vehicles) add their
  colour to the pixels near them with a falloff of 1/(1+d²), cut at their
  radius. A window spills onto the facade below it and onto the street.
- Bloom: the emissive buffer is blurred twice (a wide and a tight pass)
  and added over the frame. Only emissive pixels bloom.
- Fog: by distance from the camera, toward `DUSK`. Height haze: by how
  low a pixel is, toward `NIGHT`, thick at the street, gone at roof level.
- Ambient occlusion: a soft dark band where a wall meets the ground and
  where a roof meets gear, 6 px wide at zoom 1.
- Wet streets: the street mirrors the emissive buffer above it, darkened
  to 40% and broken by ripple, so every sign has a reflection.
- Rain: thin streaks at a fixed slant (2 across for 7 down), `MIST` at
  30%, brighter where they cross emissive light. Rain varies; night does
  not.

## 4. Materials

| Material  | Albedo ramp          | Notes                                        |
|-----------|----------------------|----------------------------------------------|
| Concrete  | `NIGHT`..`STEEL`     | stained: vertical streaks darker toward base |
| Glass     | `VOID`..`DUSK`       | dark until lit; lit windows are emissive     |
| Metal     | `SLATE`..`MIST`      | panel seams every 2 floors, bright top edge  |
| Street    | `NIGHT`..`SLATE`     | always wet; lane marks are faint `MIST`      |
| Neon tube | accent `core`/`hot`  | emissive only; 1 px core, 1 px hot centre    |

Textures are procedural and deterministic: the grain of a material comes from
a hash of the world position, never from a random source, so a frame is
the same on every machine.

## 5. Typography

- HUD: the sans of the toolkit at 12, 14 and 22 px, `INK` (`#ECEEF6`) on glass
  panels of `VOID` at 72%, corners of 12 px, a 1 px edge of `CYAN` at 25%.
  Numbers are tabular. Labels are sentence case, never capitals.
- Signage in the world: the 5 of the city by 7 pixel glyphs, drawn as neon
  tube (emissive core, glow, bloom). Signs carry real names only: a
  the name of the district, the name of a file, the name of a peer.

## 6. Scale

- Isometric 2:1. A ground tile is 32 by 16 px at zoom 1. Zoom is 1, 2 or
  4, whole steps only, nearest neighbour, so pixels stay square.
- A floor is 6 px tall. A tower never rises above 40 floors.
- A person is 14 px tall, a vehicle 8 px. Signs are at least 7 px tall so
  their glyphs read.
- Streets are one tile wide between blocks, plazas a whole block.

## 7. What drives what

The city draws only what the event log says (`abi/event_log.md`). A
the height of the building is the lines of its file, its footprint its size, its
silhouette and gear its edits, its age its first write. A district style
is its language or crate. Windows light floor by floor as its task tests
pass. People are agents; vehicles are builds shipping, messages carried
and agents on their way. Nothing moves or glows without a record behind
it.

## 8. Review

Every milestone renders the hero district to `docs/shots/` and is judged
against this page: palette only from the ramps, every light with a cause,
no two buildings alike, silhouettes readable at zoom 1.
