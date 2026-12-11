# city_scene

The street of the City in pixel art: the city the agents build, from the NEVL
event log, drawn as the neon street of the terminal is drawn and with its art,
so the user walks among the agents in the same world. `capsule_city`
draws it in Street. `no_std` with `alloc`, no `unsafe`, no floats.

## The art

The towers and the people are drawn here for NØNOS. The rest is Warped
City by Luis Zuno (@ansimuz), public domain, from the sources `nonos_scene`
carries (`../nonos_scene/art/city/src`).

- Read from `nonos_scene` baked art (Warped City):
  - the dusk and the far blocks;
  - the catwalk and its struts;
  - the lamps and the jobs board;
  - the shinobi, who is the user;
  - the android, who keeps the town hall.
- Drawn here in code for NØNOS, with no source image, into
  `art/baked/*.npx`, in the format `nonos_scene` reads:
  - The seven towers (`art/draw.py`). Every pane has an unlit twin, so a
    the windows of the tower can be dark.
  - A worker, and a builder under a hard hat (`art/people.py`). Their
    palettes open with six colours the street gives each agent: jacket,
    trousers and hair or hat, each with its shade.

Art that does not decode is left blank and named in `Art::broken`.

`art/PROVENANCE.md` names the source file of every image the Street draws,
with the packs' licence copied beside it.

## How a frame is made (`Scene::render`)

- `street`: the square of the town hall at the west end, then every district
  in the order it opened, its files as towers side by side, and a lamp
  between districts.
  - A the size of the file picks a shorter or taller third of the towers, and the
    file which one of those.
  - Laid out again only when the city gains a building or a district.
- `backdrop`:
  - the dusk, sliding at the depths of the terminal;
  - the towers in sight;
  - the catwalk on its struts;
  - the approvals board of the hall, which runs while a sealed suite waits.
- `windows`: an agent at work in a tower lights every pane. Otherwise its
  the passing tests of the task light that share of them.
- `people` and `figures`:
  - Every agent stands where its records put it: at the door of the file
    it writes, or in the line on the square of the hall.
  - After an edit sends an agent on, it runs to the next door at its pace.
  - Each wears its own colours (`dress`). A halted agent is greyed.
  - A marker of the agent colour floats over its head.
  - The user walks where the keys take them.
- `lamps`: lit last, with the pools they throw on the catwalk.
- `scene::camera`: keeps the user in the middle and the ends of the street on
  screen. `Scene::below` raises the catwalk over a display laid across the
  foot of the screen.
- `canvas::present`: scales the picture up whole into the screen.

## Tests

```sh
cargo test
```

- `tests/street.rs`:
  - districts in order with a lamp between;
  - every door inside its tower;
  - agents at their doors and running between them;
  - a halted agent standing;
  - the user kept on the street;
  - reach.
- `tests/draw.rs`:
  - a frame dressed, turned, lit or dark;
  - light, and scaling up;
  - all the art decoding;
  - the window rule;
  - the dress.
- `tests/scene.rs`:
  - the camera;
  - a frame the same from the same records, with its agents;
  - marks only for agents in the picture.

Pictures of the fixture are in `userland/city_proofs` (`tests/frames/scene.rs`).
