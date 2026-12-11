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

`render(&city, now, &mut Frame)` draws an isometric scene into any ARGB
frame and returns the `Camera` it used.

- `now` is the replay clock in log time. Rising, scaffolding, smoke,
  sparks and sailing are functions of `now` and the records' times, so an
  empty city looks the same at every moment.
- The camera picks the closest zoom at which every block fits.
- Draw order: the sky, then the ground, then buildings and landmarks back
  to front, then the brownout dim when load reaches 950 permille, and
  sparks last.

## Tests

- `tests/layout.rs`: the spiral, plots and districts.
- `tests/fold.rs` and `tests/fold_hall.rs`: what each kind does to the
  state.
- `tests/render.rs`: mixing, camera fit, diamond symmetry, prism faces.

Whole-frame proofs and the benchmark are in `userland/city_proofs`.
