# nonos_city

The city: the software the agents of an owner build, drawn as a city that grows
only from the NEVL event log (`abi/event_log.md`). `no_std` with `alloc`,
no `unsafe`, no floating point. A replay draws the same pixels on every
architecture.

## World (`src/world`)

`City::apply(&Record)` folds one record in. The city after a log is a
function of its records alone.

| What you see | Kinds that drive it |
|---|---|
| District (a block per directory, two components deep) and building (a file, as tall as its lines) | `edit` |
| Agents and tasks | `task_open`, `task_close`, `edit`, `command` (assign, halt, rezone) |
| Window light, cracks and smoke | `test_run` on the task of the building |
| Kernel quarter houses | `capsule_start`, `capsule_exit` |
| Sparks on the invisible wall | `refusal`, `box_run` |
| Power plant | `engine_stats`; falls back to `compute_load` after `ENGINE_STALE_MS` without one |
| Harbour ships | `build_done` |
| Town hall | `sealed_approval`, `permission`, `command` law, `wallet` treasury |
| Agora | `peer_visit`, `message` |

Landmarks take the first five blocks of a square spiral. Districts take the
rest in the order they first appear.

## Render (`src/render`)

`render(&city, now, &mut Frame)` draws an isometric night scene into any
ARGB frame and returns the `Camera` it used.

`Renderer` draws the same pixels frame after frame. It keeps the backdrop
in a layer and redraws that layer only when the frame size or the block
count changes. `city_proofs` checks the two give identical frames.

- **Backdrop**
  - A sky graded from horizon haze to indigo, with a fixed star field and a
    crescent moon.
  - Each block is a stone slab with its top at street level, a curb, earth
    parcels, paved plazas or harbour water, lane marks, and a lamp casting
    a pool of light at every crossing.
- **Objects**
  - Shadows are cast away from the moon.
  - Buildings are towers in tiers (podium, set-back shaft, crown with an
    aerial), built in the material of their district. Walls shade by face, the
    near corner and the roof rim catch light, and the foot of each wall is
    darkened by ambient occlusion.
  - Each window is lit by the test results of its task, and far blocks are seen
    through haze.
  - The landmarks:
    - a domed and colonnaded town hall, with obelisks and the treasury
      vault;
    - a power plant with hyperboloid cooling towers and a core coloured by
      load;
    - a harbour with piers, a crane, a lighthouse, and ships carrying
      sealed cargo;
    - the kernel quarter pods and its force field;
    - the Agora fountain and market stalls.
- **Over everything**: the brownout dim, then sparks and their ripples.

`now` is the replay clock, in log time. Rising, scaffolding, smoke, steam,
sparks and sailing are functions of `now` and the records' times. An empty
city looks the same at every moment. The renderer uses integers only,
including square roots and the circle table.

## The flight recorder (`src/recorder`)

- `Tape`: a log folded as it grows, with the city kept every so many
  records.
  - `at(log, t)` and `at_record(log, seq)` stand in any moment exactly.
  - `scrub` and `forward` give a cursor that a replay moves on a frame at
    a time.
  - Keyframes are thinned to at most `MAX_KEYS`, so a long run costs a
    bounded number of copies.
- `Playhead`: the state of the time slider.
  - Live, held at a moment, or playing back at 1, 4, 16 or 64 times.
  - It settles to live when it catches up.
- `fork(parent, seq, id)`: a new log whose first record names the parent
  chain after `seq`. Its clock starts at the cut.
- `fork_tape(parent_tape, parent, fork)`: checks the parent prefix
  against that chain, then lays the fork on the city of the parent at the cut.
  A fork on any other past is refused.

## The street (`src/street`)

The city at the height of a person, drawn in perspective by a software 3D
engine that uses integers only, so a street frame is the same on every
machine.

- The engine:
  - `trig`: a quarter-wave sine table.
  - `camera`: yaw and pitch.
  - `clip`: the near-plane cut.
  - `raster`: a span rasterizer with a 1/z depth buffer, stepped across
    each row.
  - `texel`: surface coordinates, stepped straight across a face flat to
    the eye, worked out exactly every 16 pixels on one seen in depth.
  - `target`: fog from depth, and light or shade that falls only on what
    is behind it.
- `render_street(city, now, owner, frame, depth)` draws, in order:
  - the sky, and the road as a plane solved per row;
  - the landmarks;
  - towers in sight, nearest first;
  - blocks with pavements, lamps, and lit lots past the last district;
  - soft shadows, then people;
  - last, the lamps, landmark lights and markers.
- Towers light window rows by the tests of their task, as on the map, and
  their ground floor while an agent works there.
- People (`avatar`, `figure`, `features`, `people`): shoes to hard hat,
  a face, hair, a builder vest or the jacket of a planner. Each face is lit
  as it is turned, and each agent carries a marker in its colour.
  - `walk::where_is` puts every agent where the records say: walking the
    road grid for `WALK_MS` after an edit sends it to a file, then working
    at the door.
- The owner (`rig`, `stride`):
  - starts on the crossing of the hall;
  - steps and turns, sliding along towers and solid landmarks rather than
    entering them;
  - is followed by a camera that comes in, and drops toward their eyes,
    rather than enter a wall.
- For the display:
  - `tags` says where each agent in sight shows, read against the depth
    buffer;
  - `radar` says where everything lies on a map turned with the owner;
  - `reach` says which agent is within the length of the arm, and whether the owner
    is on the plaza of the hall.

## Following and counting

- `Tape::catch_up(log)` (`recorder`): folds only the records a growing log
  gained since the last call. The capsule calls it after each look.
- `Stats::of(&city)`: the figures the display shows, each counted from the
  the state of the city.

## Tests

- `tests/layout.rs`: the spiral, plots and districts.
- `tests/fold.rs` and `tests/fold_hall.rs`: what each kind does to the
  state.
- `tests/render.rs`: mixing, camera fit, diamond symmetry, prism faces.
- `tests/tape_follow.rs`: following a growing log equals replaying it; the
  the numbers of the display.
- `tests/tape.rs`, `tests/fork.rs`, `tests/playhead.rs`: every moment and
  record is the replay to it; scrubbing; bounded keyframes; forks laid on
  their parent and refused on another past; the playhead.
- The street:
  - `tests/street_engine.rs`: the sine table, the projection
    handedness, the near cut, facing and depth.
  - `tests/street_walk.rs`: routes along roads, a walk that ends in work,
    and a frame drawn twice the same with its agents in it.
  - `tests/street_stride.rs`: the start, walls, and the camera boom.
  - `tests/street_tags.rs`: tags in sight, behind the camera, and behind a
    tower.
  - `tests/street_radar.rs`: the radar turn, radius and order.
  - `tests/street_reach.rs`: reach, and the plaza of the hall.

Whole-frame proofs and the benchmark are in `userland/city_proofs`.
